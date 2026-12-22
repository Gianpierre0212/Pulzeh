use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
pub const CARPETAS: [(&str, &str); 5] = [
    ("Descargas", "Downloads"),
    ("Documentos", "Documents"),
    ("Vídeos", "Videos"),
    ("Imágenes", "Pictures"),
    ("Escritorio", "Desktop"),
];
#[derive(Default)]
pub struct Utilidades {
    pub carpeta: usize,
    pub minimo: usize,
    pub mensaje: String,
    pub informe: Option<Informe>,
    tarea: Option<JoinHandle<Result<Informe, String>>>,
    cancelar: Arc<AtomicBool>,
}
#[derive(Default)]
pub struct Informe {
    pub grandes: Vec<(u64, PathBuf)>,
    pub encontrados: usize,
    pub omitidos: usize,
    pub parcial: bool,
}
impl Drop for Utilidades {
    fn drop(&mut self) {
        self.detener();
    }
}
impl Utilidades {
    pub fn ocupado(&self) -> bool {
        self.tarea.is_some()
    }
    pub fn detener(&self) {
        self.cancelar.store(true, Ordering::Relaxed);
    }
    pub fn iniciar(&mut self, mb: u64) {
        if self.ocupado() {
            return;
        }
        self.informe = None;
        self.mensaje.clear();
        let Some(perfil) = std::env::var_os("USERPROFILE") else {
            self.mensaje = "No se encontró el perfil local.".into();
            return;
        };
        let ruta = PathBuf::from(perfil).join(CARPETAS[self.carpeta].1);
        self.cancelar = Arc::default();
        let cancelar = self.cancelar.clone();
        match std::thread::Builder::new().spawn(move || buscar(ruta, mb * 1_000_000, &cancelar)) {
            Ok(t) => self.tarea = Some(t),
            Err(e) => self.mensaje = e.to_string(),
        }
    }
    pub fn recibir(&mut self) {
        if self.tarea.as_ref().is_some_and(|t| t.is_finished())
            && let Some(t) = self.tarea.take()
        {
            match t.join() {
                Ok(Ok(i)) => self.informe = Some(i),
                Ok(Err(e)) => self.mensaje = e,
                Err(_) => self.mensaje = "Análisis interrumpido".into(),
            }
        }
    }
}
fn local(m: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_REPARSE_POINT,
        };
        if m.file_attributes() & (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return false;
        }
    }
    !m.is_symlink()
}
// Solo consultamos metadatos. La cola conserva los 100 archivos mayores.
fn buscar(raiz: PathBuf, minimo: u64, cancelar: &AtomicBool) -> Result<Informe, String> {
    let inicio = Instant::now();
    let mut cola = BinaryHeap::new();
    let mut i = Informe::default();
    let mut vistos = 0;
    if !fs::symlink_metadata(&raiz).is_ok_and(|m| m.is_dir() && local(&m)) {
        return Err(format!("Carpeta local no disponible: {}", raiz.display()));
    }
    let mut pila = vec![fs::read_dir(raiz).map_err(|e| e.to_string())?];
    while let Some(dir) = pila.last_mut() {
        if cancelar.load(Ordering::Relaxed)
            || vistos >= 100_000
            || inicio.elapsed() > Duration::from_secs(15)
        {
            i.parcial = true;
            break;
        }
        let Some(entrada) = dir.next() else {
            pila.pop();
            continue;
        };
        vistos += 1;
        let Ok((e, m)) = entrada.and_then(|e| e.metadata().map(|m| (e, m))) else {
            i.omitidos += 1;
            continue;
        };
        if !local(&m) {
            i.omitidos += 1;
            continue;
        }
        if m.is_dir() {
            if pila.len() < 48
                && let Ok(sub) = fs::read_dir(e.path())
            {
                pila.push(sub)
            } else {
                i.omitidos += 1
            }
        } else if m.is_file() && m.len() >= minimo {
            i.encontrados += 1;
            cola.push(Reverse((m.len(), e.path())));
            if cola.len() > 100 {
                cola.pop();
            }
        }
    }
    i.grandes = cola.into_sorted_vec().into_iter().map(|x| x.0).collect();
    Ok(i)
}
pub fn energia() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut datos = SYSTEM_POWER_STATUS::default();
        // Windows escribe una estructura local de tamaño fijo.
        if unsafe { GetSystemPowerStatus(&mut datos) } != 0 {
            let fuente = match datos.ACLineStatus {
                1 => "Conectado",
                0 => "Sin corriente externa",
                _ => "Alimentación desconocida",
            };
            return match datos.BatteryLifePercent {
                v @ 0..=100 => format!("{fuente} · Batería {v}%"),
                _ => fuente.into(),
            };
        }
    }
    "Sin datos de energía".into()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn limita_y_ordena() {
        let raiz = std::env::temp_dir().join(format!("pulzeh-espacio-{}", std::process::id()));
        fs::create_dir(&raiz).unwrap();
        for n in 0..105 {
            fs::File::create(raiz.join(n.to_string()))
                .unwrap()
                .set_len(n)
                .unwrap();
        }
        let i = buscar(raiz.clone(), 3, &AtomicBool::new(false)).unwrap();
        assert_eq!(
            (
                i.encontrados,
                i.grandes.len(),
                i.grandes[0].0,
                i.grandes[99].0
            ),
            (102, 100, 104, 5)
        );
        assert!(
            buscar(raiz.clone(), 1, &AtomicBool::new(true))
                .unwrap()
                .parcial
        );
        for n in 0..105 {
            fs::remove_file(raiz.join(n.to_string())).unwrap();
        }
        fs::remove_dir(raiz).unwrap();
    }
}
