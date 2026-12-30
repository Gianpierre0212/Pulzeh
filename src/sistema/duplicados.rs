//! Búsqueda de archivos duplicados por contenido real.
//!
//! El análisis solo lee. El borrado individual requiere confirmación y una comparación nueva. Los enlaces
//! duros al mismo archivo físico se cuentan aparte y no se muestran como
//! duplicados. Los grupos se confirman comparando byte a byte, sin depender
//! únicamente de un hash.
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrupoDuplicados {
    pub bytes: u64,
    pub archivos: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InformeDuplicados {
    pub grupos: Vec<GrupoDuplicados>,
    pub archivos: usize,
    pub candidatos: usize,
    pub bytes_analizados: u64,
    pub bytes_duplicados: u64,
    pub enlaces_duros: usize,
    pub omitidos: usize,
    pub parcial: bool,
}

impl InformeDuplicados {
    pub fn bytes_recuperables(&self) -> u64 {
        self.bytes_duplicados
    }
}

const MAX_ENTRADAS: usize = 120_000;
const MAX_CANDIDATOS: usize = 8_000;
const MAX_BYTES_COMPARADOS: u64 = 256 * 1024 * 1024;
const MAX_SEGUNDOS: u64 = 15;
const PREFIJO: usize = 64 * 1024;

fn local(m: &fs::Metadata) -> bool {
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_SYSTEM,
    };
    m.file_attributes()
        & (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_SYSTEM)
        == 0
        && !m.is_symlink()
}

fn identidad(ruta: &Path) -> Option<(u32, u64)> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, CreateFileW, FILE_FLAG_OPEN_REPARSE_POINT,
        FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        GetFileInformationByHandle, OPEN_EXISTING,
    };
    let ruta_w: Vec<u16> = ruta.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: la ruta está terminada en cero; el handle se valida y se cierra
    // siempre; la estructura de salida es local del tamaño que espera Win32.
    unsafe {
        let h = CreateFileW(
            ruta_w.as_ptr(),
            FILE_READ_ATTRIBUTES,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT,
            std::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            return None;
        }
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        let ok = GetFileInformationByHandle(h, &mut info);
        CloseHandle(h);
        (ok != 0).then_some((
            info.dwVolumeSerialNumber,
            (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        ))
    }
}

fn prefijo(ruta: &Path, bytes: u64) -> Option<Vec<u8>> {
    let mut archivo = File::open(ruta).ok()?;
    let mut datos = vec![0u8; bytes.min(PREFIJO as u64) as usize];
    let mut leidos = 0;
    while leidos < datos.len() {
        match archivo.read(&mut datos[leidos..]) {
            Ok(0) => break,
            Ok(n) => leidos += n,
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    datos.truncate(leidos);
    Some(datos)
}

fn huella(datos: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for &b in datos {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn contenido_igual(a: &Path, b: &Path, cancelar: &AtomicBool, inicio: Instant) -> Option<bool> {
    let fa = File::open(a).ok()?;
    let fb = File::open(b).ok()?;
    comparar(&fa, &fb, cancelar, inicio)
}
fn comparar(fa: &File, fb: &File, cancelar: &AtomicBool, inicio: Instant) -> Option<bool> {
    let mut ra = BufReader::with_capacity(64 * 1024, fa);
    let mut rb = BufReader::with_capacity(64 * 1024, fb);
    let mut ba = [0u8; 64 * 1024];
    let mut bb = [0u8; 64 * 1024];
    loop {
        if cancelar.load(Ordering::Relaxed) || inicio.elapsed().as_secs() >= MAX_SEGUNDOS {
            return None;
        }
        let na = leer_bloque(&mut ra, &mut ba)?;
        let nb = leer_bloque(&mut rb, &mut bb)?;
        if na != nb || ba[..na] != bb[..nb] {
            return Some(false);
        }
        if na == 0 {
            return Some(true);
        }
    }
}

fn leer_bloque<R: Read>(r: &mut R, destino: &mut [u8]) -> Option<usize> {
    let mut total = 0;
    while total < destino.len() {
        match r.read(&mut destino[total..]) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    Some(total)
}

/// Escanea `raiz` de forma acotada y devuelve los grupos de archivos idénticos.
pub fn buscar(raiz: &Path, cancelar: &AtomicBool) -> Result<InformeDuplicados, String> {
    let inicio = Instant::now();
    if !super::mantenimiento::directorio_local(raiz) {
        return Err("Carpeta no verificable".into());
    }
    let meta_raiz = fs::symlink_metadata(raiz).map_err(|_| "Carpeta no disponible".to_owned())?;
    if !meta_raiz.is_dir() || !local(&meta_raiz) {
        return Err("La carpeta no es local o es un enlace.".into());
    }
    let mut informe = InformeDuplicados::default();
    type ArchivoCandidato = (PathBuf, Option<(u32, u64)>);
    let mut por_tamano: HashMap<u64, Vec<ArchivoCandidato>> = HashMap::new();
    let mut pila =
        vec![fs::read_dir(raiz).map_err(|e| format!("No se pudo leer la carpeta: {e}"))?];
    let mut entradas = 0usize;
    while let Some(dir) = pila.last_mut() {
        if cancelar.load(Ordering::Relaxed)
            || entradas >= MAX_ENTRADAS
            || inicio.elapsed() > Duration::from_secs(MAX_SEGUNDOS)
        {
            informe.parcial = true;
            break;
        }
        let Some(entrada) = dir.next() else {
            pila.pop();
            continue;
        };
        entradas += 1;
        let Ok(archivo) = entrada else {
            informe.omitidos += 1;
            continue;
        };
        let Ok(meta) = fs::symlink_metadata(archivo.path()) else {
            informe.omitidos += 1;
            continue;
        };
        if !local(&meta) {
            informe.omitidos += 1;
            continue;
        }
        if meta.is_dir() {
            if pila.len() < 64
                && let Ok(sub) = fs::read_dir(archivo.path())
            {
                pila.push(sub);
            } else {
                informe.omitidos += 1;
            }
            continue;
        }
        if !meta.is_file() {
            continue;
        }
        let bytes = meta.len();
        if bytes == 0 {
            continue;
        }
        informe.archivos += 1;
        if informe.candidatos >= MAX_CANDIDATOS {
            informe.parcial = true;
            break;
        }
        informe.candidatos += 1;
        informe.bytes_analizados = informe.bytes_analizados.saturating_add(bytes);
        por_tamano
            .entry(bytes)
            .or_default()
            .push((archivo.path(), None));
    }

    let mut grupos = Vec::new();
    let mut presupuesto = MAX_BYTES_COMPARADOS;
    for (bytes, lista) in por_tamano {
        if lista.len() < 2 {
            continue;
        }
        if cancelar.load(Ordering::Relaxed) || inicio.elapsed() > Duration::from_secs(MAX_SEGUNDOS)
        {
            informe.parcial = true;
            break;
        }
        let mut unicos: Vec<(PathBuf, Option<(u32, u64)>)> = Vec::new();
        let mut vistos = HashMap::new();
        for (ruta, id) in lista {
            let id = id.or_else(|| identidad(&ruta));
            if let Some(id) = id
                && vistos.insert(id, ()).is_some()
            {
                informe.enlaces_duros += 1;
                continue;
            }
            unicos.push((ruta, id));
        }
        if unicos.len() < 2 {
            continue;
        }
        // Agrupamos por prefijo y confirmamos cada grupo con comparación completa.
        let mut buckets: HashMap<u64, Vec<Vec<PathBuf>>> = HashMap::new();
        for (ruta, _) in &unicos {
            if cancelar.load(Ordering::Relaxed) || inicio.elapsed().as_secs() >= MAX_SEGUNDOS {
                informe.parcial = true;
                break;
            }
            let Some(datos) = prefijo(ruta, bytes) else {
                informe.omitidos += 1;
                continue;
            };
            let h = huella(&datos);
            let candidatos = buckets.entry(h).or_default();
            let mut colocado = false;
            for grupo in candidatos.iter_mut() {
                if bytes > presupuesto {
                    informe.parcial = true;
                    break;
                }
                presupuesto = presupuesto.saturating_sub(bytes);
                if contenido_igual(&grupo[0], ruta, cancelar, inicio).unwrap_or_else(|| {
                    informe.parcial = true;
                    false
                }) {
                    grupo.push(ruta.clone());
                    colocado = true;
                    break;
                }
            }
            if !colocado {
                candidatos.push(vec![ruta.clone()]);
            }
        }
        for grupos_bucket in buckets.into_values() {
            for archivos in grupos_bucket {
                if archivos.len() > 1 {
                    informe.bytes_duplicados = informe
                        .bytes_duplicados
                        .saturating_add(bytes * (archivos.len() as u64 - 1));
                    grupos.push(GrupoDuplicados { bytes, archivos });
                }
            }
        }
    }
    grupos.sort_by(|a, b| {
        b.bytes
            .saturating_mul(b.archivos.len() as u64 - 1)
            .cmp(&a.bytes.saturating_mul(a.archivos.len() as u64 - 1))
    });
    informe.grupos = grupos;
    Ok(informe)
}

/// Verifica ambos archivos con handles exclusivos, protege la copia y borra solo por handle.
pub fn quitar(raiz: &Path, conservar: &Path, quitar: &Path, tamano: u64) -> Result<(), String> {
    use std::os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::{Foundation::GENERIC_READ, Storage::FileSystem::*};
    if !super::mantenimiento::directorio_local(raiz)
        || !fs::symlink_metadata(raiz).is_ok_and(|m| local(&m) && m.is_dir())
    {
        return Err("Carpeta no local o modificada".into());
    }
    let base = fs::canonicalize(raiz).map_err(|e| e.to_string())?;
    let abrir = |ruta: &Path, borrar: bool| -> Result<File, String> {
        let relativa = ruta.strip_prefix(raiz).map_err(|_| "Fuera del análisis")?;
        if !relativa
            .components()
            .all(|v| matches!(v, std::path::Component::Normal(_)))
        {
            return Err("Ruta no válida".into());
        }
        let mut camino = raiz.to_owned();
        for parte in relativa.components() {
            camino.push(parte);
            if !fs::symlink_metadata(&camino).is_ok_and(|m| local(&m)) {
                return Err("Enlace o archivo no local".into());
            }
        }
        let f = fs::OpenOptions::new()
            .read(true)
            .access_mode(GENERIC_READ | if borrar { DELETE } else { 0 })
            .share_mode(0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(ruta)
            .map_err(|e| e.to_string())?;
        let m = f.metadata().map_err(|e| e.to_string())?;
        if !m.is_file() || !local(&m) || m.len() != tamano || m.permissions().readonly() {
            return Err("El archivo cambió o está protegido".into());
        }
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        let mut real = vec![0u16; 32768];
        // SAFETY: archivo abierto, salida local, longitud comprobada antes de leerla.
        unsafe {
            let h = f.as_raw_handle();
            let n = GetFinalPathNameByHandleW(h, real.as_mut_ptr(), real.len() as u32, 0) as usize;
            if n == 0
                || n >= real.len()
                || std::ffi::OsString::from_wide(&real[..n]) != base.join(relativa)
                || GetFileInformationByHandle(h, &mut info) == 0
                || info.nNumberOfLinks != 1
            {
                return Err("Identidad o ruta no verificable".into());
            }
        }
        Ok(f)
    };
    let original = abrir(conservar, false)?;
    let copia = abrir(quitar, true)?;
    if comparar(&original, &copia, &AtomicBool::new(false), Instant::now()) != Some(true) {
        return Err("El contenido ya no coincide o no se pudo comprobar".into());
    }
    let borrar = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: se usa el mismo handle exclusivo comparado, con la otra copia todavía protegida.
    if unsafe {
        SetFileInformationByHandle(
            copia.as_raw_handle(),
            FileDispositionInfo,
            (&raw const borrar).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error().to_string());
    }
    drop(copia);
    drop(original);
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta(nombre: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let ruta = std::env::temp_dir().join(format!(
            "pulzeh-dup-{nombre}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&ruta).unwrap();
        ruta
    }

    #[test]
    fn conserva_original_y_rechaza_cambio() {
        let raiz = carpeta("verificacion");
        let a = raiz.join("a");
        let b = raiz.join("b");
        fs::write(&a, b"uno").unwrap();
        fs::write(&b, b"dos").unwrap();
        assert!(quitar(&raiz, &a, &b, 3).is_err());
        assert!(b.exists());
        fs::write(&b, b"uno").unwrap();
        quitar(&raiz, &a, &b, 3).unwrap();
        assert!(a.exists() && !b.exists());
        fs::remove_file(a).unwrap();
        fs::remove_dir(raiz).unwrap();
    }
    #[test]
    fn detecta_identicos_y_separa_distintos() {
        let raiz = carpeta("contenido");
        fs::write(raiz.join("a.txt"), b"mismo contenido").unwrap();
        fs::write(raiz.join("b.txt"), b"mismo contenido").unwrap();
        fs::write(raiz.join("c.txt"), b"otro contenido? ").unwrap();
        fs::write(raiz.join("vacio1"), b"").unwrap();
        fs::write(raiz.join("vacio2"), b"").unwrap();
        let r = buscar(&raiz, &AtomicBool::new(false)).unwrap();
        assert_eq!(r.grupos.len(), 1, "{r:?}");
        assert_eq!(r.grupos[0].archivos.len(), 2);
        assert_eq!(r.bytes_duplicados, 15);
        assert!(!r.parcial);
        fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn mismo_tamano_y_prefijo_distinto_no_son_duplicados() {
        let raiz = carpeta("prefijo");
        let a = vec![b'a'; 70 * 1024];
        let mut b = a.clone();
        b[68 * 1024] = b'b';
        fs::write(raiz.join("a.bin"), &a).unwrap();
        fs::write(raiz.join("b.bin"), &b).unwrap();
        let r = buscar(&raiz, &AtomicBool::new(false)).unwrap();
        assert!(r.grupos.is_empty(), "{r:?}");
        assert_eq!(r.bytes_duplicados, 0);
        fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn los_enlaces_duros_no_son_duplicados() {
        let raiz = carpeta("enlaces");
        fs::write(raiz.join("a.bin"), b"datos repetidos").unwrap();
        let enlace = raiz.join("b.bin");
        if fs::hard_link(raiz.join("a.bin"), &enlace).is_err() {
            fs::remove_dir_all(raiz).unwrap();
            return;
        }
        let r = buscar(&raiz, &AtomicBool::new(false)).unwrap();
        assert!(r.grupos.is_empty(), "{r:?}");
        assert_eq!(r.enlaces_duros, 1);
        fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn cancelacion_y_raiz_inexistente() {
        let raiz = carpeta("cancelar");
        fs::write(raiz.join("x"), b"1234").unwrap();
        let r = buscar(&raiz, &AtomicBool::new(true)).unwrap();
        assert!(r.parcial);
        assert!(buscar(&raiz.join("no-existe"), &AtomicBool::new(false)).is_err());
        fs::remove_dir_all(raiz).unwrap();
    }
}
