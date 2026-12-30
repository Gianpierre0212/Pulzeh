//! Inventario de solo lectura. Una ausencia en el registro no acredita una
//! desinstalación. Nunca se eliminan carpetas ni componentes administrados.
use super::super::mantenimiento::{CATEGORIAS, Origen};
use std::os::windows::fs::MetadataExt;
use windows_sys::Win32::System::Registry::*;
const PROGRAMAS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const CATEGORIAS_SISTEMA: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VolumeCaches";

fn ancho(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn registro(raiz: HKEY, ruta: &str, vista: u32, valor: bool, tamano: bool) -> Option<Vec<String>> {
    let mut clave = std::ptr::null_mut();
    let mut nombres = vec![];
    // SAFETY: consulta sin escritura, búferes locales de tamaño declarado. Las
    // claves no se ejecutan y se cierra el único identificador al terminar.
    unsafe {
        if RegOpenKeyExW(raiz, ancho(ruta).as_ptr(), 0, KEY_READ | vista, &mut clave) != 0 {
            return None;
        }
        let mut sub = [0u16; 260];
        let mut buf = [0u16; 1024];
        let campo = ancho("DisplayName");
        let estimado = ancho("EstimatedSize");
        for i in 0..2048 {
            let mut n = sub.len() as u32;
            let codigo = RegEnumKeyExW(
                clave,
                i,
                sub.as_mut_ptr(),
                &mut n,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if codigo == 259 {
                break;
            }
            if codigo != 0 || n as usize >= sub.len() {
                continue;
            }
            let mut texto = if valor {
                let mut bytes = std::mem::size_of_val(&buf) as u32;
                if RegGetValueW(
                    clave,
                    sub.as_ptr(),
                    campo.as_ptr(),
                    RRF_RT_REG_SZ,
                    std::ptr::null_mut(),
                    buf.as_mut_ptr().cast(),
                    &mut bytes,
                ) != 0
                {
                    continue;
                }
                String::from_utf16_lossy(&buf[..(bytes as usize / 2).min(buf.len())])
                    .trim_end_matches('\0')
                    .to_string()
            } else {
                String::from_utf16_lossy(&sub[..n as usize])
            };
            if !texto.is_empty() && !texto.chars().any(char::is_control) {
                if tamano {
                    let mut kib = 0u32;
                    let mut bytes = 4;
                    if RegGetValueW(
                        clave,
                        sub.as_ptr(),
                        estimado.as_ptr(),
                        RRF_RT_REG_DWORD,
                        std::ptr::null_mut(),
                        (&mut kib as *mut u32).cast(),
                        &mut bytes,
                    ) == 0
                        && bytes == 4
                        && kib > 0
                    {
                        texto.push_str(&format!(" · {:.1} MB", f64::from(kib) * 1024. / 1e6));
                    }
                }
                nombres.push(texto);
            }
        }
        RegCloseKey(clave);
    }
    Some(nombres)
}

fn coincide(lista: &[String], nombre: &str) -> bool {
    let clave = nombre.to_lowercase();
    lista.iter().any(|n| {
        let s = n.to_lowercase();
        if s.contains("webview2")
            || clave == "opera" && s.starts_with("opera gx")
            || clave == "visual studio code" && s.contains("insiders")
        {
            return false;
        }
        let s = s
            .strip_prefix("microsoft ")
            .or_else(|| s.strip_prefix("google "))
            .unwrap_or(&s);
        let s = s.strip_prefix("mozilla ").unwrap_or(s);
        s == clave
            || s.strip_prefix(&clave)
                .is_some_and(|final_| final_.starts_with([' ', '-', '(']))
    })
}
pub fn instaladas() -> String {
    let mut lista = std::collections::BTreeSet::new();
    let mut parcial = false;
    for (raiz, vista) in [
        (HKEY_CURRENT_USER, KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
    ] {
        if let Some(nombres) = registro(raiz, PROGRAMAS, vista, true, true) {
            lista.extend(nombres);
        } else {
            parcial = true;
        }
    }
    let mut texto = format!(
        "{} entradas visibles{} · tamaños estimados por el editor. Para desinstalar usa Aplicaciones instaladas.",
        lista.len(),
        if parcial { " · parcial" } else { "" }
    );
    for fila in lista.iter().take(250) {
        texto.push('\n');
        texto.push_str(fila);
    }
    if lista.len() > 250 {
        texto.push_str("\nSe muestran las primeras 250 entradas.");
    }
    texto
}
pub fn aplicaciones() -> String {
    let lista: Vec<_> = [
        (HKEY_CURRENT_USER, KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
    ]
    .into_iter()
    .filter_map(|(raiz, vista)| registro(raiz, PROGRAMAS, vista, true, false))
    .flatten()
    .collect();
    let mut texto = String::from(
        "Carpetas detectadas y registro de aplicaciones · solo lectura. Una carpeta sin coincidencia puede pertenecer a una instalación portátil o de Microsoft Store.",
    );
    let mut vistos = 0;
    for origen in Origen::TODOS {
        let grupo = match origen {
            Origen::Edge | Origen::EdgeOtros => 8,
            Origen::Chrome | Origen::ChromeOtros => 9,
            Origen::Brave | Origen::BraveOtros => 10,
            Origen::Firefox => 13,
            Origen::Discord => 15,
            Origen::Slack => 16,
            Origen::Editor => 17,
            Origen::Aplicacion(n) => 18 + n,
            _ => continue,
        };
        let mascara = 1u32 << grupo;
        if vistos & mascara != 0 || origen.raiz().is_none() {
            continue;
        }
        vistos |= mascara;
        let nombre = CATEGORIAS[grupo - 1].trim_start_matches("Caché de ");
        let estado = if lista.is_empty() {
            "sin datos de instalación"
        } else if coincide(&lista, nombre) {
            "instalación registrada"
        } else {
            "sin coincidencia · revisar origen"
        };
        texto.push_str(&format!("\n{nombre} · {estado}"));
    }
    if vistos == 0 {
        texto.push_str("\nSin carpetas compatibles accesibles en el perfil.");
    }
    texto
}
pub fn componentes() -> String {
    let Some(windows) = std::env::var_os("SystemRoot").map(std::path::PathBuf::from) else {
        return "Windows no localizado".into();
    };
    if !windows.is_absolute()
        || !matches!(windows.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
        || windows.ancestors().any(|p| {
            !p.symlink_metadata()
                .is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x1400 == 0)
        })
    {
        return "Ruta de Windows no verificable".into();
    }
    let Some(raiz) = windows.parent() else {
        return "Sin raíz verificada".into();
    };
    let mut texto="Solo lectura. Tamaños lógicos. Los enlaces físicos pueden contar varias veces. No representan espacio recuperable.".to_string();
    for nombre in ["pagefile.sys", "hiberfil.sys", "swapfile.sys"] {
        let peso = raiz
            .join(nombre)
            .symlink_metadata()
            .ok()
            .filter(|m| m.is_file() && m.file_attributes() & 0x1400 == 0)
            .map_or_else(
                || "sin datos".into(),
                |m| format!("{:.2} GB", m.len() as f64 / 1e9),
            );
        texto.push_str(&format!("\n{nombre} · {peso}"));
    }
    for (ruta, nombre) in [
        (raiz.join("Windows.old"), "Windows.old"),
        (windows.join("WinSxS"), "WinSxS"),
    ] {
        if !ruta
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x1400 == 0)
        {
            texto.push_str(&format!("\n{nombre} · ausente o sin acceso"));
            continue;
        }
        if let Some((n, b, parcial)) = inventario(ruta) {
            texto.push_str(&format!(
                "\n{nombre} · {n} archivos · {:.2} GB{}",
                b as f64 / 1e9,
                if parcial { " · parcial" } else { "" }
            ));
        } else {
            texto.push_str(&format!("\n{nombre} · sin acceso"));
        }
    }
    texto
}

pub fn sistema() -> String {
    let mut texto = String::from(
        "Administrado por Windows · solo lectura. El tamaño observado no equivale al espacio recuperable.",
    );
    if let Some((n, bytes, parcial)) = descargas() {
        texto.push_str(&format!(
            "\nDescargas de Windows Update · {n} archivos · {:.1} MB{}",
            bytes as f64 / 1e6,
            if parcial { " · lectura parcial" } else { "" }
        ));
    } else {
        texto.push_str("\nNo se pudo medir la carpeta de descargas de Windows Update.");
    }
    if let Some(mut lista) = registro(
        HKEY_LOCAL_MACHINE,
        CATEGORIAS_SISTEMA,
        KEY_WOW64_64KEY,
        false,
        false,
    ) {
        lista.sort();
        texto.push_str(&format!("\n{} categorías registradas en el Liberador de espacio · la disponibilidad depende de Windows.\n{}",lista.len(),lista.join(" · ")));
    } else {
        texto.push_str("\nNo se pudo leer el catálogo de categorías de Windows.");
    }
    texto
}
fn descargas() -> Option<(usize, u64, bool)> {
    let mut raiz = std::path::PathBuf::from(std::env::var_os("SystemRoot")?);
    if !raiz.is_absolute()
        || !matches!(raiz.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
    {
        return None;
    }
    for parte in ["SoftwareDistribution", "Download"] {
        raiz.push(parte);
        let m = raiz.symlink_metadata().ok()?;
        if !m.is_dir() || m.file_attributes() & 0x1400 != 0 {
            return None;
        }
    }
    inventario(raiz)
}
fn inventario(raiz: std::path::PathBuf) -> Option<(usize, u64, bool)> {
    let mut cola = vec![raiz.clone()];
    let reloj = std::time::Instant::now();
    let (mut n, mut bytes, mut parcial, mut vistas) = (0, 0u64, false, 0);
    while let Some(dir) = cola.pop() {
        if reloj.elapsed().as_secs() >= 3 {
            return Some((n, bytes, true));
        }
        if !dir
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x1400 == 0)
        {
            parcial = true;
            continue;
        }
        let Ok(lista) = dir.read_dir() else {
            if dir == raiz {
                return None;
            }
            parcial = true;
            continue;
        };
        for item in lista {
            vistas += 1;
            if vistas > 20000 || reloj.elapsed().as_secs() >= 3 {
                return Some((n, bytes, true));
            }
            let Ok(item) = item else {
                parcial = true;
                continue;
            };
            let Ok(m) = item.metadata() else {
                parcial = true;
                continue;
            };
            if m.file_attributes() & 0x1400 != 0 {
                parcial = true;
                continue;
            }
            if m.is_dir() {
                cola.push(item.path());
            } else if m.is_file() {
                n += 1;
                bytes = bytes.saturating_add(m.len());
            }
        }
    }
    Some((n, bytes, parcial))
}

#[test]
fn instalacion_requiere_coincidencia_del_producto() {
    let lista = [
        "Opera GX Stable",
        "Microsoft Edge WebView2 Runtime",
        "Google Chrome",
        "Microsoft Visual Studio Code Insiders",
    ]
    .map(String::from);
    assert!(coincide(&lista, "Chrome"));
    assert!(coincide(&lista, "Opera GX"));
    assert!(!coincide(&lista, "Opera"));
    assert!(!coincide(&lista, "Visual Studio Code"));
    assert!(!coincide(&lista, "Edge"));
}
#[test]
fn inventario_no_altera_archivos() {
    let dir = std::env::temp_dir().join(format!("pulzeh-inventario-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let archivo = dir.join("datos.test");
    std::fs::write(&archivo, b"datos").unwrap();
    assert_eq!(inventario(dir.clone()), Some((1, 5, false)));
    assert_eq!(std::fs::read(&archivo).unwrap(), b"datos");
    std::fs::remove_file(archivo).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
