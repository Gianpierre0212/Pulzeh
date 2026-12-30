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
    pub bloqueos: super::motores::inspeccion::Consulta,
    pub seccion: usize,
    pub carpeta: usize,
    pub minimo: usize,
    pub mensaje: String,
    pub informe: Option<Informe>,
    tarea: Option<JoinHandle<Result<Informe, String>>>,
    cancelar: Arc<AtomicBool>,
    pub inicio: Option<Vec<super::inicio::AppInicio>>,
    inicio_rx: Option<std::sync::mpsc::Receiver<Vec<super::inicio::AppInicio>>>,
    pub pareja: Option<(PathBuf, PathBuf, u64)>,
    pub inicio_borrado: Option<Instant>,
    pub eliminando: Option<std::sync::mpsc::Receiver<Result<(), String>>>,
    pub dup_carpeta: usize,
    pub duplicados: Option<super::duplicados::InformeDuplicados>,
    pub dup_mensaje: String,
    pub dup_rx:
        Option<std::sync::mpsc::Receiver<Result<super::duplicados::InformeDuplicados, String>>>,
    dup_cancel: Arc<AtomicBool>,
    pub inicio_confirmar: Option<String>,
    pub inicio_restaurar_confirmar: bool,
    pub inicio_respaldo: bool,
    pub inicio_mensaje: String,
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
    pub carpetas: Vec<(String, u64)>,
    pub encontrados: usize,
    pub omitidos: usize,
    pub parcial: bool,
    pub archivos: usize,
    pub bytes_totales: u64,
    pub antiguos: usize,
    pub bytes_antiguos: u64,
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
        self.dup_cancel.store(true, Ordering::Relaxed);
    }
    pub fn duplicados_ocupado(&self) -> bool {
        self.dup_rx.is_some() || self.eliminando.is_some()
    }
    pub fn iniciar_duplicados(&mut self) {
        if self.duplicados_ocupado() {
            return;
        }
        self.pareja = None;
        self.duplicados = None;
        self.dup_mensaje.clear();
        let Some(perfil) = std::env::var_os("USERPROFILE") else {
            self.dup_mensaje = "No se encontró el perfil local.".into();
            return;
        };
        let ruta = PathBuf::from(perfil).join(CARPETAS[self.dup_carpeta].1);
        self.dup_cancel = Arc::new(AtomicBool::new(false));
        let cancelar = self.dup_cancel.clone();
        let rx = super::trabajos::ejecutar(move || super::duplicados::buscar(&ruta, &cancelar));
        self.dup_rx = Some(rx);
    }
    pub fn detener_duplicados(&self) {
        self.dup_cancel.store(true, Ordering::Relaxed);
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
    // Conserva solo el canal de la acción confirmada al salir de Almacenamiento.
    pub fn salir_vista(&mut self) {
        let eliminando = self.eliminando.take();
        let inicio_borrado = self.inicio_borrado.take();
        *self = Self::default();
        self.eliminando = eliminando;
        self.inicio_borrado = inicio_borrado;
    }

    pub fn resultado_copia(&mut self, historial: &mut super::historial::Historial) -> bool {
        let Some(rx) = &self.eliminando else {
            return false;
        };
        let resultado = rx.try_recv();
        if matches!(resultado, Err(std::sync::mpsc::TryRecvError::Empty)) {
            return false;
        }
        let exito = matches!(resultado, Ok(Ok(())));
        self.dup_mensaje = match resultado {
            Ok(Ok(())) => "Copia eliminada. Vuelve a analizar para actualizar la lista.".into(),
            Ok(Err(e)) => e,
            Err(_) => "Operación interrumpida".into(),
        };
        historial.registrar(
            "Eliminar copia duplicada",
            if exito {
                "Copia eliminada y original conservado"
            } else {
                "Eliminación sin confirmar"
            },
            "",
            "",
            self.inicio_borrado
                .take()
                .map_or(0, |t| t.elapsed().as_millis() as u64),
            false,
        );
        self.eliminando = None;
        self.duplicados = None;
        exito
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
        if let Some(rx) = &self.dup_rx {
            match rx.try_recv() {
                Ok(Ok(datos)) => {
                    self.duplicados = Some(datos);
                    self.dup_rx = None;
                }
                Ok(Err(e)) => {
                    self.dup_mensaje = e;
                    self.dup_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.dup_mensaje = "Análisis de duplicados interrumpido.".into();
                    self.dup_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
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
        self.inicio_respaldo = super::inicio::hay_respaldo();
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
    let mut subcarpetas: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    if !super::mantenimiento::directorio_local(&raiz) {
        return Err(format!("Carpeta local no disponible: {}", raiz.display()));
    }
    let mut pila =
        vec![fs::read_dir(&raiz).map_err(|e| format!("No se pudo leer la carpeta: {e}"))?];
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
            if m.modified()
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|d| d.as_secs() >= 365 * 86400)
            {
                i.antiguos += 1;
                i.bytes_antiguos = i.bytes_antiguos.saturating_add(m.len());
            }
            let ruta = e.path();
            let carpeta = match ruta.strip_prefix(&raiz) {
                Ok(rel) if rel.components().count() == 1 => "(archivos sueltos)".to_owned(),
                Ok(rel) => rel
                    .components()
                    .next()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .unwrap_or_else(|| "(otros)".into()),
                Err(_) => "(otros)".into(),
            };
            let total_carpeta = subcarpetas.entry(carpeta).or_default();
            *total_carpeta = total_carpeta.saturating_add(m.len());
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
    i.carpetas = subcarpetas.into_iter().collect();
    i.carpetas
        .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    i.carpetas.truncate(12);
    Ok(i)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn copia_al_cambiar_de_vista() {
        let mut u = Utilidades::default();
        let mut h = crate::sistema::historial::Historial::default();
        let (tx, rx) = std::sync::mpsc::channel();
        u.eliminando = Some(rx);
        u.salir_vista();
        assert!(!u.resultado_copia(&mut h));
        assert!(h.entradas.is_empty());
        tx.send(Ok(())).unwrap();
        assert!(u.resultado_copia(&mut h));
        assert!(!u.resultado_copia(&mut h));
        assert_eq!(h.entradas.len(), 1);
        let (tx, rx) = std::sync::mpsc::channel();
        u.eliminando = Some(rx);
        tx.send(Err("ruta privada".into())).unwrap();
        assert!(!u.resultado_copia(&mut h));
        assert_eq!(h.entradas.len(), 2);
        assert!(!h.entradas[0].resultado.contains("privada"));
    }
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
