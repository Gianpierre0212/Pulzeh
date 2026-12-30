//! Solo lectura. No se cierran aplicaciones ni se descargan módulos.
use std::{
    os::windows::{ffi::OsStrExt, fs::MetadataExt},
    path::{Component, Path, Prefix},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_MORE_DATA, ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_REPARSE_POINT, GetDriveTypeW},
    System::{Diagnostics::ToolHelp::*, RestartManager::*, Threading::*},
};

fn texto(cadena: &[u16]) -> String {
    let n = cadena.iter().position(|&c| c == 0).unwrap_or(cadena.len());
    String::from_utf16_lossy(&cadena[..n])
}

pub fn modulos(pid: u32, inicio: u64) -> Result<Vec<String>, &'static str> {
    if pid <= 4 || inicio == 0 {
        return Err("Proceso del sistema o sin identidad verificable.");
    }
    // SAFETY: se mantiene abierto el proceso mientras se toma la instantánea.
    // Solo se piden permisos de consulta. El búfer de ToolHelp tiene su tamaño real.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return Err("El proceso terminó o Windows denegó la consulta.");
        }
        if !super::super::rendimiento::proceso_valido(h, inicio, false) {
            CloseHandle(h);
            return Err("Cambió la identidad del proceso. Actualiza la selección.");
        }
        let foto = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid);
        CloseHandle(h);
        if foto == INVALID_HANDLE_VALUE || foto.is_null() {
            return Err("No se pudo obtener la lista de módulos. Vuelve a intentarlo.");
        }
        let mut item = MODULEENTRY32W {
            dwSize: std::mem::size_of::<MODULEENTRY32W>() as u32,
            ..Default::default()
        };
        let mut actual = Module32FirstW(foto, &mut item);
        let mut lista = Vec::new();
        while actual != 0 && lista.len() < 2048 {
            lista.push(format!(
                "{} · {} KiB · {}",
                texto(&item.szModule),
                item.modBaseSize / 1024,
                texto(&item.szExePath)
            ));
            actual = Module32NextW(foto, &mut item);
        }
        let completa = actual == 0
            && std::io::Error::last_os_error().raw_os_error() == Some(ERROR_NO_MORE_FILES as i32);
        CloseHandle(foto);
        if !completa || lista.is_empty() {
            return Err("La lista cambió o superó 2048 módulos. Repite la consulta.");
        }
        lista.sort_unstable_by_key(|s| s.to_lowercase());
        Ok(lista)
    }
}

struct Sesion(u32);
impl Drop for Sesion {
    fn drop(&mut self) {
        // SAFETY: este objeto es el único propietario de la sesión local.
        unsafe {
            RmEndSession(self.0);
        }
    }
}

fn archivo_local(ruta: &Path) -> bool {
    let mut partes = ruta.components();
    let Some(Component::Prefix(unidad)) = partes.next() else {
        return false;
    };
    if !matches!(unidad.kind(), Prefix::Disk(_)) || partes.next() != Some(Component::RootDir) {
        return false;
    }
    let mut base = std::path::PathBuf::from(unidad.as_os_str());
    base.push(r"\");
    let raiz: Vec<_> = base.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: la raíz de unidad se pasa como cadena UTF-16 terminada.
    if !matches!(unsafe { GetDriveTypeW(raiz.as_ptr()) }, 2 | 3) {
        return false;
    }
    let mut archivo = false;
    for parte in partes {
        let Component::Normal(nombre) = parte else {
            return false;
        };
        if nombre.encode_wide().any(|c| c == 0 || c == 58) {
            return false;
        }
        base.push(nombre);
        let Ok(m) = base.symlink_metadata() else {
            return false;
        };
        if m.file_attributes() & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_OFFLINE) != 0 {
            return false;
        }
        archivo = m.is_file();
    }
    archivo
}

pub fn usuarios_archivo(ruta: &Path) -> Result<Vec<(u32, String)>, String> {
    if !archivo_local(ruta) {
        return Err("Elige un archivo local accesible, sin enlaces ni carpetas de red.".into());
    }
    let nombre: Vec<_> = ruta.as_os_str().encode_wide().chain([0]).collect();
    let mut clave = [0u16; CCH_RM_SESSION_KEY as usize + 1];
    let mut id = 0;
    let fallo = |codigo| format!("Windows no pudo completar la consulta (código {codigo}).");
    // SAFETY: la clave admite el terminador. Se registra una única ruta válida.
    // El tamaño transmitido a RmGetList nunca supera la capacidad reservada.
    unsafe {
        let estado = RmStartSession(&mut id, 0, clave.as_mut_ptr());
        if estado != 0 {
            return Err(fallo(estado));
        }
        let sesion = Sesion(id);
        let estado = RmRegisterResources(
            sesion.0,
            1,
            &nombre.as_ptr(),
            0,
            std::ptr::null(),
            0,
            std::ptr::null(),
        );
        if estado != 0 {
            return Err(fallo(estado));
        }
        let mut apps = vec![RM_PROCESS_INFO::default(); 8];
        for _ in 0..3 {
            let mut n = apps.len() as u32;
            let (mut faltan, mut motivo) = (0, 0);
            let estado = RmGetList(
                sesion.0,
                &mut faltan,
                &mut n,
                apps.as_mut_ptr(),
                &mut motivo,
            );
            if estado == ERROR_MORE_DATA && faltan <= 512 && faltan > apps.len() as u32 {
                apps.resize(faltan as usize, RM_PROCESS_INFO::default());
                continue;
            }
            if estado != 0 {
                return Err(fallo(estado));
            }
            if n as usize > apps.len() {
                return Err("Windows no pudo enumerar todos los usos del archivo.".into());
            }
            // El motivo de reinicio se refiere al reemplazo del archivo. Aquí solo
            // mostramos las coincidencias de la consulta, sin intentar sustituirlo.
            return Ok(apps
                .iter()
                .take(n as usize)
                .map(|a| (a.Process.dwProcessId, texto(&a.strAppName)))
                .collect());
        }
    }
    Err("La lista de aplicaciones cambió durante la consulta. Vuelve a intentarlo.".into())
}

#[derive(Default)]
pub struct Consulta {
    pub filtro: String,
    pub destino: Option<(u32, u64)>,
    pub filas: Vec<String>,
    pub pendiente: Option<std::sync::mpsc::Receiver<Vec<String>>>,
}

impl Consulta {
    pub fn iniciar(&mut self, tarea: impl FnOnce() -> Vec<String> + Send + 'static) {
        if self.pendiente.is_none() {
            self.filas.clear();
            self.pendiente = Some(super::super::trabajos::ejecutar(tarea));
        }
    }

    pub fn recibir(&mut self) {
        if let Some(rx) = &self.pendiente {
            self.filas = match rx.try_recv() {
                Ok(filas) => filas,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(_) => vec!["Consulta interrumpida. Inténtalo de nuevo.".into()],
            };
            self.pendiente = None;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn comprueba_identidad_y_encuentra_modulos_del_propio_proceso() {
        let pid = std::process::id();
        let mut tiempos = [Default::default(); 4];
        // SAFETY: pseudoidentificador propio y cuatro salidas locales.
        unsafe {
            assert_ne!(
                GetProcessTimes(
                    GetCurrentProcess(),
                    &mut tiempos[0],
                    &mut tiempos[1],
                    &mut tiempos[2],
                    &mut tiempos[3]
                ),
                0
            );
        }
        let ft = (u64::from(tiempos[0].dwHighDateTime) << 32) | u64::from(tiempos[0].dwLowDateTime);
        let inicio = ft / 10_000_000 - 11_644_473_600;
        assert!(modulos(pid, inicio + 1).is_err());
        let lista = modulos(pid, inicio).unwrap();
        assert!(
            lista
                .iter()
                .any(|v| v.to_lowercase().starts_with("kernel32.dll"))
        );
    }

    #[test]
    fn excluye_red_directorios_y_rutas_relativas() {
        for ruta in [
            r"\\servidor\archivo",
            r"C:archivo",
            r".\datos",
            r"C:\",
            r"\\?\C:\Windows",
        ] {
            assert!(!archivo_local(Path::new(ruta)));
        }
    }

    #[test]
    fn consulta_archivo_en_uso_sin_cerrarlo() {
        let ruta = std::env::current_exe().unwrap();
        let apps = usuarios_archivo(&ruta).unwrap();
        assert!(apps.iter().any(|v| v.0 == std::process::id()), "{apps:?}");
    }
}
