//! Metadato declarado por el editor. Nunca ejecutamos el comando de inicio.
use super::ancho;
use std::os::windows::fs::MetadataExt;
use windows_sys::Win32::Storage::FileSystem::*;

pub(super) fn ruta(comando: &str) -> Option<&str> {
    let c = comando.trim();
    let p = if let Some(resto) = c.strip_prefix('"') {
        let (nombre, fin) = resto.split_once('"')?;
        if !fin.is_empty() && !fin.starts_with(char::is_whitespace) {
            return None;
        }
        nombre
    } else {
        c.split_ascii_whitespace().next()?
    };
    let b = p.as_bytes();
    (b.len() > 7
        && b[0].is_ascii_alphabetic()
        && b[1..3] == *b":\\"
        && !p[3..].contains([':', '/', '"', '%', '\0'])
        && !p.split('\\').any(|s| s == ".." || s == ".")
        && p.to_ascii_lowercase().ends_with(".exe"))
    .then_some(p)
}

pub(super) fn consultar(comando: &str) -> Option<String> {
    let ruta = ruta(comando)?;
    let unidad = ancho(&ruta[..3]);
    // SAFETY: ruta raíz absoluta, local y terminada en cero.
    if unsafe { GetDriveTypeW(unidad.as_ptr()) } != 3 {
        return None;
    }
    let mut camino = std::path::PathBuf::new();
    for c in std::path::Path::new(ruta).components() {
        camino.push(c);
        if !camino.is_absolute() {
            continue;
        }
        let m = std::fs::symlink_metadata(&camino).ok()?;
        if m.file_attributes() & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_OFFLINE) != 0 {
            return None;
        }
    }
    let ruta = ancho(ruta);
    // SAFETY: Windows recibe memoria alineada y un tamaño acotado. Las referencias
    // devueltas se convierten en índices y se comprueba cada intervalo.
    unsafe {
        let n = GetFileVersionInfoSizeW(ruta.as_ptr(), std::ptr::null_mut());
        if !(1..=2_097_152).contains(&n) {
            return None;
        }
        let mut datos = vec![0u32; (n as usize).div_ceil(4)];
        if GetFileVersionInfoW(ruta.as_ptr(), 0, n, datos.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let base = datos.as_ptr();
        let bloque = std::slice::from_raw_parts(base.cast::<u16>(), n as usize / 2);
        let consultar = |clave: &str, binario: bool| {
            let mut ptr = std::ptr::null_mut();
            let mut largo = 0;
            if VerQueryValueW(base.cast(), ancho(clave).as_ptr(), &mut ptr, &mut largo) == 0 {
                return None;
            }
            let offset = (ptr as usize).checked_sub(base as usize)?;
            if offset % 2 != 0 {
                return None;
            }
            let largo = if binario { largo / 2 } else { largo } as usize;
            bloque.get(offset / 2..offset / 2 + largo)
        };
        let traducciones = consultar(r"\VarFileInfo\Translation", true)?;
        for par in traducciones.as_chunks::<2>().0.iter().take(8) {
            let clave = format!(r"\StringFileInfo\{:04X}{:04X}\CompanyName", par[0], par[1]);
            if let Some(valor) = consultar(&clave, false) {
                let texto = String::from_utf16_lossy(valor)
                    .trim_matches('\0')
                    .trim()
                    .to_owned();
                if !texto.is_empty() && texto.len() <= 240 && !texto.chars().any(char::is_control) {
                    return Some(texto);
                }
            }
        }
    }
    None
}
#[test]
fn solo_exe_local_sin_ambiguedad() {
    for cmd in [
        r"\\red\app.exe",
        r"C:\una carpeta\app.exe",
        r"C:\..\app.exe",
        r"C:\a.cmd",
        "cmd /c prueba",
        r#""C:\a.exe"x"#,
    ] {
        assert!(ruta(cmd).is_none());
    }
    assert_eq!(
        ruta(r#""C:\Mis apps\ejemplo.exe" /s"#),
        Some(r"C:\Mis apps\ejemplo.exe")
    );
}
#[test]
fn metadato_de_windows() {
    let ruta = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("cmd.exe");
    assert!(consultar(&format!("\"{}\"", ruta.display())).is_some());
}
