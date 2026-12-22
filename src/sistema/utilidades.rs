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
    pub inicio: Option<Vec<super::inicio::AppInicio>>,
    inicio_rx: Option<std::sync::mpsc::Receiver<Vec<super::inicio::AppInicio>>>,
}
pub const TIPOS_ARCHIVO: [&str; 8] = [
    "Documentos",
    "Imágenes",
    "Vídeos",
    "Audio",
    "Comprimidos",
    "Instaladores",
    "Código y datos",
    "Otros",
];

#[derive(Default)]
pub struct Informe {
    pub grandes: Vec<(u64, PathBuf)>,
    pub encontrados: usize,
    pub omitidos: usize,
    pub parcial: bool,
    pub archivos: usize,
    pub bytes_totales: u64,
    pub por_tipo: [u64; 8],
}

fn clase_archivo(ruta: &std::path::Path) -> usize {
    let ext = ruta
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "rtf" | "odt"
        | "csv" => 0,
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic" | "svg"
        | "psd" => 1,
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "flv" | "m4v" | "mpg" | "mpeg" => 2,
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "wma" | "m4a" => 3,
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" | "cab" => 4,
        "exe" | "msi" | "msix" | "appx" | "dmg" => 5,
        "rs" | "c" | "h" | "cpp" | "py" | "js" | "ts" | "json" | "xml" | "yaml" | "yml" | "sql"
        | "db" | "dat" | "log" | "bin" => 6,
        _ => 7,
    }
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
        if let Some(rx) = &self.inicio_rx {
            match rx.try_recv() {
                Ok(lista) => {
                    self.inicio = Some(lista);
                    self.inicio_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.inicio = Some(Vec::new());
                    self.inicio_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
    }
    pub fn cargar_inicio(&mut self) {
        if self.inicio.is_some() || self.inicio_rx.is_some() {
            return;
        }
        self.inicio_rx = Some(super::trabajos::ejecutar(super::inicio::leer));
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
        } else if m.is_file() {
            i.archivos += 1;
            i.bytes_totales = i.bytes_totales.saturating_add(m.len());
            let ruta = e.path();
            i.por_tipo[clase_archivo(&ruta)] =
                i.por_tipo[clase_archivo(&ruta)].saturating_add(m.len());
            if m.len() >= minimo {
                i.encontrados += 1;
                cola.push(Reverse((m.len(), ruta)));
                if cola.len() > 100 {
                    cola.pop();
                }
            }
        }
    }
    i.grandes = cola.into_sorted_vec().into_iter().map(|x| x.0).collect();
    Ok(i)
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
        let archivo = raiz.join("foto.JPG");
        fs::write(&archivo, b"1234").unwrap();
        let informe = buscar(raiz.clone(), 1_000, &AtomicBool::new(false)).unwrap();
        assert_eq!(clase_archivo(&archivo), 1);
        assert!(informe.por_tipo[1] >= 4);
        assert_eq!(informe.archivos, 106);
        fs::remove_file(&archivo).unwrap();
        for n in 0..105 {
            fs::remove_file(raiz.join(n.to_string())).unwrap();
        }
        fs::remove_dir(raiz).unwrap();
    }
}
