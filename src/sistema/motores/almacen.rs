//! Inventario de solo lectura. La antigüedad nunca autoriza el borrado.
use std::os::windows::fs::MetadataExt;
use std::path::Path;
use windows_sys::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};

fn consultar_papelera() -> Option<(i64, i64)> {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: la raíz nula solicita un total de las unidades accesibles.
    // El búfer de salida es válido durante toda la llamada síncrona.
    let estado = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
    let (n, bytes) = (info.i64NumItems, info.i64Size);
    (estado == 0 && n >= 0 && bytes >= 0).then_some((n, bytes))
}

fn instalador(ruta: &Path) -> bool {
    ruta.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            ["msi", "msix", "msixbundle", "appx", "appxbundle", "msp"]
                .iter()
                .any(|e| ext.eq_ignore_ascii_case(e))
        })
}

pub fn revisar() -> String {
    let mut texto = match consultar_papelera() {
        Some((n, bytes)) => format!("Papelera · {n} elementos · {:.1} MB", bytes as f64 / 1e6),
        None => "Papelera · Windows no facilitó el tamaño".into(),
    };
    texto.push_str("\nSolo inventario. No se borrará ni se seleccionará ningún archivo.");
    let resultado = super::super::mantenimiento::Origen::Temporal
        .raiz()
        .and_then(|base| paquetes(&base));
    let Some((n, bytes, parcial)) = resultado else {
        texto.push_str("\nNo se pudo consultar la carpeta temporal del usuario.");
        return texto;
    };
    texto.push_str(&format!(
        "\nPaquetes de instalación de 30 días o más en Temp · {n} archivos · {:.1} MB{}.",
        bytes as f64 / 1e6,
        if parcial { " · parcial" } else { "" }
    ));
    if n > 0 {
        texto.push_str(
            "\nPueden seguir siendo necesarios para reparar programas. Comprueba su origen.",
        );
    }
    texto
}

fn paquetes(base: &Path) -> Option<(u64, u64, bool)> {
    let inicio = std::time::Instant::now();
    let mut cola = vec![base.to_owned()];
    let mut n = 0;
    let mut bytes = 0u64;
    let mut vistos = 0;
    let mut parcial = false;
    while let Some(dir) = cola.pop() {
        let Ok(m) = std::fs::symlink_metadata(&dir) else {
            parcial = true;
            continue;
        };
        if !m.is_dir() || m.file_attributes() & 0x1400 != 0 {
            parcial = true;
            continue;
        }
        let Ok(lista) = std::fs::read_dir(&dir) else {
            if dir == base {
                return None;
            }
            parcial = true;
            continue;
        };
        for e in lista {
            vistos += 1;
            if vistos > 15_000 || inicio.elapsed().as_secs() >= 3 {
                return Some((n, bytes, true));
            }
            let Ok(e) = e else {
                parcial = true;
                continue;
            };
            let Ok(m) = e.metadata() else {
                parcial = true;
                continue;
            };
            if m.file_attributes() & 0x1404 != 0 {
                parcial = true;
                continue;
            }
            if m.is_dir() {
                cola.push(e.path());
                continue;
            }
            if !m.is_file() || !instalador(&e.path()) {
                continue;
            }
            if m.modified()
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|t| t.as_secs() >= 30 * 86400)
                && super::super::mantenimiento::identidad_unica(&e.path()).is_some()
            {
                n += 1;
                bytes = bytes.saturating_add(m.len());
            }
        }
    }
    Some((n, bytes, parcial))
}

pub fn perfil_chromium(nombre: &str) -> bool {
    nombre
        .strip_prefix("Profile ")
        .is_some_and(|n| !n.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit()))
}

pub fn perfil_firefox(nombre: &str) -> bool {
    nombre.split_once('.').is_some_and(|(sal, nombre)| {
        sal.len() == 8
            && sal.bytes().all(|b| b.is_ascii_alphanumeric())
            && !nombre.is_empty()
            && nombre
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
    })
}

pub fn archivo_chromium(nombre: &str) -> bool {
    nombre.rsplit_once('_').is_some_and(|(h, p)| {
        h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()) && matches!(p, "0" | "1" | "s")
    })
}

pub fn archivo_firefox(nombre: &str) -> bool {
    nombre.len() == 40 && nombre.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn clasifica_solo_la_carpeta_de_cache_del_perfil() {
        use crate::sistema::mantenimiento::Origen;
        for (origen, grupo) in [
            (Origen::EdgeOtros, 8),
            (Origen::ChromeOtros, 9),
            (Origen::BraveOtros, 10),
        ] {
            let perfil = Path::new(r"C:\Ensayo\User Data\Profile 2");
            let nombre = "1234567890abcdef_0";
            let cache = perfil.join(r"Cache\Cache_Data");
            assert_eq!(origen.clasificar(&cache.join(nombre)), Some(grupo));
            assert_eq!(origen.clasificar(&perfil.join(nombre)), None);
            assert_eq!(
                origen.clasificar(&perfil.join("Network").join(nombre)),
                None
            );
            let raiz = Path::new(r"C:\Ensayo\User Data");
            assert_eq!(
                origen.verificar(raiz, &raiz.join(r"Default\Code Cache\js").join(nombre)),
                Some(grupo)
            );
            assert_eq!(
                origen.verificar(raiz, &raiz.join(r"Default\Cache\Cache_Data").join(nombre)),
                None
            );
            assert_eq!(
                origen.verificar(
                    raiz,
                    &raiz
                        .join(r"Default\Code Cache\Session Storage")
                        .join(nombre)
                ),
                None
            );
            assert_eq!(origen.clasificar(&cache.join("Cookies")), None);
            assert_eq!(origen.clasificar(&cache.join("Login Data")), None);
        }
        let firefox = Path::new(r"C:\Ensayo\Profiles\abcd0123.default-release");
        let nombre = "a".repeat(40);
        assert_eq!(
            Origen::Firefox.clasificar(&firefox.join(r"cache2\entries").join(&nombre)),
            Some(13)
        );
        assert_eq!(
            Origen::Firefox.clasificar(&firefox.join("storage").join(&nombre)),
            None
        );
        assert_eq!(
            Origen::Firefox.clasificar(&firefox.join("logins.json")),
            None
        );
        for origen in [Origen::Slack, Origen::Discord, Origen::Editor] {
            assert!(origen.clasificar(Path::new("1234567890abcdef_0")).is_some());
            assert!(origen.clasificar(Path::new("Local Storage")).is_none());
        }
        assert_eq!(
            Origen::Amd.clasificar(Path::new("archivo.dxcache")),
            Some(14)
        );
        assert_eq!(Origen::Amd.clasificar(Path::new("archivo.txt")), None);
    }

    #[test]
    fn exige_ruta_exacta_desde_la_raiz_y_protege_archivos_desconocidos() {
        use crate::sistema::mantenimiento::Origen;
        let base = Path::new(r"C:\Ensayo");
        let archivo = r"Profile 3\Cache\Cache_Data\0123456789abcdef_0";
        assert_eq!(
            Origen::ChromeOtros.verificar(base, &base.join(archivo)),
            Some(9)
        );
        assert_eq!(
            Origen::ChromeOtros.verificar(base, &base.join("extra").join(archivo)),
            None
        );
        assert_eq!(
            Origen::Discord.verificar(base, &base.join("sub/0123456789abcdef_0")),
            None
        );
        for nombre in [
            "cookies.sqlite",
            "instalador.msi",
            "datos.txt",
            "sesion.json",
            "paquete.exe",
            "../salir.tmp",
        ] {
            assert_eq!(Origen::Temporal.verificar(base, &base.join(nombre)), None);
        }
    }

    #[test]
    fn revisa_paquetes_sin_incluir_programas_ni_documentos() {
        assert!(instalador(Path::new("demo.MSI")));
        assert!(!instalador(Path::new("demo.exe")));
        assert!(!instalador(Path::new("guia.msi.pdf")));
    }

    #[test]
    fn solo_perfiles_y_entradas_de_cache_compatibles() {
        assert!(perfil_firefox("abc1234t.default-release"));
        assert!(!perfil_firefox("abc1234t../otra"));
        assert!(perfil_chromium("Profile 12"));
        assert!(!perfil_chromium("Profile 1/Cookies"));
        assert!(archivo_firefox(&"A".repeat(40)));
        assert!(!archivo_firefox("cookies.sqlite"));
        assert!(archivo_chromium("1234567890abcdef_1"));
        for n in [
            "History",
            "Login Data",
            "Bookmarks",
            "Cookies",
            "Local State",
            "index",
            "data_0",
        ] {
            assert!(!archivo_chromium(n));
            assert!(!archivo_firefox(n));
        }
    }
}
