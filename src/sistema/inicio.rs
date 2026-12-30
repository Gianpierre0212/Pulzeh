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

mod editor;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInicio {
    pub nombre: String,
    pub comando: String,
    pub editor: Option<String>,
    pub observacion: Option<String>,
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

fn valor_binario(raiz: HKEY, ruta: &str, nombre: &str) -> Result<Option<Vec<u8>>, String> {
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
        return if abierta == 2 {
            Ok(None)
        } else {
            Err("No se puede leer la aprobación".into())
        };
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
        if leido == 0 && tipo == REG_BINARY && bytes as usize == datos.len() {
            Ok(Some(datos))
        } else {
            Err("Error al leer aprobación".into())
        }
    } else if consulta == 2 {
        Ok(None)
    } else {
        Err("Aprobación no reconocida".into())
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
    !nombre.is_empty()
        && nombre.len() <= 256
        && !nombre.chars().any(char::is_control)
        && nombre.trim() == nombre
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
                estado: aprobacion
                    .as_ref()
                    .map_or("No disponible", |v| estado_aprobacion(v.as_deref())),
                editable: editable
                    && aprobacion.is_ok()
                    && nombre_valido(&nombre_valor)
                    && permitida(&nombre_valor, &comando),
                valor_registro: Some(nombre_valor.clone()),
                nombre: nombre_valor,
                observacion: None,
                editor: editor::consultar(&comando),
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
            observacion: None,
            editor: None,
            origen: "Carpeta de inicio",
            ambito,
            valor_registro: None,
            editable: false,
            estado: "Solo lectura (carpeta Startup)",
        });
    }
}

// Solo una ruta completa acredita la coincidencia. El momento de creación
// de la instancia viva no equivale a la demora que añadió al arranque.
fn anotar_procesos(entradas: &mut [AppInicio]) {
    if entradas.is_empty() {
        return;
    }
    let mut s = sysinfo::System::new();
    s.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing()
            .with_exe(sysinfo::UpdateKind::Always)
            .with_memory(),
    );
    let arranque = sysinfo::System::boot_time();
    if arranque == 0 {
        return;
    }
    let mut mapa = HashMap::<String, (u64, u64, usize)>::new();
    for p in s.processes().values() {
        let Some(ruta) = p.exe().and_then(|ruta| ruta.to_str()) else {
            continue;
        };
        let Some(t) = p.start_time().checked_sub(arranque) else {
            continue;
        };
        let v = mapa.entry(ruta.to_lowercase()).or_insert((t, 0, 0));
        v.0 = v.0.min(t);
        v.1 = v.1.saturating_add(p.memory());
        v.2 += 1;
    }
    for app in entradas {
        if let Some(ruta) = editor::ruta(&app.comando)
            && let Some(&(t, bytes, n)) = mapa.get(&ruta.to_lowercase())
        {
            app.observacion = Some(format!(
                "{n} instancias activas · primera aún abierta a los {} min {} s del arranque · RAM residente actual {:.1} MB",
                t / 60,
                t % 60,
                bytes as f64 / 1e6
            ));
        }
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
    anotar_procesos(&mut salida);
    salida
}

fn ruta_respaldo() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    base.is_absolute()
        .then(|| base.join("Pulzeh-inicio-respaldo.tsv"))
}

pub(crate) fn permitida(nombre: &str, comando: &str) -> bool {
    let texto = format!("{nombre} {comando}").to_lowercase();
    !comando.trim().is_empty()
        && !comando.chars().any(char::is_control)
        && ![
            "defender",
            "security",
            "antivirus",
            "kaspersky",
            "avast",
            "eset",
            "bitdefender",
            "mcafee",
            "malwarebytes",
            "crowdstrike",
            "sophos",
            "system32",
            "windows\\",
            "sentinel",
            "norton",
        ]
        .iter()
        .any(|s| texto.contains(s))
}
#[derive(Clone)]
struct Copia {
    original: Option<Vec<u8>>,
    comando: String,
    aplicado: Option<Vec<u8>>,
}
type Copias = HashMap<String, Copia>;
fn decodificar(s: &str) -> Result<Option<Vec<u8>>, String> {
    if s == "-" {
        return Ok(None);
    }
    if s.is_empty() || !s.is_ascii() || !s.len().is_multiple_of(2) || s.len() > 256 {
        return Err("Datos de inicio dañados".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}
fn leer_respaldo() -> Result<Copias, String> {
    let ruta = ruta_respaldo().ok_or("Perfil local no disponible")?;
    let mut mapa = Copias::new();
    let texto = match std::fs::read_to_string(ruta) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(mapa),
        Err(e) => return Err(e.to_string()),
    };
    for linea in texto.lines() {
        let campos: Vec<_> = linea.split('\t').collect();
        let [nombre, original, aplicado, comando] = campos[..] else {
            return Err("Respaldo anterior sin identidad verificable. Se conserva intacto. Revisa el inicio en Windows.".into());
        };
        if !nombre_valido(nombre) || !permitida(nombre, comando) || mapa.contains_key(nombre) {
            return Err("Respaldo de inicio no válido".into());
        }
        mapa.insert(
            nombre.to_string(),
            Copia {
                original: decodificar(original)?,
                aplicado: decodificar(aplicado)?,
                comando: comando.to_owned(),
            },
        );
    }
    Ok(mapa)
}
fn guardar_respaldo(mapa: &Copias) -> Result<(), String> {
    use std::io::Write;
    let ruta = ruta_respaldo().ok_or("Perfil no disponible")?;
    let temporal = ruta.with_extension(format!("{}.tmp", std::process::id()));
    let mut archivo = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporal)
        .map_err(|e| e.to_string())?;
    let hex = |v: &Option<Vec<u8>>| {
        v.as_ref().map_or_else(
            || "-".into(),
            |bytes| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>(),
        )
    };
    for (nombre, c) in mapa {
        writeln!(
            archivo,
            "{nombre}\t{}\t{}\t{}",
            hex(&c.original),
            hex(&c.aplicado),
            c.comando
        )
        .map_err(|e| e.to_string())?;
    }
    archivo.sync_all().map_err(|e| e.to_string())?;
    drop(archivo);
    std::fs::rename(temporal, ruta).map_err(|e| e.to_string())
}
pub fn hay_respaldo() -> bool {
    ruta_respaldo().is_some_and(|ruta| ruta.exists())
}
// El identificador exclusivo se libera también si el proceso termina de forma inesperada.
fn reservar_respaldo() -> Result<std::fs::File, String> {
    use std::os::windows::fs::OpenOptionsExt;
    let ruta = ruta_respaldo()
        .ok_or("Perfil no disponible")?
        .with_extension("lock");
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT)
        .open(ruta)
        .map_err(|_| {
            "No se pudo reservar el respaldo. Comprueba permisos y otras instancias de PULZEH."
                .into()
        })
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

fn comando_actual(nombre: &str) -> Option<String> {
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
        return None;
    }
    let existe = cadena_valor(clave, nombre_w.as_ptr());
    // SAFETY: `clave` se abrió correctamente en esta función.
    unsafe { RegCloseKey(clave) };
    existe
}

/// Deshabilita o vuelve a habilitar una entrada propia de `HKCU\...\Run`.
///
/// Antes de escribir comprueba que la entrada siga existiendo, guarda el
/// estado original y nunca toca entradas del equipo ni archivos del menú Inicio.
pub fn alternar_usuario(nombre: &str, habilitar: bool, comando: &str) -> Result<String, String> {
    if !nombre_valido(nombre) {
        return Err("Entrada de inicio no válida.".into());
    }
    if !permitida(nombre, comando) || comando_actual(nombre).as_deref() != Some(comando) {
        return Err("Aplicación protegida o modificada. Actualiza la lista.".into());
    }
    let _reserva = reservar_respaldo()?;
    let mut respaldo = leer_respaldo()?;
    let actual = valor_binario(HKEY_CURRENT_USER, RUTA_APROBADOS, nombre)?;
    if let Some(v) = actual.as_ref()
        && !matches!(v.first(), Some(2 | 3 | 6 | 7))
    {
        return Err("Estado no reconocido".into());
    }
    let copia = respaldo.entry(nombre.into()).or_insert_with(|| Copia {
        original: actual.clone(),
        aplicado: actual.clone(),
        comando: comando.into(),
    });
    if copia.comando != comando || copia.aplicado != actual {
        return Err("El estado cambió fuera de esta aplicación".into());
    }
    copia.aplicado = if habilitar {
        None
    } else {
        let mut b = vec![0; 12];
        b[0] = 3;
        Some(b)
    };
    let esperado = copia.aplicado.clone();
    guardar_respaldo(&respaldo)?;
    if comando_actual(nombre).as_deref() != Some(comando)
        || valor_binario(HKEY_CURRENT_USER, RUTA_APROBADOS, nombre)? != actual
    {
        return Err("La entrada cambió antes de aplicar. Conservamos el respaldo.".into());
    }
    let clave = abrir_aprobados()?;
    let resultado = escribir_valor(clave, nombre, esperado.as_deref());
    unsafe { RegCloseKey(clave) };
    resultado?;
    if valor_binario(HKEY_CURRENT_USER, RUTA_APROBADOS, nombre)? != esperado {
        return Err(
            "No se pudo confirmar el nuevo estado de inicio. Se conserva el respaldo.".into(),
        );
    }
    Ok(if habilitar {
        format!("Entrada habilitada: {nombre}. El cambio se aplica al iniciar sesión de nuevo.")
    } else {
        format!("Entrada deshabilitada: {nombre}. El cambio se aplica al iniciar sesión de nuevo.")
    })
}

/// Restaura todos los estados originales guardados en el respaldo.
pub fn restaurar_respaldo() -> Result<String, String> {
    let _reserva = reservar_respaldo()?;
    let respaldo = leer_respaldo()?;
    if respaldo.is_empty() {
        return Err("No hay cambios de inicio que restaurar.".into());
    }
    let clave = abrir_aprobados()?;
    let mut restauradas = 0usize;
    let mut errores = Vec::new();
    for (nombre, valor) in &respaldo {
        let actual = valor_binario(HKEY_CURRENT_USER, RUTA_APROBADOS, nombre);
        if comando_actual(nombre).as_ref() != Some(&valor.comando) || actual.is_err() {
            errores.push(format!("{nombre} cambió o no está disponible"));
            continue;
        }
        if actual.as_ref().ok() == Some(&valor.original) {
            restauradas += 1;
            continue;
        }
        if actual.as_ref().ok() != Some(&valor.aplicado) {
            errores.push(format!("{nombre} fue modificado externamente"));
            continue;
        }
        match escribir_valor(clave, nombre, valor.original.as_deref()) {
            Ok(())
                if valor_binario(HKEY_CURRENT_USER, RUTA_APROBADOS, nombre)
                    .as_ref()
                    .ok()
                    == Some(&valor.original) =>
            {
                restauradas += 1
            }
            Ok(()) => errores.push(format!("{nombre} sin restauración confirmada")),
            Err(e) => errores.push(format!("{nombre}: {e}")),
        }
    }
    unsafe { RegCloseKey(clave) };
    if errores.is_empty() {
        let ruta = ruta_respaldo().ok_or("No se encontró LOCALAPPDATA.")?;
        std::fs::remove_file(ruta).map_err(|e| e.to_string())?;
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
    fn respaldo_estricto() {
        assert_eq!(decodificar("0300").unwrap(), Some(vec![3, 0]));
        assert!(decodificar("aéz").is_err());
        assert!(!permitida("Windows Security", "x.exe"));
        assert!(!nombre_valido("a\tb"));
    }
    #[test]
    fn rechaza_nombres_invalidos_sin_tocar_registro() {
        assert!(!nombre_valido(""));
        assert!(!nombre_valido(" con espacio"));
        assert!(!nombre_valido("a\0b"));
        assert!(!nombre_valido(&"x".repeat(300)));
        assert!(nombre_valido("AppUsuario"));
        assert!(alternar_usuario("", true, "").is_err());
        assert!(alternar_usuario("Pulzeh-entrada-inexistente-xyz", false, "").is_err());
    }
}

#[test]
fn identifica_inicio_por_ruta_sin_atribuir_demora() {
    let mut apps = vec![AppInicio {
        nombre: "Ensayo".into(),
        comando: format!("\"{}\"", std::env::current_exe().unwrap().display()),
        editor: None,
        observacion: None,
        origen: "Ensayo",
        ambito: "Usuario",
        valor_registro: None,
        editable: false,
        estado: "Lectura",
    }];
    let mut otra = apps[0].clone();
    otra.comando = format!(
        r"C:\RutaInexistente\{}",
        std::env::current_exe()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
    );
    apps.push(otra);
    anotar_procesos(&mut apps);
    assert!(apps[0].observacion.is_some());
    assert!(apps[1].observacion.is_none());
}
