//! Diagnóstico de seguridad de solo lectura con APIs nativas de Windows.
//!
//! No modifica Defender, el firewall, UAC ni ningún servicio. Solo consulta
//! estados expuestos por el registro y el administrador de servicios; cuando
//! Windows no expone un dato se indica «No disponible».
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, RegCloseKey, RegOpenKeyExW,
    RegQueryValueExW,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EstadoSeguridad {
    pub etiqueta: &'static str,
    pub estado: String,
    pub origen: &'static str,
}

fn ancho(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(Some(0)).collect()
}

fn leer_dword(ruta: &str, valor: &str) -> Option<u32> {
    let ruta_w = ancho(ruta);
    let valor_w = ancho(valor);
    let mut clave: HKEY = std::ptr::null_mut();
    // SAFETY: las cadenas están terminadas en cero; la clave se cierra al final.
    let abierta = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            ruta_w.as_ptr(),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &mut clave,
        )
    };
    if abierta != 0 || clave.is_null() {
        return None;
    }
    let mut tipo = 0u32;
    let mut bytes = 4u32;
    let mut dato = 0u32;
    let leido = unsafe {
        RegQueryValueExW(
            clave,
            valor_w.as_ptr(),
            std::ptr::null(),
            &mut tipo,
            (&mut dato as *mut u32).cast(),
            &mut bytes,
        )
    };
    unsafe { RegCloseKey(clave) };
    (leido == 0 && tipo == 4 && bytes == 4).then_some(dato)
}

fn texto_dword(ruta: &str, valor: &str, activo: &str, inactivo: &str) -> Option<String> {
    leer_dword(ruta, valor).map(|v| {
        if v != 0 {
            activo.to_owned()
        } else {
            inactivo.to_owned()
        }
    })
}

fn contar_valores(ruta: &str) -> Option<usize> {
    use windows_sys::Win32::System::Registry::RegQueryInfoKeyW;
    let ruta_w = ancho(ruta);
    let mut clave: HKEY = std::ptr::null_mut();
    let abierta = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            ruta_w.as_ptr(),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &mut clave,
        )
    };
    if abierta != 0 || clave.is_null() {
        return None;
    }
    let mut valores = 0u32;
    // SAFETY: `clave` está abierta y el resto de punteros de salida son locales.
    let leido = unsafe {
        RegQueryInfoKeyW(
            clave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut valores,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    unsafe { RegCloseKey(clave) };
    (leido == 0).then_some(valores as usize)
}

#[cfg(windows)]
pub(crate) fn estado_servicio(nombre: &str) -> Option<&'static str> {
    use windows_sys::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatus, SC_MANAGER_CONNECT,
        SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_STATUS,
    };
    let nombre_w = ancho(nombre);
    // SAFETY: los handles se validan y cierran en todas las salidas; la cadena
    // es UTF-16 terminada en cero y la estructura de estado es local.
    unsafe {
        let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return None;
        }
        let servicio = OpenServiceW(scm, nombre_w.as_ptr(), SERVICE_QUERY_STATUS);
        if servicio.is_null() {
            CloseServiceHandle(scm);
            return None;
        }
        let mut estado = SERVICE_STATUS::default();
        let ok = QueryServiceStatus(servicio, &mut estado);
        CloseServiceHandle(servicio);
        CloseServiceHandle(scm);
        (ok != 0).then_some({
            if estado.dwCurrentState == SERVICE_RUNNING {
                "En ejecución"
            } else if estado.dwCurrentState == 1 {
                "Detenido"
            } else if estado.dwCurrentState == 3 {
                "Deteniéndose"
            } else if estado.dwCurrentState == 2 {
                "Iniciando"
            } else {
                "Estado distinto de activo"
            }
        })
    }
}

/// Reúne el estado defensivo del equipo sin modificar ninguna protección.
pub fn resumen_windows() -> String {
    let mut texto = super::motores::arranque::incidencias();
    texto.push_str("\nUn servicio detenido puede iniciarse bajo demanda.");
    for (id, nombre) in [
        ("wuauserv", "Windows Update"),
        ("BITS", "Transferencias"),
        ("WSearch", "Búsqueda"),
        ("Spooler", "Impresión"),
        ("W32Time", "Hora"),
        ("Dnscache", "DNS"),
        ("Schedule", "Programador de tareas"),
    ] {
        texto.push_str(&format!(
            "\n{nombre} · {}",
            estado_servicio(id).unwrap_or("Sin acceso")
        ));
    }
    texto
}

pub fn leer() -> Vec<EstadoSeguridad> {
    let mut salida = Vec::new();
    let defender = estado_servicio("WinDefend").map_or_else(
        || "No disponible (servicio protegido o no expuesto)".to_owned(),
        |v| v.to_owned(),
    );
    salida.push(EstadoSeguridad {
        etiqueta: "Microsoft Defender (servicio)",
        estado: defender,
        origen: "Administrador de servicios",
    });
    let tiempo_real = texto_dword(
        r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
        "DisableRealtimeMonitoring",
        "Desactivado según registro",
        "Activo según registro",
    )
    .unwrap_or_else(|| "No disponible (protegido por Windows)".into());
    salida.push(EstadoSeguridad {
        etiqueta: "Protección en tiempo real",
        estado: tiempo_real,
        origen: "Registro de Windows (solo lectura)",
    });
    let exclusiones = match (
        contar_valores(r"SOFTWARE\Microsoft\Windows Defender\Exclusions\Paths"),
        contar_valores(r"SOFTWARE\Microsoft\Windows Defender\Exclusions\Extensions"),
    ) {
        (None, None) => "No disponible (protegido por Windows)".into(),
        (rutas, extensiones) => format!(
            "{} ruta(s) y {} extensión(es) excluidas",
            rutas.unwrap_or(0),
            extensiones.unwrap_or(0)
        ),
    };
    salida.push(EstadoSeguridad {
        etiqueta: "Exclusiones de Defender",
        estado: exclusiones,
        origen: "Registro de Windows (solo lectura)",
    });
    let firewall =
        estado_servicio("mpssvc").map_or_else(|| "No disponible".to_owned(), |v| v.to_owned());
    salida.push(EstadoSeguridad {
        etiqueta: "Firewall de Windows (servicio)",
        estado: firewall,
        origen: "Administrador de servicios",
    });
    let perfiles = [
        ("Perfil de dominio", "DomainProfile"),
        ("Perfil privado", "StandardProfile"),
        ("Perfil público", "PublicProfile"),
    ];
    let mut activos = 0;
    let mut medidos = 0;
    let mut desconocidos = 0;
    for (_, clave) in perfiles {
        let ruta = format!(
            r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\{clave}"
        );
        match leer_dword(&ruta, "EnableFirewall") {
            Some(v) => {
                medidos += 1;
                if v != 0 {
                    activos += 1;
                }
            }
            None => desconocidos += 1,
        }
    }
    let estado_firewall = if medidos == 0 {
        "No disponible (requiere permisos o no expuesto)".into()
    } else if activos == perfiles.len() {
        "Activo en los 3 perfiles".into()
    } else if activos == 0 {
        format!("Desactivado en los perfiles medidos ({medidos})")
    } else {
        format!("Activo en {activos} de {medidos} perfiles medidos")
    };
    if desconocidos > 0 && medidos > 0 {
        salida.push(EstadoSeguridad {
            etiqueta: "Firewall por perfiles",
            estado: format!("{estado_firewall} · {desconocidos} perfil(es) sin datos"),
            origen: "Registro de Windows (solo lectura)",
        });
    } else {
        salida.push(EstadoSeguridad {
            etiqueta: "Firewall por perfiles",
            estado: estado_firewall,
            origen: "Registro de Windows (solo lectura)",
        });
    }
    let uac = texto_dword(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
        "EnableLUA",
        "Control de cuentas de usuario activo",
        "Control de cuentas de usuario desactivado",
    )
    .unwrap_or_else(|| "No disponible".into());
    salida.push(EstadoSeguridad {
        etiqueta: "UAC",
        estado: uac,
        origen: "Registro de Windows (solo lectura)",
    });
    salida.push(EstadoSeguridad {
        etiqueta: "Antivirus registrados (sin comprobar actividad)",
        estado: super::proveedores::antivirus(),
        origen: "Centro de seguridad de Windows",
    });
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lectura_no_falla_y_es_coherente() {
        let estados = leer();
        assert!(estados.len() >= 6);
        for e in &estados {
            assert!(!e.etiqueta.is_empty());
            assert!(!e.estado.is_empty());
            assert!(!e.origen.is_empty());
        }
    }

    #[test]
    fn servicio_inexistente_no_devuelve_estado() {
        assert!(estado_servicio("pulzeh-servicio-inexistente-xyz").is_none());
    }

    #[test]
    fn dword_inexistente_es_none() {
        assert!(leer_dword(r"SOFTWARE\PULZEH\NoExiste", "NoExiste").is_none());
    }
}
