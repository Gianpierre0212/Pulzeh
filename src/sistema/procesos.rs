//! Detalles puntuales de procesos que no se consultan en cada muestra.
//!
//! La ruta del ejecutable y el resto del detalle se obtienen solo cuando el
//! usuario abre la ficha de una aplicación concreta, con el PID y el instante de
//! creación ya validados.
use windows_sys::Win32::{
    Foundation::{CloseHandle, FILETIME},
    System::{
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX},
        Threading::{
            GetCurrentProcess, GetPriorityClass, GetProcessHandleCount, GetProcessTimes,
            OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_INFORMATION,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ, QueryFullProcessImageNameW,
        },
    },
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetalleProceso {
    pub ruta: Option<String>,
    pub firma: String,
    pub hilos: Option<u32>,
    pub handles: Option<u32>,
    pub prioridad: String,
    pub memoria_privada_bytes: Option<u64>,
    pub memoria_trabajo_bytes: Option<u64>,
    pub tiempo_cpu_ms: Option<u64>,
    pub fallos_pagina: Option<u32>,
}

/// Tiempo transcurrido en milisegundos desde que se creó este proceso.
///
/// Se calcula con la hora de creación que expone Windows y el reloj del
/// sistema; sirve para medir el arranque real hasta el primer fotograma.
pub fn tiempo_desde_arranque_ms() -> Option<u64> {
    const EPOCH_FILETIME_100NS: u64 = 116_444_736_000_000_000;
    let mut creacion = FILETIME::default();
    let mut salida = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut usuario = FILETIME::default();
    // SAFETY: el pseudo-handle del proceso actual siempre es válido para
    // consulta y las cuatro estructuras de salida son locales.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut creacion,
            &mut salida,
            &mut kernel,
            &mut usuario,
        )
    };
    if ok == 0 {
        return None;
    }
    let creacion_100ns = ((creacion.dwHighDateTime as u64) << 32) | creacion.dwLowDateTime as u64;
    let creacion_unix = creacion_100ns.checked_sub(EPOCH_FILETIME_100NS)?;
    let ahora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos() as u64
        / 100;
    Some(ahora.saturating_sub(creacion_unix) / 10_000)
}

/// Ruta completa del ejecutable de un proceso vivo.
///
/// Devuelve `None` si Windows deniega el acceso (por ejemplo, procesos de otro
/// usuario o protegidos por el sistema) o si el PID ya no existe.
#[cfg(test)]
pub fn ruta_ejecutable(pid: u32) -> Option<String> {
    detalle(pid).ruta
}

fn nombre_prioridad(clase: u32) -> String {
    let nombre = match clase {
        0x0000_0040 => "Inactiva",
        0x0000_4000 => "Por debajo de lo normal",
        0x0000_0020 => "Normal",
        0x0000_8000 => "Por encima de lo normal",
        0x0000_0080 => "Alta",
        0x0000_0100 => "Tiempo real",
        _ => "Desconocida",
    };
    nombre.to_owned()
}

/// Consulta bajo demanda ruta, firma, hilos, handles, prioridad, memoria y CPU.
pub fn detalle(pid: u32) -> DetalleProceso {
    let mut salida = DetalleProceso {
        firma: "No disponible".into(),
        prioridad: "No disponible".into(),
        ..Default::default()
    };
    if pid <= 4 {
        return salida;
    }
    // SAFETY: se solicita únicamente consulta y el handle se cierra en todas
    // las salidas; los búferes y estructuras son locales y del tamaño correcto.
    unsafe {
        let proceso = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proceso.is_null() {
            return salida;
        }
        let mut bufer = [0u16; 1024];
        let mut largo = bufer.len() as u32;
        let ruta_ok =
            QueryFullProcessImageNameW(proceso, PROCESS_NAME_WIN32, bufer.as_mut_ptr(), &mut largo);
        if ruta_ok != 0 && largo > 0 && largo as usize <= bufer.len() {
            let ruta = String::from_utf16_lossy(&bufer[..largo as usize]);
            if !ruta.trim().is_empty() {
                salida.firma = verificar_firma(&ruta);
                salida.ruta = Some(ruta);
            }
        }
        salida.prioridad = nombre_prioridad(GetPriorityClass(proceso));
        salida.hilos = contar_hilos(pid);
        let mut creacion = FILETIME::default();
        let mut salida_t = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut usuario = FILETIME::default();
        if GetProcessTimes(
            proceso,
            &mut creacion,
            &mut salida_t,
            &mut kernel,
            &mut usuario,
        ) != 0
        {
            let a_u64 = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64;
            let cpu_100ns = a_u64(kernel).saturating_add(a_u64(usuario));
            salida.tiempo_cpu_ms = Some(cpu_100ns / 10_000);
        }
        CloseHandle(proceso);

        let amplio = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid);
        if !amplio.is_null() {
            let mut handles = 0u32;
            if GetProcessHandleCount(amplio, &mut handles) != 0 {
                salida.handles = Some(handles);
            }
            let mut memoria = PROCESS_MEMORY_COUNTERS_EX::default();
            let tam = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            memoria.cb = tam;
            if K32GetProcessMemoryInfo(
                amplio,
                (&mut memoria as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
                tam,
            ) != 0
            {
                salida.fallos_pagina = Some(memoria.PageFaultCount);
                salida.memoria_privada_bytes = Some(memoria.PrivateUsage as u64);
                salida.memoria_trabajo_bytes = Some(memoria.WorkingSetSize as u64);
            }
            CloseHandle(amplio);
        }
    }
    salida
}

#[cfg(windows)]
fn contar_hilos(pid: u32) -> Option<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    // SAFETY: el snapshot se valida y se cierra en todas las salidas; la
    // estructura es local y `dwSize` se inicializa antes de cada recorrido.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return None;
        }
        let mut entrada = THREADENTRY32 {
            dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut total = 0u32;
        let mut actual = Thread32First(snapshot, &mut entrada);
        while actual != 0 && total < 4096 {
            if entrada.th32OwnerProcessID == pid {
                total = total.saturating_add(1);
            }
            actual = Thread32Next(snapshot, &mut entrada);
        }
        CloseHandle(snapshot);
        Some(total)
    }
}

#[cfg(not(windows))]
fn contar_hilos(_pid: u32) -> Option<u32> {
    None
}

#[cfg(windows)]
fn verificar_firma(ruta: &str) -> String {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows_sys::Win32::Security::WinTrust::{
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_FILE_INFO,
        WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE,
        WTD_STATEACTION_VERIFY, WTD_UI_NONE, WinVerifyTrust,
    };
    let ruta_w: Vec<u16> = ruta.encode_utf16().chain(Some(0)).collect();
    let mut archivo = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: ruta_w.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut datos = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        pPolicyCallbackData: std::ptr::null_mut(),
        pSIPClientData: std::ptr::null_mut(),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: windows_sys::Win32::Security::WinTrust::WINTRUST_DATA_0 {
            pFile: &mut archivo,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        hWVTStateData: std::ptr::null_mut(),
        pwszURLReference: std::ptr::null_mut(),
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        dwUIContext: 0,
        pSignatureSettings: std::ptr::null_mut(),
    };
    let mut accion = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: las estructuras y la ruta UTF-16 viven durante ambas llamadas; no
    // se usa interfaz ni comprobación de revocación en línea, y se libera el
    // estado de verificación con la segunda llamada.
    let codigo = unsafe {
        let estado = WinVerifyTrust(
            std::ptr::null_mut(),
            &mut accion,
            (&mut datos as *mut WINTRUST_DATA).cast::<c_void>(),
        );
        datos.dwStateAction = WTD_STATEACTION_CLOSE;
        let _ = WinVerifyTrust(
            std::ptr::null_mut(),
            &mut accion,
            (&mut datos as *mut WINTRUST_DATA).cast::<c_void>(),
        );
        estado
    };
    match codigo as u32 {
        0 => "Firma digital válida".into(),
        0x800B_0100 => "Sin firma digital incrustada".into(),
        0x800B_0114 => "El certificado ha caducado o no es de confianza".into(),
        otro => format!("Firma no verificada (0x{otro:08X})"),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ruta_del_propio_proceso_es_absoluta() {
        let ruta =
            ruta_ejecutable(std::process::id()).expect("la ruta propia debe estar accesible");
        assert!(std::path::Path::new(&ruta).is_absolute());
        assert!(
            ruta.to_lowercase().contains("pulzeh"),
            "ruta inesperada: {ruta}"
        );
    }

    #[test]
    fn detalle_del_propio_proceso_tiene_datos_reales() {
        let d = detalle(std::process::id());
        assert!(d.ruta.is_some());
        assert!(!d.firma.is_empty());
        assert!(d.hilos.is_some_and(|h| h > 0));
        assert!(d.handles.is_some_and(|h| h > 0));
        assert!(d.memoria_privada_bytes.is_some_and(|m| m > 0));
        assert!(d.memoria_trabajo_bytes.is_some_and(|m| m > 0));
        assert_ne!(d.prioridad, "No disponible");
        assert!(d.tiempo_cpu_ms.is_some());
    }

    #[test]
    fn tiempo_de_arranque_es_real() {
        let ms = tiempo_desde_arranque_ms().expect("Windows debe exponer la creación del proceso");
        assert!(ms < 86_400_000, "tiempo inesperado: {ms} ms");
    }

    #[test]
    fn pid_del_sistema_no_se_consulta() {
        assert!(ruta_ejecutable(4).is_none());
        assert!(ruta_ejecutable(0).is_none());
        assert_eq!(detalle(0).prioridad, "No disponible");
    }
}
