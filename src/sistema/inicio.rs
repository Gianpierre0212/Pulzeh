//! Inventario de solo lectura de aplicaciones que Windows inicia con la sesión.
//!
//! Se consultan las claves `Run` del registro y las carpetas Startup del menú
//! Inicio. PULZEH no modifica estas entradas: para activar o desactivar una
//! aplicación se abre la pantalla correspondiente de Configuración de Windows.
use std::path::PathBuf;

use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, RegCloseKey,
    RegEnumValueW, RegOpenKeyExW, RegQueryValueExW,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInicio {
    pub nombre: String,
    pub comando: String,
    pub origen: &'static str,
    pub ambito: &'static str,
}

const MAX_ENTRADAS: usize = 256;

fn ancho(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(Some(0)).collect()
}

fn cadena_valor(clave: HKEY, nombre: *const u16) -> Option<String> {
    let mut tipo = 0u32;
    let mut bytes = 0u32;
    // SAFETY: la clave está abierta y el nombre proviene de RegEnumValueW o es
    // nulo; la primera llamada solo consulta el tamaño del valor.
    let estado = unsafe {
        RegQueryValueExW(
            clave,
            nombre,
            std::ptr::null(),
            &mut tipo,
            std::ptr::null_mut(),
            &mut bytes,
        )
    };
    if estado != 0 || bytes == 0 || bytes > 65_536 {
        return None;
    }
    let mut datos = vec![0u8; bytes as usize];
    // SAFETY: `datos` tiene exactamente `bytes` bytes y permanece vivo durante la llamada.
    let estado = unsafe {
        RegQueryValueExW(
            clave,
            nombre,
            std::ptr::null(),
            &mut tipo,
            datos.as_mut_ptr(),
            &mut bytes,
        )
    };
    if estado != 0 || !matches!(tipo, 1 | 2) {
        return None;
    }
    let unidades: Vec<u16> = datos
        .as_chunks::<2>()
        .0
        .iter()
        .map(|par| u16::from_le_bytes(*par))
        .take_while(|&u| u != 0)
        .collect();
    let texto = String::from_utf16_lossy(&unidades).trim().to_owned();
    (!texto.is_empty()).then_some(texto)
}

fn leer_run(salida: &mut Vec<AppInicio>, ruta: &str, ambito: &'static str, vista: u32) {
    let ruta_w = ancho(ruta);
    let mut clave: HKEY = std::ptr::null_mut();
    let raiz = if ambito == "Usuario" {
        HKEY_CURRENT_USER
    } else {
        HKEY_LOCAL_MACHINE
    };
    // SAFETY: la ruta es UTF-16 terminada en cero y `clave` es local; se cierra al final.
    let estado = unsafe { RegOpenKeyExW(raiz, ruta_w.as_ptr(), 0, KEY_READ | vista, &mut clave) };
    if estado != 0 || clave.is_null() {
        return;
    }
    let mut indice = 0u32;
    while salida.len() < MAX_ENTRADAS {
        let mut nombre = [0u16; 512];
        let mut largo = nombre.len() as u32;
        let mut tipo = 0u32;
        // SAFETY: `clave` está abierta y `nombre` es un búfer local con su longitud.
        let estado = unsafe {
            RegEnumValueW(
                clave,
                indice,
                nombre.as_mut_ptr(),
                &mut largo,
                std::ptr::null_mut(),
                &mut tipo,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        indice += 1;
        if estado == 259 {
            // ERROR_NO_MORE_ITEMS
            break;
        }
        if estado != 0 {
            continue;
        }
        let nombre_valor = String::from_utf16_lossy(&nombre[..largo as usize]);
        if let Some(comando) = cadena_valor(clave, nombre.as_ptr()) {
            salida.push(AppInicio {
                nombre: nombre_valor,
                comando,
                origen: "Registro (Run)",
                ambito,
            });
        }
    }
    // SAFETY: `clave` se abrió correctamente al comienzo de la función.
    unsafe { RegCloseKey(clave) };
}

fn leer_carpeta(
    salida: &mut Vec<AppInicio>,
    base: Option<std::ffi::OsString>,
    ambito: &'static str,
) {
    let Some(base) = base else { return };
    let carpeta = PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
    let Ok(entradas) = std::fs::read_dir(&carpeta) else {
        return;
    };
    for entrada in entradas.flatten().take(MAX_ENTRADAS) {
        if salida.len() >= MAX_ENTRADAS {
            break;
        }
        let ruta = entrada.path();
        let nombre = entrada.file_name().to_string_lossy().into_owned();
        if nombre.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        salida.push(AppInicio {
            nombre,
            comando: ruta.display().to_string(),
            origen: "Carpeta de inicio",
            ambito,
        });
    }
}

/// Lista las aplicaciones de inicio detectadas. Solo lee el sistema.
pub fn leer() -> Vec<AppInicio> {
    let mut salida = Vec::new();
    leer_run(
        &mut salida,
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        "Usuario",
        KEY_WOW64_64KEY,
    );
    leer_run(
        &mut salida,
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        "Equipo",
        KEY_WOW64_64KEY,
    );
    leer_run(
        &mut salida,
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
        "Equipo (32 bits)",
        KEY_WOW64_64KEY,
    );
    leer_carpeta(&mut salida, std::env::var_os("APPDATA"), "Usuario");
    leer_carpeta(&mut salida, std::env::var_os("PROGRAMDATA"), "Equipo");
    salida.sort_by(|a, b| {
        a.nombre
            .to_lowercase()
            .cmp(&b.nombre.to_lowercase())
            .then_with(|| a.ambito.cmp(b.ambito))
    });
    salida.dedup();
    salida.truncate(MAX_ENTRADAS);
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lectura_no_falla_y_es_acotada() {
        let lista = leer();
        assert!(lista.len() <= MAX_ENTRADAS);
        for app in &lista {
            assert!(!app.nombre.trim().is_empty());
            assert!(!app.comando.trim().is_empty());
            assert!(matches!(app.origen, "Registro (Run)" | "Carpeta de inicio"));
        }
    }
}
