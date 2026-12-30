use std::{
    fs,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{Receiver, TryRecvError},
    },
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Storage::FileSystem::*,
    System::{
        ProcessStatus::{K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        RemoteDesktop::ProcessIdToSessionId,
        Threading::*,
    },
};

#[derive(Clone)]
pub struct Archivo {
    pub identidad: (u32, u32, u32),
    pub origen: Origen,
    pub grupo: usize,
    pub ruta: PathBuf,
    pub bytes: u64,
    pub fecha: u64,
    pub creacion: u64,
    pub elegido: bool,
}

pub const CATEGORIAS: [&str; 25] = [
    "Caché y temporales",
    "Registros temporales",
    "Trazas de rendimiento en Temp",
    "Volcados de errores",
    "Caché de DirectX",
    "Informes de Windows archivados",
    "Caché de miniaturas",
    "Caché de Edge",
    "Caché de Chrome",
    "Caché de Brave",
    "Windows · protegido",
    "Caché gráfica NVIDIA",
    "Caché de Firefox",
    "Caché gráfica AMD",
    "Caché de Discord",
    "Caché de Slack",
    "Caché de Visual Studio Code",
    "Caché de Vivaldi",
    "Caché de Chromium",
    "Caché de Opera",
    "Caché de Opera GX",
    "Caché de Postman",
    "Caché de Notion",
    "Caché de Obsidian",
    "Caché de Visual Studio Code Insiders",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origen {
    Temporal,
    Volcados,
    DirectX,
    Informes,
    Miniaturas,
    Edge,
    Chrome,
    Brave,
    Windows,
    Graficos,
    EdgeOtros,
    ChromeOtros,
    BraveOtros,
    Firefox,
    Amd,
    Discord,
    Slack,
    Editor,
    Aplicacion(usize),
}

// Índice de categoría, carpeta respecto al perfil, perfil itinerante y proceso.
// El catálogo solo acepta cachés específicas. No interpreta reglas desde el disco.
const CACHES: [(&str, bool, &str); 8] = [
    (r"Vivaldi\User Data", false, "vivaldi.exe"),
    (r"Chromium\User Data", false, "chrome.exe"),
    (
        r"Opera Software\Opera Stable\Cache\Cache_Data",
        false,
        "opera.exe",
    ),
    (
        r"Opera Software\Opera GX Stable\Cache\Cache_Data",
        false,
        "opera.exe",
    ),
    (r"Postman\Cache\Cache_Data", true, "postman.exe"),
    (r"Notion\Cache\Cache_Data", true, "notion.exe"),
    (r"obsidian\Cache\Cache_Data", true, "obsidian.exe"),
    (
        r"Code - Insiders\Cache\Cache_Data",
        true,
        "code - insiders.exe",
    ),
];

pub fn recomendada(grupo: usize) -> bool {
    matches!(grupo,5 | 7..=10 | 12..=25)
}

fn aplicacion(grupo: usize) -> Option<&'static str> {
    Some(match grupo {
        8 => "msedge.exe",
        9 => "chrome.exe",
        10 => "brave.exe",
        13 => "firefox.exe",
        15 => "discord.exe",
        16 => "slack.exe",
        17 => "code.exe",
        18..=25 => CACHES[grupo - 18].2,
        _ => return None,
    })
}

fn grupos_activos() -> [bool; CATEGORIAS.len()] {
    let mut sistema = sysinfo::System::new();
    let leidos = sistema.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing(),
    );
    let nombres: std::collections::HashSet<_> = sistema
        .processes()
        .values()
        .map(|p| p.name().to_string_lossy().to_ascii_lowercase())
        .collect();
    std::array::from_fn(|i| {
        aplicacion(i + 1).is_some_and(|exe| leidos == 0 || nombres.contains(exe))
    })
}

/// Antes de resolver rutas, se rechazan unidades remotas, ADS y uniones en ancestros.
pub(super) fn directorio_local(p: &std::path::Path) -> bool {
    use std::path::{Component, Prefix};
    let mut partes = p.components();
    let Some(Component::Prefix(prefijo)) = partes.next() else {
        return false;
    };
    let Prefix::Disk(letra) = prefijo.kind() else {
        return false;
    };
    if partes.next() != Some(Component::RootDir)
        || p.parent().is_none()
        || partes.any(|c| !matches!(c,Component::Normal(v) if !v.to_string_lossy().contains(':')))
    {
        return false;
    }
    let unidad = [letra as u16, 58, 92, 0];
    // SAFETY: cadena UTF-16 local de cuatro unidades con cero final.
    if unsafe { GetDriveTypeW(unidad.as_ptr()) } != 3 {
        return false;
    }
    p.ancestors().all(|a| {
        a.symlink_metadata().is_ok_and(|m| {
            m.is_dir()
                && m.file_attributes() & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_OFFLINE)
                    == 0
        })
    })
}

#[test]
fn bloquea_raices_y_recursos_externos() {
    assert!(Origen::Windows.raiz().is_none());
    assert!(
        Origen::Windows
            .clasificar(std::path::Path::new("ejemplo.tmp"))
            .is_none()
    );
    for s in [
        r"C:\",
        r"\\host\share",
        r"C:\Temp\..\Windows",
        r"datos",
        r"C:\carpeta:otro",
    ] {
        assert!(!directorio_local(std::path::Path::new(s)));
    }
}

impl Origen {
    pub const TODOS: [Self; 26] = [
        Self::Volcados,
        Self::DirectX,
        Self::Informes,
        Self::Miniaturas,
        Self::Edge,
        Self::Chrome,
        Self::Brave,
        Self::Windows,
        Self::Graficos,
        Self::EdgeOtros,
        Self::ChromeOtros,
        Self::BraveOtros,
        Self::Firefox,
        Self::Amd,
        Self::Discord,
        Self::Slack,
        Self::Editor,
        Self::Aplicacion(0),
        Self::Aplicacion(1),
        Self::Aplicacion(2),
        Self::Aplicacion(3),
        Self::Aplicacion(4),
        Self::Aplicacion(5),
        Self::Aplicacion(6),
        Self::Aplicacion(7),
        Self::Temporal,
    ];
    // Solo carpetas concretas del perfil. No se aceptan rutas de la interfaz ni enlaces intermedios.
    pub fn raiz(self) -> Option<PathBuf> {
        let ruta = match self {
            Self::Aplicacion(i) => CACHES.get(i)?.0,
            Self::Edge => r"Microsoft\Edge\User Data\Default\Cache\Cache_Data",
            Self::Chrome => r"Google\Chrome\User Data\Default\Cache\Cache_Data",
            Self::Brave => r"BraveSoftware\Brave-Browser\User Data\Default\Cache\Cache_Data",
            Self::Windows => return None,
            Self::Graficos => r"NVIDIA\DXCache",
            Self::EdgeOtros => r"Microsoft\Edge\User Data",
            Self::ChromeOtros => r"Google\Chrome\User Data",
            Self::BraveOtros => r"BraveSoftware\Brave-Browser\User Data",
            Self::Firefox => r"Mozilla\Firefox\Profiles",
            Self::Amd => r"AMD\DxCache",
            Self::Discord => r"discord\Cache\Cache_Data",
            Self::Slack => r"Slack\Cache\Cache_Data",
            Self::Editor => r"Code\Cache\Cache_Data",
            Self::Temporal => "Temp",
            Self::Volcados => "CrashDumps",
            Self::DirectX => "D3DSCache",
            Self::Informes => r"Microsoft\Windows\WER\ReportArchive",
            Self::Miniaturas => r"Microsoft\Windows\Explorer",
        };
        let perfil = PathBuf::from(std::env::var_os(
            if matches!(self, Self::Discord | Self::Slack | Self::Editor)
                || matches!(self,Self::Aplicacion(i) if CACHES[i].1)
            {
                "APPDATA"
            } else {
                "LOCALAPPDATA"
            },
        )?);
        if !matches!(perfil.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
        {
            return None;
        }
        if !directorio_local(&perfil) {
            return None;
        }
        let mut base = fs::canonicalize(perfil).ok()?;
        for parte in std::path::Path::new(ruta).iter() {
            base.push(parte);
            let m = fs::symlink_metadata(&base).ok()?;
            if !m.is_dir() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return None;
            }
        }
        Some(base)
    }
    pub fn descender(self, base: &std::path::Path, dir: &std::path::Path) -> bool {
        use super::motores::almacen::perfil_firefox;
        if matches!(self, Self::Temporal | Self::Informes) {
            return true;
        }
        if !matches!(
            self,
            Self::EdgeOtros
                | Self::ChromeOtros
                | Self::BraveOtros
                | Self::Firefox
                | Self::Aplicacion(0..=1)
        ) {
            return false;
        }
        let Ok(ruta) = dir.strip_prefix(base) else {
            return false;
        };
        let Some(partes) = ruta.iter().map(|v| v.to_str()).collect::<Option<Vec<_>>>() else {
            return false;
        };
        let Some((perfil, resto)) = partes.split_first() else {
            return false;
        };
        if self == Self::Firefox {
            perfil_firefox(perfil) && ["cache2", "entries"].starts_with(resto)
        } else {
            if *perfil == "Default" && !matches!(self, Self::Aplicacion(0..=1)) {
                return [["Code Cache", "js"], ["Code Cache", "wasm"]]
                    .iter()
                    .any(|d| d.starts_with(resto));
            }
            self.perfil_valido(perfil)
                && [
                    ["Cache", "Cache_Data"],
                    ["Code Cache", "js"],
                    ["Code Cache", "wasm"],
                ]
                .iter()
                .any(|d| d.starts_with(resto))
        }
    }

    fn perfil_valido(self, perfil: &str) -> bool {
        super::motores::almacen::perfil_chromium(perfil)
            || (perfil == "Default" && matches!(self, Self::Aplicacion(0..=1)))
    }
    /// La vista previa y el borrado aceptan exactamente las mismas rutas relativas.
    pub fn verificar(self, base: &std::path::Path, ruta: &std::path::Path) -> Option<usize> {
        let relativa = ruta.strip_prefix(base).ok()?;
        if relativa
            .components()
            .any(|p| !matches!(p, std::path::Component::Normal(_)))
        {
            return None;
        }
        let niveles = relativa.components().count();
        match self {
            Self::Temporal | Self::Informes if niveles >= 1 => {}
            Self::EdgeOtros
            | Self::BraveOtros
            | Self::ChromeOtros
            | Self::Firefox
            | Self::Aplicacion(0..=1)
                if niveles == 4 => {}
            Self::EdgeOtros
            | Self::BraveOtros
            | Self::ChromeOtros
            | Self::Firefox
            | Self::Aplicacion(0..=1) => return None,
            _ if niveles == 1 => {}
            _ => return None,
        }
        self.clasificar(relativa)
    }

    pub fn clasificar(self, ruta: &std::path::Path) -> Option<usize> {
        use super::motores::almacen::{archivo_chromium, archivo_firefox, perfil_firefox};
        if matches!(
            self,
            Self::EdgeOtros
                | Self::ChromeOtros
                | Self::BraveOtros
                | Self::Firefox
                | Self::Aplicacion(0..=1)
        ) {
            let nombre = ruta.file_name()?.to_str()?;
            let dir = ruta.parent()?;
            let perfil = dir.parent()?.parent()?.file_name()?.to_str()?;
            if self == Self::Firefox {
                return (dir.ends_with(r"cache2\entries")
                    && perfil_firefox(perfil)
                    && archivo_firefox(nombre))
                .then_some(13);
            }
            if !(dir.ends_with(r"Cache\Cache_Data")
                || dir.ends_with(r"Code Cache\js")
                || dir.ends_with(r"Code Cache\wasm"))
                || !(self.perfil_valido(perfil)
                    || perfil == "Default"
                        && (dir.ends_with(r"Code Cache\js") || dir.ends_with(r"Code Cache\wasm")))
                || !archivo_chromium(nombre)
            {
                return None;
            }
            if let Self::Aplicacion(i) = self {
                return Some(18 + i);
            }
            return Some(if self == Self::EdgeOtros {
                8
            } else if self == Self::ChromeOtros {
                9
            } else {
                10
            });
        }
        let ext = ruta
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match (self, ext.as_str()) {
            (Self::Aplicacion(i @ 2..=7), _) => {
                archivo_chromium(ruta.file_name()?.to_str()?).then_some(18 + i)
            }
            (Self::Windows, _) => None,
            (Self::Graficos, "bin" | "toc") => Some(12),
            (Self::Amd, "dxcache") => Some(14),
            (Self::Discord | Self::Slack | Self::Editor, _) => {
                if !archivo_chromium(ruta.file_name()?.to_str()?) {
                    return None;
                }
                Some(if self == Self::Discord {
                    15
                } else if self == Self::Slack {
                    16
                } else {
                    17
                })
            }
            (Self::Chrome | Self::Edge | Self::Brave, _) => {
                if !archivo_chromium(ruta.file_name()?.to_str()?) {
                    return None;
                }
                Some(match self {
                    Self::Edge => 8,
                    Self::Chrome => 9,
                    _ => 10,
                })
            }
            (Self::Temporal, "tmp" | "temp" | "cache") => Some(1),
            (Self::Temporal, "log" | "dmp") => Some(2),
            (Self::Temporal, "etl") => Some(3),
            (Self::Volcados, "dmp" | "mdmp" | "hdmp") => Some(4),
            (Self::DirectX, "idx" | "val" | "bin" | "cache") => Some(5),
            (Self::Informes, "wer" | "dmp" | "hdmp" | "mdmp" | "xml" | "txt" | "cab") => Some(6),
            (Self::Miniaturas, "db") => {
                let nombre = ruta
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                (nombre.starts_with("thumbcache_") || nombre.starts_with("iconcache_")).then_some(7)
            }
            _ => None,
        }
    }
}

// La misma comprobación se repite al eliminar, sobre el identificador exclusivo.
pub(super) fn identidad_unica(ruta: &std::path::Path) -> Option<(u32, u32, u32)> {
    let f = fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(ruta)
        .ok()?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: el archivo y la estructura permanecen vivos durante la llamada.
    let valido = unsafe {
        GetFileInformationByHandle(f.as_raw_handle(), &mut info) != 0
            && info.nNumberOfLinks == 1
            && info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT == 0
    };
    valido.then_some((
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
    ))
}
impl Archivo {
    pub fn categoria(&self) -> usize {
        self.grupo
    }
    // Validamos el archivo abierto en exclusiva y eliminamos usando ese mismo identificador.
    #[cfg(test)]
    fn eliminar(&self, base: &std::path::Path) -> bool {
        self.intentar_eliminar(base).unwrap_or(false)
    }

    fn intentar_eliminar(&self, base: &std::path::Path) -> std::io::Result<bool> {
        if !self.elegido || self.origen.verificar(base, &self.ruta) != Some(self.grupo) {
            return Ok(false);
        }
        let f = fs::OpenOptions::new()
            .access_mode(DELETE | FILE_READ_ATTRIBUTES)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&self.ruta)?;
        let Ok(m) = f.metadata() else {
            return Ok(false);
        };
        if !m.is_file()
            || m.file_attributes()
                & (FILE_ATTRIBUTE_REPARSE_POINT
                    | FILE_ATTRIBUTE_SYSTEM
                    | FILE_ATTRIBUTE_READONLY
                    | FILE_ATTRIBUTE_OFFLINE)
                != 0
            || m.len() != self.bytes
            || m.last_write_time() != self.fecha
            || m.creation_time() != self.creacion
        {
            return Ok(false);
        }
        // SAFETY: el handle pertenece al archivo abierto en modo exclusivo; las
        // rutas se comprueban antes de marcar el archivo para eliminación.
        unsafe {
            let h = f.as_raw_handle();
            let mut info = BY_HANDLE_FILE_INFORMATION::default();
            if GetFileInformationByHandle(h, &mut info) == 0
                || info.nNumberOfLinks != 1
                || self.identidad
                    != (
                        info.dwVolumeSerialNumber,
                        info.nFileIndexHigh,
                        info.nFileIndexLow,
                    )
            {
                return Ok(false);
            }
            let mut ruta = vec![0u16; 32768];
            let n = GetFinalPathNameByHandleW(h, ruta.as_mut_ptr(), ruta.len() as u32, 0) as usize;
            if n == 0 || n >= ruta.len() {
                return Ok(false);
            }
            use std::os::windows::ffi::OsStringExt;
            let real = PathBuf::from(std::ffi::OsString::from_wide(&ruta[..n]));
            if real != self.ruta || !real.starts_with(base) {
                return Ok(false);
            }
            let borrar = FILE_DISPOSITION_INFO { DeleteFile: true };
            Ok(SetFileInformationByHandle(
                h,
                FileDispositionInfo,
                (&borrar as *const FILE_DISPOSITION_INFO).cast(),
                std::mem::size_of_val(&borrar) as u32,
            ) != 0)
        }
    }
}

/// Espacio libre en la unidad del perfil local, sin estimaciones.
pub fn espacio_libre_local() -> Option<u64> {
    let ruta = std::env::var_os("LOCALAPPDATA")?;
    use std::os::windows::ffi::OsStrExt;
    let w: Vec<_> = ruta.encode_wide().chain(Some(0)).collect();
    let mut n = 0;
    // SAFETY: directorio terminado en cero y salida local válida.
    (unsafe {
        GetDiskFreeSpaceExW(
            w.as_ptr(),
            &mut n,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } != 0)
        .then_some(n)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultadoLimpieza {
    pub eliminados: usize,
    pub bytes: u64,
    pub omitidos: usize,
    pub sin_procesar: usize,
    pub sin_elegir: usize,
    pub aplicacion_abierta: usize,
    pub fuera_de_regla: usize,
    pub en_uso: usize,
    pub libre_antes: Option<u64>,
    pub libre_despues: Option<u64>,
}

impl ResultadoLimpieza {
    /// Distingue los bytes de archivos procesados de la variación real de espacio libre.
    pub fn mensaje(&self) -> String {
        let delta = self
            .libre_antes
            .zip(self.libre_despues)
            .map_or("Espacio libre no disponible".into(), |(a, b)| {
                format!(
                    "Espacio libre en la unidad del perfil {:+.2} MB (incluye otros cambios del equipo)",
                    (b as f64 - a as f64) / 1e6
                )
            });
        format!(
            "{} eliminados · {:.2} MB de archivos procesados · {} omitidos · {} sin procesar. {delta}\nOmitidos · {} sin seleccionar · {} fuera de regla o sin origen · {} de aplicaciones abiertas o sin inventario · {} en uso · {} con cambios, protección o error de acceso.",
            self.eliminados,
            self.bytes as f64 / 1e6,
            self.omitidos,
            self.sin_procesar,
            self.sin_elegir,
            self.fuera_de_regla,
            self.aplicacion_abierta,
            self.en_uso,
            self.omitidos.saturating_sub(
                self.sin_elegir + self.fuera_de_regla + self.en_uso + self.aplicacion_abierta
            )
        )
    }
}

/// Elimina únicamente los archivos elegidos que sigan superando todas las
/// comprobaciones del propio `Archivo::eliminar`; nunca borra carpetas.
pub fn limpiar_archivos(
    lista: &[Archivo],
    progreso: &AtomicUsize,
    detener: &AtomicBool,
) -> ResultadoLimpieza {
    let activas = if lista
        .iter()
        .any(|f| f.elegido && aplicacion(f.grupo).is_some())
    {
        grupos_activos()
    } else {
        [false; CATEGORIAS.len()]
    };
    limpiar_verificados(lista, progreso, detener, &activas)
}

pub(super) fn limpiar_verificados(
    lista: &[Archivo],
    progreso: &AtomicUsize,
    detener: &AtomicBool,
    activas: &[bool; CATEGORIAS.len()],
) -> ResultadoLimpieza {
    let mut aplicacion_abierta = 0;
    let bases = Origen::TODOS.map(|o| (o, o.raiz()));
    let libre_antes = espacio_libre_local();
    let mut eliminados = 0;
    let mut bytes = 0;
    let mut hechos = 0;
    let (mut sin_elegir, mut fuera_de_regla, mut en_uso) = (0, 0, 0);
    for archivo in lista {
        if detener.load(Ordering::Relaxed) {
            break;
        }
        if !archivo.elegido {
            sin_elegir += 1;
        } else if archivo.grupo.checked_sub(1).and_then(|i| activas.get(i)) == Some(&true) {
            aplicacion_abierta += 1;
        } else if let Some((_, Some(base))) = bases.iter().find(|(o, _)| *o == archivo.origen)
            && archivo.origen.verificar(base, &archivo.ruta) == Some(archivo.grupo)
        {
            match archivo.intentar_eliminar(base) {
                Ok(true) => {
                    eliminados += 1;
                    bytes += archivo.bytes;
                }
                Err(e) if matches!(e.raw_os_error(), Some(32 | 33)) => en_uso += 1,
                _ => {}
            }
        } else {
            fuera_de_regla += 1;
        }
        hechos += 1;
        progreso.fetch_add(1, Ordering::Relaxed);
    }
    ResultadoLimpieza {
        eliminados,
        bytes,
        omitidos: hechos - eliminados,
        sin_procesar: lista.len() - hechos,
        sin_elegir,
        aplicacion_abierta,
        fuera_de_regla,
        en_uso,
        libre_antes,
        libre_despues: espacio_libre_local(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultadoImpulso {
    pub afectados: Vec<u32>,
    pub aplicados: usize,
    pub intentados: usize,
    pub sin_lectura: usize,
    pub cambio: i128,
    pub disponible_inicial: u64,
    pub disponible_final: u64,
}

impl ResultadoImpulso {
    fn resumen(&self) -> (String, Option<u64>) {
        (
            self.mensaje(),
            (self.aplicados > 0).then_some(self.disponible_inicial),
        )
    }
    pub fn mensaje(&self) -> String {
        format!(
            "Aplicados {} de {} · Sin segunda lectura {} · PID {:?}\nMemoria residente de procesos medidos {:+.1} MB\nDisponible en el equipo {:.2} → {:.2} GB ({:+.1} MB a los 2 s). Lectura posterior puntual; Windows puede volver a cargar páginas.",
            self.aplicados,
            self.intentados,
            self.sin_lectura,
            self.afectados,
            self.cambio as f64 / 1e6,
            self.disponible_inicial as f64 / 1e9,
            self.disponible_final as f64 / 1e9,
            (self.disponible_final as f64 - self.disponible_inicial as f64) / 1e6
        )
    }
}

/// Un proceso con alguna ventana abierta no debe entrar en el recorte de memoria.
#[derive(Default)]
struct Ventanas {
    reducidas: std::collections::HashSet<u32>,
    abiertas: std::collections::HashSet<u32>,
}
impl Ventanas {
    fn candidatas(mut self) -> std::collections::HashSet<u32> {
        self.reducidas
            .retain(|id| *id > 4 && *id != std::process::id() && !self.abiertas.contains(id));
        self.reducidas
    }
}
pub(crate) fn minimizadas() -> std::collections::HashSet<u32> {
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM},
        UI::WindowsAndMessaging::*,
    };
    unsafe extern "system" fn registrar(h: HWND, dato: LPARAM) -> i32 {
        // EnumWindows llama de forma síncrona mientras el registro sigue vivo.
        unsafe {
            let v = &mut *(dato as *mut Ventanas);
            if IsWindowVisible(h) != 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                if IsIconic(h) == 0 || h == GetForegroundWindow() {
                    v.abiertas.insert(pid);
                } else if GetWindow(h, GW_OWNER).is_null() && GetWindowTextLengthW(h) > 0 {
                    v.reducidas.insert(pid);
                }
            }
        }
        1
    }
    let mut v = Ventanas::default();
    // No actuar con una enumeración incompleta.
    if unsafe { EnumWindows(Some(registrar), &mut v as *mut _ as LPARAM) } == 0 {
        return Default::default();
    }
    v.candidatas()
}
#[test]
fn solo_aplicaciones_totalmente_minimizadas() {
    let v = Ventanas {
        reducidas: [0, 4, std::process::id(), 999999, 999997].into(),
        abiertas: [999999].into(),
    };
    assert_eq!(v.candidatas(), [999997].into());
}

fn aplicar_recorte(objetivos: &[(u32, u64)]) -> ResultadoImpulso {
    let mut equipo = sysinfo::System::new();
    equipo.refresh_memory();
    let inicial = equipo.available_memory();
    let mut afectados = Vec::new();
    let mut aplicados = 0;
    let mut cambio = 0_i128;
    let mut sin_lectura = 0;
    for &(pid, inicio) in objetivos {
        equipo.refresh_memory();
        if !super::impulso::presion(equipo.total_memory(), equipo.available_memory()) {
            break;
        }
        if !minimizadas().contains(&pid) {
            continue;
        }
        if let Some((antes, despues)) = recortar(pid, inicio) {
            afectados.push(pid);
            aplicados += 1;
            if let Some(valor) = despues {
                cambio += valor as i128 - antes as i128;
            } else {
                sin_lectura += 1;
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_secs(2));
    equipo.refresh_memory();
    ResultadoImpulso {
        afectados,
        aplicados,
        intentados: objetivos.len(),
        sin_lectura,
        cambio,
        disponible_inicial: inicial,
        disponible_final: equipo.available_memory(),
    }
}

#[derive(Default)]
pub struct Tareas {
    pub progreso: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub detener: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub total: usize,
    pub candidatos: Vec<(sysinfo::Pid, u64)>,
    pub seleccion: Vec<(u32, u64)>,
    pub impulso: Option<Receiver<(String, Option<u64>)>>,
    seguimiento: Option<(Instant, u64, bool)>,
    pub resultado_impulso: String,
    pub vigilancia: super::impulso::Vigilancia,
    pub pagina: usize,
    pub categoria: usize,
    pub buscar: String,

    pub borrando: Option<Receiver<String>>,
    pub informe: String,
    pub red: Option<Receiver<String>>,
    pub diagnostico: String,
    pub externos: Option<Vec<super::sensores::Sensor>>,
    pub externos_rx: Option<Receiver<Vec<super::sensores::Sensor>>>,
    pub sensores: Vec<super::sensores::Sensor>,
    pub consulta: bool,
    pub hora: Option<Instant>,
    pub objetivo: Option<(u32, u64)>,
    pub memoria: String,
    pub adaptadores: Vec<super::red::AdaptadorDetallado>,
    pub adaptadores_rx: Option<Receiver<Vec<super::red::AdaptadorDetallado>>>,
    pub velocidad: Option<Receiver<super::velocidad::ResultadoVelocidad>>,
    pub resultado_velocidad: super::velocidad::ResultadoVelocidad,
    pub estados_seguridad: Vec<super::seguridad::EstadoSeguridad>,
    pub seguridad_rx: Option<Receiver<Vec<super::seguridad::EstadoSeguridad>>>,
    pub duracion_impulso_ms: u64,
    pub duracion_red_ms: u64,
    pub duracion_limpieza_ms: u64,
    inicio_impulso: Option<Instant>,
    inicio_red: Option<Instant>,
    inicio_limpieza: Option<Instant>,
}

use super::trabajos::ejecutar;

fn recibir<T: Default>(canal: &mut Option<Receiver<T>>) -> Option<T> {
    let resultado = match canal.as_ref()?.try_recv() {
        Ok(v) => v,
        Err(TryRecvError::Empty) => return None,
        Err(_) => T::default(),
    };
    *canal = None;
    Some(resultado)
}

impl Tareas {
    pub fn seguir(
        &mut self,
        ahora: Instant,
        disponible: u64,
        historial: &mut super::historial::Historial,
    ) {
        let Some((inicio, base, primera)) = self.seguimiento else {
            return;
        };
        let segundos = ahora.saturating_duration_since(inicio).as_secs();
        if segundos < if primera { 180 } else { 30 } {
            return;
        }
        let dato = format!(
            "A los {segundos} s del resultado · RAM disponible del equipo {:.2} GB ({:+.1} MB frente al inicio). Incluye otros procesos.",
            disponible as f64 / 1e9,
            (disponible as f64 - base as f64) / 1e6
        );
        if !self.resultado_impulso.is_empty() {
            self.resultado_impulso.push('\n');
            self.resultado_impulso.push_str(&dato);
        }
        historial.registrar("Seguimiento de RAM", &dato, "", "", 0, false);
        self.seguimiento = (segundos < 180).then_some((inicio, base, true));
    }
    pub fn liberar_inactivas(&mut self) {
        if self.impulso.is_some() || self.borrando.is_some() || self.vigilancia.en_pausa() {
            return;
        }
        self.resultado_impulso.clear();
        self.inicio_impulso = Some(Instant::now());
        self.seguimiento = None;
        self.impulso = Some(ejecutar(|| {
            let objetivos = match super::impulso::seleccionar() {
                Ok(ids) => ids,
                Err(mensaje) => return (mensaje, None),
            };
            aplicar_recorte(&objetivos).resumen()
        }));
    }
    pub fn impulsar(&mut self) {
        if self.impulso.is_some() || self.borrando.is_some() || self.seleccion.is_empty() {
            return;
        }
        if self.vigilancia.en_pausa() {
            self.resultado_impulso =
                "Hay una pausa de cinco minutos entre recortes. Sin cambios.".into();
            return;
        }
        let objetivos = std::mem::take(&mut self.seleccion);
        self.resultado_impulso.clear();
        self.inicio_impulso = Some(Instant::now());
        self.seguimiento = None;
        self.impulso = Some(ejecutar(move || {
            match super::impulso::seleccionar_entre(Some(&objetivos)) {
                Ok(validados) => aplicar_recorte(&validados).resumen(),
                Err(mensaje) => (mensaje, None),
            }
        }));
    }
    pub fn limpiar(&mut self, lista: Vec<Archivo>) {
        if self.borrando.is_some() || self.impulso.is_some() {
            return;
        }
        self.informe.clear();
        self.inicio_limpieza = Some(Instant::now());
        self.progreso = Default::default();
        self.detener = Default::default();
        self.total = lista.len();
        let progreso = self.progreso.clone();
        let detener = self.detener.clone();
        self.borrando = Some(ejecutar(move || {
            limpiar_archivos(&lista, &progreso, &detener).mensaje()
        }));
    }
    pub fn actualizar(&mut self, historial: &mut super::historial::Historial) -> bool {
        if let Some(v) = recibir(&mut self.externos_rx) {
            self.externos = Some(v);
        }
        if let Some((v, base)) = recibir(&mut self.impulso) {
            if let Some(antes) = base {
                self.vigilancia.registrar();
                self.seguimiento = Some((Instant::now(), antes, false));
            }
            self.resultado_impulso = v;
            if !self.memoria.is_empty() {
                self.memoria = self.resultado_impulso.clone();
            }
            self.duracion_impulso_ms = self
                .inicio_impulso
                .take()
                .map_or(0, |t| t.elapsed().as_millis() as u64);
            if self.resultado_impulso.is_empty() {
                self.resultado_impulso = "Tarea interrumpida".into();
            }
            self.resultado_impulso
                .push_str(&format!(" · {} ms", self.duracion_impulso_ms));
            historial.registrar(
                "Impulso de RAM",
                &self.resultado_impulso,
                "",
                "",
                self.duracion_impulso_ms,
                false,
            );
        }
        if let Some(v) = recibir(&mut self.red) {
            self.diagnostico = v;
            self.duracion_red_ms = self
                .inicio_red
                .take()
                .map_or(0, |t| t.elapsed().as_millis() as u64);
            if self.diagnostico.is_empty() {
                self.diagnostico = "Tarea interrumpida".into();
            }
            historial.registrar(
                "Diagnóstico de red",
                &self.diagnostico,
                "",
                "",
                self.duracion_red_ms,
                false,
            );
        }
        if let Some(v) = recibir(&mut self.adaptadores_rx) {
            self.adaptadores = v;
        }
        if let Some(v) = recibir(&mut self.velocidad) {
            historial.registrar(
                "Prueba de velocidad",
                &v.resumen(),
                "",
                "",
                v.duracion_ms,
                false,
            );
            self.resultado_velocidad = v;
        }
        if let Some(v) = recibir(&mut self.seguridad_rx) {
            self.estados_seguridad = v;
        }
        if let Some(v) = recibir(&mut self.borrando) {
            self.informe = v;
            self.duracion_limpieza_ms = self
                .inicio_limpieza
                .take()
                .map_or(0, |t| t.elapsed().as_millis() as u64);
            if self.informe.is_empty() {
                self.informe = "Tarea interrumpida".into();
            }
            historial.registrar(
                "Limpieza de archivos",
                &self.informe,
                "",
                "",
                self.duracion_limpieza_ms,
                false,
            );

            return true;
        }
        false
    }
    pub fn cargar_detalle_red(&mut self) {
        if self.adaptadores_rx.is_some() {
            return;
        }
        self.adaptadores_rx = Some(ejecutar(super::red::adaptadores_detallados));
    }
    pub fn cargar_seguridad(&mut self) {
        if self.seguridad_rx.is_some() {
            return;
        }
        self.seguridad_rx = Some(ejecutar(super::seguridad::leer));
    }
    pub fn probar_velocidad(&mut self) {
        if self.velocidad.is_some() {
            return;
        }
        self.resultado_velocidad = Default::default();
        self.velocidad = Some(ejecutar(super::velocidad::probar));
    }
    pub fn conexion(&mut self) {
        if self.red.is_some() {
            return;
        }
        self.diagnostico.clear();
        self.inicio_red = Some(Instant::now());
        self.red = Some(ejecutar(|| probar_conexion().unwrap_or_else(|e| e)));
    }
}

fn probar_conexion() -> Result<String, String> {
    use std::net::{TcpStream, ToSocketAddrs};
    let t = Instant::now();
    let Ok(direcciones) = ("www.microsoft.com", 443).to_socket_addrs() else {
        return Err("No se pudo resolver www.microsoft.com.".into());
    };
    let dns = t.elapsed().as_millis();
    let mut direcciones: Vec<_> = direcciones.take(4).collect();
    if direcciones.is_empty() {
        return Err("El DNS no devolvió direcciones para www.microsoft.com.".into());
    }
    let primera_ip = direcciones
        .first()
        .map_or_else(|| "sin dirección".into(), |d| d.ip().to_string());
    let mut tcp = None;
    for dir in direcciones.drain(..) {
        let t = Instant::now();
        if TcpStream::connect_timeout(&dir, std::time::Duration::from_secs(2)).is_ok() {
            tcp = Some((dir.ip().to_string(), t.elapsed().as_millis()));
            break;
        }
    }
    let muestra = super::red::muestrear_icmp([1, 1, 1, 1], 6);
    let pauta = super::motores::conexion::interpretar(&muestra.rtts, 6, tcp.is_some());
    let icmp = match (muestra.recibidos, muestra.perdida_porcentaje()) {
        (0, Some(perdida)) => format!(
            "ICMP a 1.1.1.1: sin respuesta en 6 intentos (pérdida {perdida:.0}%; puede estar bloqueado por el firewall)"
        ),
        (_, Some(perdida)) if !muestra.rtts.is_empty() => {
            let media =
                muestra.rtts.iter().map(|v| f64::from(*v)).sum::<f64>() / muestra.rtts.len() as f64;
            let jitter = super::red::jitter_ms(&muestra.rtts)
                .map_or_else(|| "sin jitter".into(), |j| format!("jitter {j:.1} ms"));
            format!(
                "ICMP a 1.1.1.1: {} de {} respuestas · media {media:.1} ms · {jitter} · pérdida {perdida:.1}%",
                muestra.recibidos, muestra.enviados
            )
        }
        _ => "ICMP a 1.1.1.1: sin medición disponible".into(),
    };
    Ok(match tcp {
        Some((ip, ms)) => format!(
            "DNS www.microsoft.com → {primera_ip} en {dns} ms\nConexión TCP a Microsoft ({ip}:443) en {ms} ms\n{icmp}\n{pauta}"
        ),
        None => format!(
            "DNS www.microsoft.com → {primera_ip} en {dns} ms\nNo se logró conectar al puerto 443 de Microsoft\n{icmp}\n{pauta}"
        ),
    })
}

// El recorte libera páginas residentes. Windows puede volver a cargarlas al instante.
pub fn misma_sesion(pid: u32) -> bool {
    // SAFETY: ProcessIdToSessionId solo lee el PID y escribe en variables locales.
    unsafe {
        let (mut sesion, mut mia) = (0, 0);
        if pid == std::process::id()
            || pid <= 4
            || ProcessIdToSessionId(pid, &mut sesion) == 0
            || ProcessIdToSessionId(std::process::id(), &mut mia) == 0
            || sesion == 0
            || sesion != mia
        {
            return false;
        }
        true
    }
}

// Se toman ambas lecturas con el mismo identificador abierto para evitar comparar procesos distintos.
fn recortar(pid: u32, inicio: u64) -> Option<(u64, Option<u64>)> {
    if !misma_sesion(pid) {
        return None;
    }
    // SAFETY: se validan sesión, PID e instante de creación antes de actuar y el
    // handle se cierra siempre; las APIs reciben estructuras locales del tamaño correcto.
    unsafe {
        let h = OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA | PROCESS_VM_READ,
            0,
            pid,
        );
        if h.is_null() {
            return None;
        }
        let mut critico = 1;
        let mut t = [FILETIME::default(); 4];
        let ok = IsProcessCritical(h, &mut critico) != 0
            && critico == 0
            && super::rendimiento::ruta_permitida(h)
            && GetProcessTimes(h, &mut t[0], &mut t[1], &mut t[2], &mut t[3]) != 0
            && (((t[0].dwHighDateTime as u64) << 32) | t[0].dwLowDateTime as u64) / 10_000_000
                == inicio + 11_644_473_600;
        let medir = || {
            let mut datos = PROCESS_MEMORY_COUNTERS::default();
            let tam = std::mem::size_of_val(&datos) as u32;
            datos.cb = tam;
            (K32GetProcessMemoryInfo(h, &mut datos, tam) != 0)
                .then_some(datos.WorkingSetSize as u64)
        };
        let resultado = if ok {
            medir().and_then(|antes| (K32EmptyWorkingSet(h) != 0).then(|| (antes, medir())))
        } else {
            None
        };
        CloseHandle(h);
        resultado
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::os::windows::process::CommandExt;
    #[test]
    fn seguimiento_acotado() {
        let mut t = Tareas::default();
        let mut h = super::super::historial::Historial::default();
        let inicio = Instant::now();
        t.seguimiento = Some((inicio, 10_000_000, false));
        t.resultado_impulso = "Prueba".into();
        for n in [2, 30, 31, 179, 180, 181] {
            t.seguir(
                inicio + std::time::Duration::from_secs(n),
                9_000_000,
                &mut h,
            );
        }
        assert_eq!(t.resultado_impulso.matches("-1.0 MB").count(), 2);
        assert!(t.seguimiento.is_none());
    }
    #[test]
    fn historial_recibe_dos_resultados_iguales_sin_duplicar() {
        let mut t = Tareas::default();
        let mut h = super::super::historial::Historial::default();
        for _ in 0..2 {
            let (tx, rx) = std::sync::mpsc::channel();
            t.impulso = Some(rx);
            tx.send(("mismo resultado".into(), None)).unwrap();
            t.actualizar(&mut h);
            t.actualizar(&mut h);
        }
        assert_eq!(h.entradas.len(), 2);
    }
    #[test]
    fn caches_no_incluyen_sesiones() {
        for origen in [Origen::Edge, Origen::Brave, Origen::Chrome] {
            assert!(
                origen
                    .clasificar(std::path::Path::new("456789012345abcd_0"))
                    .is_some()
            );
            for nombre in ["Cookies", "Login Data", "History", "archivo.tmp", "index"] {
                assert_eq!(origen.clasificar(std::path::Path::new(nombre)), None);
            }
        }
        assert_eq!(
            Origen::Windows.clasificar(std::path::Path::new("setup.exe")),
            None
        );
    }
    #[test]
    fn categorias_respetan_su_directorio() {
        for origen in [Origen::Volcados, Origen::DirectX, Origen::Informes] {
            assert_eq!(
                origen.clasificar(std::path::Path::new("personal.pdf")),
                None
            );
        }
        assert_eq!(
            Origen::Volcados.clasificar(std::path::Path::new("app.DMP")),
            Some(4)
        );
        assert_eq!(
            Origen::DirectX.clasificar(std::path::Path::new("shader.idx")),
            Some(5)
        );
        assert_eq!(
            Origen::Miniaturas.clasificar(std::path::Path::new("thumbcache_256.db")),
            Some(7)
        );
        assert_eq!(
            Origen::Miniaturas.clasificar(std::path::Path::new("iconcache_idx.db")),
            Some(7)
        );
        assert_eq!(
            Origen::Miniaturas.clasificar(std::path::Path::new("otra_cosa.db")),
            None
        );
    }
    #[test]
    fn elimina_solo_el_archivo_de_prueba_que_no_cambio() {
        let carpeta = std::env::temp_dir().join(format!("pulzeh-prueba-{}", std::process::id()));
        fs::create_dir(&carpeta).unwrap();
        let base = fs::canonicalize(carpeta).unwrap();
        let ruta = base.join("ejemplo.tmp");
        fs::write(&ruta, b"dato").unwrap();
        let m = fs::metadata(&ruta).unwrap();
        let mut archivo = Archivo {
            identidad: identidad_unica(&ruta).unwrap(),
            ruta: ruta.clone(),
            fecha: m.last_write_time(),
            creacion: m.creation_time(),
            bytes: m.len(),
            grupo: 1,
            origen: Origen::Temporal,
            elegido: false,
        };
        assert!(!archivo.eliminar(&base));
        archivo.elegido = true;
        assert!(!archivo.eliminar(&base.join("otro")));
        archivo.bytes += 1;
        assert!(!archivo.eliminar(&base));
        archivo.bytes -= 1;
        // Mismo tamaño pero contenido y fecha distintos: también se rechaza.
        fs::write(&ruta, b"otro").unwrap();
        let f = fs::OpenOptions::new().write(true).open(&ruta).unwrap();
        f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(2))
            .unwrap();
        drop(f);
        assert_ne!(
            fs::metadata(&ruta).unwrap().last_write_time(),
            archivo.fecha
        );
        assert!(!archivo.eliminar(&base));
        archivo.fecha = fs::metadata(&ruta).unwrap().last_write_time();
        let enlace = base.join("segundo.tmp");
        fs::hard_link(&ruta, &enlace).unwrap();
        assert!(identidad_unica(&ruta).is_none());
        assert!(!archivo.eliminar(&base));
        fs::remove_file(enlace).unwrap();
        assert!(identidad_unica(&ruta).is_some());
        archivo.identidad.2 ^= 1;
        assert!(!archivo.eliminar(&base));
        archivo.identidad.2 ^= 1;
        assert!(archivo.eliminar(&base));
        assert!(!archivo.ruta.exists());
        fs::remove_dir(base).unwrap();
    }
    #[test]
    fn limpieza_en_perfil_desechable() {
        const MARCA: &str = "PULZEH_PRUEBA_DISCO";
        if std::env::var_os(MARCA).is_none() {
            let base = std::env::temp_dir().join(format!("pulzeh-perfil-{}", std::process::id()));
            fs::create_dir(&base).unwrap();
            let hijo = std::process::Command::new(std::env::current_exe().unwrap())
                .env(MARCA, "1")
                .env("LOCALAPPDATA", &base)
                .args([
                    "--exact",
                    "sistema::mantenimiento::pruebas::limpieza_en_perfil_desechable",
                    "--nocapture",
                ])
                .creation_flags(0x08000000)
                .status()
                .unwrap();
            assert!(hijo.success());
            fs::remove_dir(base).unwrap();
            return;
        }
        let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Temp");
        fs::create_dir(&dir).unwrap();
        let base = fs::canonicalize(&dir).unwrap();
        let mut lista = Vec::new();
        for nombre in ["control.tmp", "modificado.tmp", "excluido.tmp"] {
            let ruta = base.join(nombre);
            let mut archivo = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&ruta)
                .unwrap();
            use std::io::Write;
            archivo.write_all(&vec![23; 1_000_000]).unwrap();
            drop(archivo);
            let m = fs::metadata(&ruta).unwrap();
            lista.push(Archivo {
                identidad: identidad_unica(&ruta).unwrap(),
                origen: Origen::Temporal,
                grupo: 1,
                ruta,
                bytes: m.len(),
                fecha: m.last_write_time(),
                creacion: m.creation_time(),
                elegido: nombre != "excluido.tmp",
            });
        }
        fs::write(&lista[1].ruta, b"cambio").unwrap();
        let avance = AtomicUsize::new(0);
        assert_eq!(
            limpiar_archivos(&lista, &avance, &AtomicBool::new(true)).sin_procesar,
            3
        );
        let bloqueo = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&lista[0].ruta)
            .unwrap();
        let bloqueado = limpiar_archivos(&lista[..1], &avance, &AtomicBool::new(false));
        assert_eq!((bloqueado.eliminados, bloqueado.en_uso), (0, 1));
        drop(bloqueo);
        let inicio = Instant::now();
        let r = limpiar_archivos(&lista, &avance, &AtomicBool::new(false));
        println!("Limpieza aislada {:?} {r:?}", inicio.elapsed());
        assert_eq!((r.bytes, r.eliminados, r.omitidos), (1_000_000, 1, 2));
        assert!(!lista[0].ruta.exists());
        for f in &lista[1..] {
            fs::remove_file(&f.ruta).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn rechaza_el_propio_proceso() {
        assert!(recortar(std::process::id(), 0).is_none());
    }
    #[test]
    #[ignore]
    fn auxiliar_ram() {
        let carga = vec![31_u8; 32_000_000];
        let larga = std::env::var_os("PULZEH_MEDIR_AUXILIAR").is_some();
        std::thread::sleep(std::time::Duration::from_secs(if larga { 200 } else { 5 }));
        std::hint::black_box(carga);
    }
    #[test]
    fn tiempo_de_reactivacion_aislado() {
        use std::io::{BufRead, Write};
        use std::process::Stdio;
        const MARCA: &str = "PULZEH_MEDIR_REACTIVACION";
        if std::env::var_os(MARCA).is_some() {
            let mut memoria = vec![5u8; 32 * 1024 * 1024];
            println!("\nPREPARADO");
            for linea in std::io::stdin().lock().lines() {
                if linea.unwrap() != "leer" {
                    break;
                }
                let inicio = Instant::now();
                for bloque in memoria.chunks_mut(4096) {
                    bloque[0] = bloque[0].wrapping_add(1);
                }
                std::hint::black_box(&memoria);
                println!("LECTURA {}", inicio.elapsed().as_micros());
            }
            return;
        }
        let mut hijo = std::process::Command::new(std::env::current_exe().unwrap())
            .env(MARCA, "1")
            .args([
                "--exact",
                "sistema::mantenimiento::pruebas::tiempo_de_reactivacion_aislado",
                "--nocapture",
            ])
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut salida = std::io::BufReader::new(hijo.stdout.take().unwrap()).lines();
        let mut entrada = hijo.stdin.take().unwrap();
        assert!(salida.by_ref().any(|v| v.unwrap() == "PREPARADO"));
        let id = sysinfo::Pid::from_u32(hijo.id());
        let mut sistema = sysinfo::System::new();
        sistema.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[id]), true);
        let inicio = sistema.process(id).unwrap().start_time();
        let mut series = [Vec::new(), Vec::new()];
        for ronda in 0..5 {
            for paso in 0..2 {
                let i = (ronda + paso) % 2;
                if i == 1 {
                    assert!(recortar(hijo.id(), inicio).is_some());
                }
                writeln!(entrada, "leer").unwrap();
                let linea = salida.next().unwrap().unwrap();
                series[i].push(
                    linea
                        .strip_prefix("LECTURA ")
                        .unwrap()
                        .parse::<u64>()
                        .unwrap(),
                );
            }
        }
        drop(entrada);
        assert!(hijo.wait().unwrap().success());
        for serie in &mut series {
            serie.sort_unstable();
        }
        println!(
            "Reactivación 32 MiB · 5 rondas · mediana sin recorte {} us · tras recorte {} us",
            series[0][2], series[1][2]
        );
    }

    #[test]
    fn impulso_solo_sobre_auxiliar_propio() {
        let mut hijo = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "sistema::mantenimiento::pruebas::auxiliar_ram",
            ])
            .creation_flags(0x08000000)
            .spawn()
            .unwrap();
        let pid = hijo.id();
        std::thread::sleep(std::time::Duration::from_millis(650));
        let mut sistema = sysinfo::System::new();
        let id = sysinfo::Pid::from_u32(pid);
        sistema.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[id]),
            true,
            sysinfo::ProcessRefreshKind::nothing().with_memory(),
        );
        let inicio = sistema.process(id).unwrap().start_time();
        assert!(recortar(pid, inicio + 1).is_none());
        let (antes, despues) = recortar(pid, inicio).unwrap();
        println!("Auxiliar antes {antes} B, después {} B", despues.unwrap());
        assert!(hijo.wait().unwrap().success());
    }

    #[test]
    #[ignore = "Medición de tres minutos en un proceso sintético"]
    fn seguimiento_aislado() {
        let mut hijo = std::process::Command::new(std::env::current_exe().unwrap())
            .env("PULZEH_MEDIR_AUXILIAR", "1")
            .args([
                "--ignored",
                "--exact",
                "sistema::mantenimiento::pruebas::auxiliar_ram",
            ])
            .creation_flags(0x08000000)
            .spawn()
            .unwrap();
        let id = sysinfo::Pid::from_u32(hijo.id());
        let mut sistema = sysinfo::System::new();
        let mut medir = || {
            sistema.refresh_processes_specifics(
                sysinfo::ProcessesToUpdate::Some(&[id]),
                true,
                sysinfo::ProcessRefreshKind::nothing()
                    .with_memory()
                    .with_cpu(),
            );
            let p = sistema.process(id).unwrap();
            (p.start_time(), p.memory(), p.cpu_usage())
        };
        std::thread::sleep(std::time::Duration::from_secs(1));
        let (inicio, _, _) = medir();
        let eco =
            super::super::rendimiento::Eficiencia::activar(hijo.id(), inicio, "Auxiliar".into());
        println!("EcoQoS y restauración {:?}", eco.map(|e| e.restaurar()));
        std::thread::sleep(std::time::Duration::from_secs(1));
        println!("Antes {:?}", medir());
        let reloj = Instant::now();
        let (antes, despues) = recortar(hijo.id(), inicio).unwrap();
        println!(
            "Recorte {antes} -> {despues:?} bytes en {:?}",
            reloj.elapsed()
        );
        for segundos in [2, 30, 180] {
            std::thread::sleep(
                std::time::Duration::from_secs(segundos).saturating_sub(reloj.elapsed()),
            );
            println!("{segundos} s {:?}", medir());
        }
        hijo.kill().unwrap();
        hijo.wait().unwrap();
    }
}
