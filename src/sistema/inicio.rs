//! Inventario y gestión reversible de aplicaciones que Windows inicia con la sesión.
//!
//! Se consultan las claves `Run` del registro, las carpetas Startup del menú
//! Inicio y el estado de aprobación (`StartupApproved`). Solo se permite
//! deshabilitar o rehabilitar entradas del usuario en `HKCU\...\Run`, siempre
//! con confirmación explícita en la interfaz y guardando antes el estado
//! original en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv` para poder restaurarlo.
//! Las entradas del equipo y las carpetas del menú Inicio son de solo lectura.
use std::collections::HashMap;
use std::path::PathBuf;

use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_READ, KEY_SET_VALUE,
    KEY_WOW64_64KEY, REG_BINARY, RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegEnumValueW,
    RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInicio {
    pub nombre: String,
    pub comando: String,
    pub origen: &'static str,
    pub ambito: &'static str,
    /// Nombre del valor en `Run`; solo está presente en entradas de registro.
    pub valor_registro: Option<String>,
    /// Indica si la entrada puede activarse o desactivarse desde PULZEH.
    pub editable: bool,
    pub estado: &'static str,
}

const MAX_ENTRADAS: usize = 256;
const RUTA_APROBADOS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const RUTA_APROBADOS_RUN32: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32";
const RUTA_RUN_USUARIO: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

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

fn valor_binario(raiz: HKEY, ruta: &str, nombre: &str) -> Option<Vec<u8>> {
    let ruta_w = ancho(ruta);
    let nombre_w = ancho(nombre);
    let mut clave: HKEY = std::ptr::null_mut();
    // SAFETY: las cadenas están terminadas en cero; la clave se cierra al final.
    let abierta = unsafe {
        RegOpenKeyExW(
            raiz,
            ruta_w.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut clave,
        )
    };
    if abierta != 0 || clave.is_null() {
        return None;
    }
    let mut tipo = 0u32;
    let mut bytes = 0u32;
    let consulta = unsafe {
        RegQueryValueExW(
            clave,
            nombre_w.as_ptr(),
            std::ptr::null(),
            &mut tipo,
            std::ptr::null_mut(),
            &mut bytes,
        )
    };
    let resultado = if consulta == 0 && bytes > 0 && bytes <= 128 && tipo == REG_BINARY {
        let mut datos = vec![0u8; bytes as usize];
        let leido = unsafe {
            RegQueryValueExW(
                clave,
                nombre_w.as_ptr(),
                std::ptr::null(),
                &mut tipo,
                datos.as_mut_ptr(),
                &mut bytes,
            )
        };
        (leido == 0 && tipo == REG_BINARY).then_some(datos)
    } else {
        None
    };
    unsafe { RegCloseKey(clave) };
    resultado
}

/// Interpreta el primer byte del valor `StartupApproved`.
pub fn estado_aprobacion(datos: Option<&[u8]>) -> &'static str {
    match datos.and_then(|d| d.first()) {
        None => "Habilitada (sin aprobación explícita)",
        Some(2 | 6) => "Habilitada",
        Some(3 | 7) => "Deshabilitada",
        Some(_) => "Estado de aprobación desconocido",
    }
}

/// Comprueba que un nombre de valor sea razonable antes de escribir el registro.
pub fn nombre_valido(nombre: &str) -> bool {
    !nombre.is_empty() && nombre.len() <= 256 && !nombre.contains('\0') && nombre.trim() == nombre
}

fn leer_run(
    salida: &mut Vec<AppInicio>,
    ruta: &str,
    ambito: &'static str,
    vista: u32,
    raiz: HKEY,
    editable: bool,
    ruta_aprobados: &str,
) {
    let ruta_w = ancho(ruta);
    let mut clave: HKEY = std::ptr::null_mut();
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
            let aprobacion = valor_binario(raiz, ruta_aprobados, &nombre_valor);
            salida.push(AppInicio {
                estado: estado_aprobacion(aprobacion.as_deref()),
                editable: editable && nombre_valido(&nombre_valor),
                valor_registro: Some(nombre_valor.clone()),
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
            valor_registro: None,
            editable: false,
            estado: "Solo lectura (carpeta Startup)",
        });
    }
}

/// Lista las aplicaciones de inicio detectadas y su estado de aprobación.
pub fn leer() -> Vec<AppInicio> {
    let mut salida = Vec::new();
    leer_run(
        &mut salida,
        RUTA_RUN_USUARIO,
        "Usuario",
        KEY_WOW64_64KEY,
        HKEY_CURRENT_USER,
        true,
        RUTA_APROBADOS,
    );
    leer_run(
        &mut salida,
        RUTA_RUN_USUARIO,
        "Equipo",
        KEY_WOW64_64KEY,
        HKEY_LOCAL_MACHINE,
        false,
        RUTA_APROBADOS,
    );
    leer_run(
        &mut salida,
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
        "Equipo (32 bits)",
        KEY_WOW64_64KEY,
        HKEY_LOCAL_MACHINE,
        false,
        RUTA_APROBADOS_RUN32,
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

fn ruta_respaldo() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    base.is_absolute()
        .then(|| base.join("Pulzeh-inicio-respaldo.tsv"))
}

fn leer_respaldo() -> HashMap<String, Option<Vec<u8>>> {
    let mut mapa = HashMap::new();
    let Some(ruta) = ruta_respaldo() else {
        return mapa;
    };
    let Ok(texto) = std::fs::read_to_string(ruta) else {
        return mapa;
    };
    for linea in texto.lines().take(MAX_ENTRADAS) {
        let Some((nombre, hex)) = linea.split_once('\t') else {
            continue;
        };
        if !nombre_valido(nombre) {
            continue;
        }
        let valor = if hex == "-" {
            None
        } else if hex.len() % 2 == 0 && hex.len() <= 256 {
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
                .collect::<Option<Vec<u8>>>();
            match bytes {
                Some(v) => Some(v),
                None => continue,
            }
        } else {
            continue;
        };
        mapa.insert(nombre.to_owned(), valor);
    }
    mapa
}

fn guardar_respaldo(mapa: &HashMap<String, Option<Vec<u8>>>) -> Result<(), String> {
    let ruta = ruta_respaldo().ok_or("No se encontró LOCALAPPDATA para el respaldo.")?;
    let mut texto = String::new();
    for (nombre, valor) in mapa {
        let hex = valor.as_ref().map_or_else(
            || "-".to_owned(),
            |bytes| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>(),
        );
        use std::fmt::Write as _;
        let _ = writeln!(texto, "{nombre}\t{hex}");
    }
    std::fs::write(ruta, texto).map_err(|e| format!("No se pudo guardar el respaldo: {e}"))
}

/// Indica si hay cambios de inicio pendientes de restaurar.
pub fn hay_respaldo() -> bool {
    !leer_respaldo().is_empty()
}

fn abrir_aprobados() -> Result<HKEY, String> {
    let ruta_w = ancho(RUTA_APROBADOS);
    let mut clave: HKEY = std::ptr::null_mut();
    // SAFETY: la ruta es UTF-16 terminada en cero y la clave de salida es local.
    let estado = unsafe {
        let mut disposicion = 0u32;
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            ruta_w.as_ptr(),
            0,
            std::ptr::null_mut(),
            0,
            KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_64KEY,
            std::ptr::null(),
            &mut clave,
            &mut disposicion,
        )
    };
    if estado != 0 || clave.is_null() {
        return Err("Windows no permitió abrir StartupApproved del usuario.".into());
    }
    Ok(clave)
}

fn escribir_valor(clave: HKEY, nombre: &str, valor: Option<&[u8]>) -> Result<(), String> {
    let nombre_w = ancho(nombre);
    // SAFETY: la clave está abierta y los punteros son válidos durante la llamada.
    let estado = unsafe {
        match valor {
            Some(bytes) => RegSetValueExW(
                clave,
                nombre_w.as_ptr(),
                0,
                REG_BINARY,
                bytes.as_ptr(),
                bytes.len() as u32,
            ),
            None => RegDeleteValueW(clave, nombre_w.as_ptr()),
        }
    };
    if estado != 0 && !(valor.is_none() && estado == 2) {
        // ERROR_FILE_NOT_FOUND al borrar un valor inexistente es aceptable.
        return Err("Windows no permitió actualizar el estado de inicio.".into());
    }
    Ok(())
}

fn existe_en_run_usuario(nombre: &str) -> bool {
    let ruta_w = ancho(RUTA_RUN_USUARIO);
    let nombre_w = ancho(nombre);
    let mut clave: HKEY = std::ptr::null_mut();
    // SAFETY: las cadenas están terminadas en cero; la clave se cierra al final.
    let abierta = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            ruta_w.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut clave,
        )
    };
    if abierta != 0 || clave.is_null() {
        return false;
    }
    let existe = cadena_valor(clave, nombre_w.as_ptr()).is_some();
    // SAFETY: `clave` se abrió correctamente en esta función.
    unsafe { RegCloseKey(clave) };
    existe
}

/// Deshabilita o vuelve a habilitar una entrada propia de `HKCU\...\Run`.
///
/// Antes de escribir comprueba que la entrada siga existiendo, guarda el
/// estado original y nunca toca entradas del equipo ni archivos del menú Inicio.
pub fn alternar_usuario(nombre: &str, habilitar: bool) -> Result<String, String> {
    if !nombre_valido(nombre) {
        return Err("Entrada de inicio no válida.".into());
    }
    if !existe_en_run_usuario(nombre) {
        return Err("La entrada ya no existe en HKCU\\Run.".into());
    }
    let mut respaldo = leer_respaldo();
    let original = valor_binario(HKEY_CURRENT_USER, RUTA_APROBADOS, nombre);
    respaldo
        .entry(nombre.to_owned())
        .or_insert_with(|| original.clone());
    guardar_respaldo(&respaldo)?;
    let clave = abrir_aprobados()?;
    let resultado = if habilitar {
        escribir_valor(clave, nombre, None)
    } else {
        let bytes = [3u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        escribir_valor(clave, nombre, Some(&bytes))
    };
    unsafe { RegCloseKey(clave) };
    resultado?;
    Ok(if habilitar {
        format!("Entrada habilitada: {nombre}. El cambio se aplica al iniciar sesión de nuevo.")
    } else {
        format!("Entrada deshabilitada: {nombre}. El cambio se aplica al iniciar sesión de nuevo.")
    })
}

/// Restaura todos los estados originales guardados en el respaldo.
pub fn restaurar_respaldo() -> Result<String, String> {
    let respaldo = leer_respaldo();
    if respaldo.is_empty() {
        return Err("No hay cambios de inicio que restaurar.".into());
    }
    let clave = abrir_aprobados()?;
    let mut restauradas = 0usize;
    let mut errores = Vec::new();
    for (nombre, valor) in &respaldo {
        match escribir_valor(clave, nombre, valor.as_deref()) {
            Ok(()) => restauradas += 1,
            Err(e) => errores.push(format!("{nombre}: {e}")),
        }
    }
    unsafe { RegCloseKey(clave) };
    if errores.is_empty() {
        let ruta = ruta_respaldo().ok_or("No se encontró LOCALAPPDATA.")?;
        let _ = std::fs::remove_file(ruta);
        Ok(format!(
            "{restauradas} entrada(s) de inicio restauradas al estado original."
        ))
    } else {
        Err(errores.join(" · "))
    }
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
            if app.editable {
                assert!(app.valor_registro.is_some());
            } else {
                assert!(app.valor_registro.is_none() || !app.editable);
            }
        }
    }

    #[test]
    fn aprobacion_interpreta_bytes_conocidos() {
        assert_eq!(
            estado_aprobacion(None),
            "Habilitada (sin aprobación explícita)"
        );
        assert_eq!(estado_aprobacion(Some(&[2, 0])), "Habilitada");
        assert_eq!(estado_aprobacion(Some(&[6, 0])), "Habilitada");
        assert_eq!(estado_aprobacion(Some(&[3, 0])), "Deshabilitada");
        assert_eq!(estado_aprobacion(Some(&[7, 0])), "Deshabilitada");
        assert_eq!(
            estado_aprobacion(Some(&[9, 0])),
            "Estado de aprobación desconocido"
        );
    }

    #[test]
    fn rechaza_nombres_invalidos_sin_tocar_registro() {
        assert!(!nombre_valido(""));
        assert!(!nombre_valido(" con espacio"));
        assert!(!nombre_valido("a\0b"));
        assert!(!nombre_valido(&"x".repeat(300)));
        assert!(nombre_valido("AppUsuario"));
        assert!(alternar_usuario("", true).is_err());
        assert!(alternar_usuario("Pulzeh-entrada-inexistente-xyz", false).is_err());
    }
}
