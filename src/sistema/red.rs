use sysinfo::Networks;

/// Representa los datos básicos de la red.
pub struct EstadisticasRed {
    pub interfaces: usize,
    pub interfaces_fisicas_activas: usize,
    pub resumen_fisico_confirmado: bool,
    pub recibidos: u64,
    pub enviados: u64,
    pub descarga_bytes_segundo: f64,
    pub subida_bytes_segundo: f64,
    pub detalles_interfaces: Vec<InterfazRed>,
    pub conexiones_tcp: Vec<ConexionAplicacion>,
}

/// Conexión TCP vinculada por Windows a un proceso.
pub struct ConexionAplicacion {
    pub local: String,
    pub bytes: Option<(u64, u64)>,
    pub tasa: Option<(f64, f64)>,
    pub incremento: Option<(u64, u64, u64)>,
    pub pid: u32,
    pub nombre_proceso: String,
    pub estado: &'static str,
    pub direccion_remota: String,
    pub puerto_remoto: u16,
}

/// Contadores acumulados de una interfaz detectada por el sistema.
pub struct InterfazRed {
    pub nombre: String,
    pub tipo: &'static str,
    pub activa: bool,
    pub estado: &'static str,
    pub velocidad_bajada_bps: u64,
    pub velocidad_subida_bps: u64,
    pub recibidos: u64,
    pub enviados: u64,
    pub errores_recibidos: u64,
    pub errores_enviados: u64,
}

/// Actualiza la información de las interfaces de red.
pub fn actualizar(redes: &mut Networks) {
    redes.refresh(true);
}

/// Lee los datos acumulados de todas las interfaces.
pub fn leer(redes: &Networks) -> EstadisticasRed {
    let mut recibidos = 0;
    let mut enviados = 0;
    let mut detalles_interfaces = Vec::with_capacity(redes.len());

    for (nombre, red) in redes {
        recibidos += red.total_received();
        enviados += red.total_transmitted();
        detalles_interfaces.push(InterfazRed {
            nombre: nombre.clone(),
            tipo: clasificar_interfaz(nombre),
            activa: red.received() > 0 || red.transmitted() > 0,
            estado: "Estado físico no consultado",
            velocidad_bajada_bps: 0,
            velocidad_subida_bps: 0,
            recibidos: red.total_received(),
            enviados: red.total_transmitted(),
            errores_recibidos: red.total_errors_on_received(),
            errores_enviados: red.total_errors_on_transmitted(),
        });
    }

    detalles_interfaces.sort_by(|a, b| a.nombre.cmp(&b.nombre));

    EstadisticasRed {
        interfaces: redes.len(),
        interfaces_fisicas_activas: 0,
        resumen_fisico_confirmado: false,
        recibidos,
        enviados,
        descarga_bytes_segundo: 0.0,
        subida_bytes_segundo: 0.0,
        detalles_interfaces,
        conexiones_tcp: Vec::new(),
    }
}

/// Resume el tráfico de Ethernet y Wi-Fi conectados.
/// Si Windows no confirma ninguna interfaz física, conserva el agregado total.
pub fn aplicar_resumen_fisico(estadisticas: &mut EstadisticasRed) {
    let mut recibidos_fisicos = 0_u64;
    let mut enviados_fisicos = 0_u64;
    let mut cantidad_fisicas = 0_usize;

    let mut recibidos_totales = 0_u64;
    let mut enviados_totales = 0_u64;

    for interfaz in &estadisticas.detalles_interfaces {
        recibidos_totales += interfaz.recibidos;
        enviados_totales += interfaz.enviados;

        let es_fisica = interfaz.tipo == "Ethernet" || interfaz.tipo == "Wi-Fi";
        let esta_conectada = interfaz.estado == "Conectado";

        if es_fisica && esta_conectada {
            recibidos_fisicos += interfaz.recibidos;
            enviados_fisicos += interfaz.enviados;
            cantidad_fisicas += 1;
        }
    }

    estadisticas.resumen_fisico_confirmado = cantidad_fisicas > 0;
    estadisticas.interfaces_fisicas_activas = cantidad_fisicas;

    if estadisticas.resumen_fisico_confirmado {
        estadisticas.recibidos = recibidos_fisicos;
        estadisticas.enviados = enviados_fisicos;
    } else {
        estadisticas.recibidos = recibidos_totales;
        estadisticas.enviados = enviados_totales;
    }
}

/// Consulta conexiones TCP IPv4 e IPv6 y obtiene el PID propietario.
/// Esto cuenta conexiones; no mide bytes transferidos por aplicación.
#[cfg(windows)]
pub fn leer_conexiones_por_aplicacion(
    sistema: &sysinfo::System,
    trafico: bool,
) -> Vec<ConexionAplicacion> {
    let mut conexiones = Vec::new();
    leer_tabla_tcp_ipv4(&mut conexiones, trafico);
    leer_tabla_tcp_ipv6(&mut conexiones, trafico);

    for conexion in &mut conexiones {
        if let Some(proceso) = sistema.process(sysinfo::Pid::from_u32(conexion.pid)) {
            conexion.nombre_proceso = proceso.name().to_string_lossy().into_owned();
        }
    }
    conexiones
}

#[cfg(windows)]
fn leer_tabla_tcp_ipv6(salida: &mut Vec<ConexionAplicacion>, trafico: bool) {
    use std::{ffi::c_void, mem::size_of, net::Ipv6Addr, slice};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP_STATE_ESTAB, MIB_TCP6ROW_OWNER_PID, MIB_TCP6TABLE_OWNER_PID,
        TCP_TABLE_OWNER_PID_CONNECTIONS,
    };

    let mut bytes_necesarios = 0u32;
    let familia = windows_sys::Win32::Networking::WinSock::AF_INET6 as u32;
    // SAFETY: la primera llamada con puntero nulo solo consulta el tamaño.
    let resultado = unsafe {
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut bytes_necesarios,
            0,
            familia,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        )
    };
    if bytes_necesarios == 0 || resultado == 0 {
        return;
    }

    let mut buffer = vec![0u64; (bytes_necesarios as usize).div_ceil(size_of::<u64>())];
    // SAFETY: el búfer se alinea a u64 y tiene al menos los bytes solicitados.
    let resultado = unsafe {
        GetExtendedTcpTable(
            buffer.as_mut_ptr().cast::<c_void>(),
            &mut bytes_necesarios,
            0,
            familia,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        )
    };
    if resultado != 0 {
        return;
    }

    let tabla = buffer.as_ptr().cast::<MIB_TCP6TABLE_OWNER_PID>();
    // SAFETY: la API rellenó la cabecera y `dwNumEntries` filas dentro del búfer.
    let filas = unsafe {
        let cantidad = (*tabla).dwNumEntries as usize;
        let inicio: *const MIB_TCP6ROW_OWNER_PID = std::ptr::addr_of!((*tabla).table).cast();
        slice::from_raw_parts(inicio, cantidad)
    };
    for fila in filas {
        salida.push(ConexionAplicacion {
            local: if trafico {
                format!(
                    "{:?}%{}:{}%{}",
                    fila.ucLocalAddr, fila.dwLocalScopeId, fila.dwLocalPort, fila.dwRemoteScopeId
                )
            } else {
                String::new()
            },
            bytes: if trafico && salida.len() < 256 && fila.dwState as i32 == MIB_TCP_STATE_ESTAB {
                super::conectividad::bytes6(fila)
            } else {
                None
            },
            tasa: None,
            incremento: None,
            pid: fila.dwOwningPid,
            nombre_proceso: "Proceso no disponible".to_string(),
            estado: if fila.dwState as i32 == MIB_TCP_STATE_ESTAB {
                "Establecida"
            } else {
                "Conexión TCP"
            },
            direccion_remota: Ipv6Addr::from(fila.ucRemoteAddr).to_string(),
            puerto_remoto: u16::from_be(fila.dwRemotePort as u16),
        });
    }
}

#[cfg(windows)]
fn leer_tabla_tcp_ipv4(salida: &mut Vec<ConexionAplicacion>, trafico: bool) {
    use std::{ffi::c_void, mem::size_of, slice};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP_STATE_ESTAB, MIB_TCPROW_OWNER_PID, MIB_TCPTABLE_OWNER_PID,
        TCP_TABLE_OWNER_PID_CONNECTIONS,
    };

    let mut bytes_necesarios = 0u32;
    // SAFETY: la primera llamada con puntero nulo solo consulta el tamaño.
    let resultado = unsafe {
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut bytes_necesarios,
            0,
            windows_sys::Win32::Networking::WinSock::AF_INET as u32,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        )
    };
    if bytes_necesarios == 0 || resultado == 0 {
        return;
    }

    let mut buffer = vec![0u64; (bytes_necesarios as usize).div_ceil(size_of::<u64>())];
    // SAFETY: el búfer se alinea a u64 y tiene al menos los bytes solicitados.
    let resultado = unsafe {
        GetExtendedTcpTable(
            buffer.as_mut_ptr().cast::<c_void>(),
            &mut bytes_necesarios,
            0,
            windows_sys::Win32::Networking::WinSock::AF_INET as u32,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        )
    };
    if resultado != 0 {
        return;
    }

    let tabla = buffer.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>();
    // SAFETY: la API rellenó la cabecera y `dwNumEntries` filas dentro del búfer.
    let filas = unsafe {
        let cantidad = (*tabla).dwNumEntries as usize;
        let inicio: *const MIB_TCPROW_OWNER_PID = std::ptr::addr_of!((*tabla).table).cast();
        slice::from_raw_parts(inicio, cantidad)
    };
    for fila in filas {
        salida.push(ConexionAplicacion {
            local: if trafico {
                format!("{}:{}", fila.dwLocalAddr, fila.dwLocalPort)
            } else {
                String::new()
            },
            bytes: if trafico && salida.len() < 256 && fila.dwState as i32 == MIB_TCP_STATE_ESTAB {
                super::conectividad::bytes4(fila)
            } else {
                None
            },
            tasa: None,
            incremento: None,
            pid: fila.dwOwningPid,
            nombre_proceso: "Proceso no disponible".to_string(),
            estado: if fila.dwState as i32 == MIB_TCP_STATE_ESTAB {
                "Establecida"
            } else {
                "Conexión TCP"
            },
            direccion_remota: formatear_ipv4(fila.dwRemoteAddr),
            puerto_remoto: u16::from_be(fila.dwRemotePort as u16),
        });
    }
}

#[cfg(windows)]
fn formatear_ipv4(direccion: u32) -> String {
    let octetos = direccion.to_ne_bytes();
    format!(
        "{}.{}.{}.{}",
        octetos[0], octetos[1], octetos[2], octetos[3]
    )
}

#[cfg(not(windows))]
pub fn leer_conexiones_por_aplicacion(_sistema: &sysinfo::System) -> Vec<ConexionAplicacion> {
    Vec::new()
}

/// En Windows, reemplaza la clasificación aproximada por datos de la tabla de interfaces.
#[cfg(windows)]
pub fn enriquecer_desde_windows(estadisticas: &mut EstadisticasRed) {
    use std::slice;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
    };
    use windows_sys::Win32::NetworkManagement::Ndis::{IfOperStatusUp, MediaConnectStateConnected};

    let mut tabla: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: la API asigna la tabla y solo se accede si devolvió éxito y un
    // puntero no nulo; se libera abajo con FreeMibTable.
    if unsafe { GetIfTable2(&mut tabla) } != 0 || tabla.is_null() {
        return;
    }

    // SAFETY: la tabla contiene `NumEntries` filas contiguas hasta liberarla.
    let filas = unsafe {
        let cantidad = (*tabla).NumEntries as usize;
        let inicio: *const MIB_IF_ROW2 = std::ptr::addr_of!((*tabla).Table).cast();
        slice::from_raw_parts(inicio, cantidad)
    };

    for fila in filas {
        let alias = convertir_utf16(&fila.Alias);
        let descripcion = convertir_utf16(&fila.Description);
        let entrada = estadisticas
            .detalles_interfaces
            .iter_mut()
            .find(|interfaz| {
                interfaz.nombre.eq_ignore_ascii_case(&alias)
                    || interfaz.nombre.eq_ignore_ascii_case(&descripcion)
            });

        if let Some(interfaz) = entrada {
            interfaz.nombre = if alias.is_empty() { descripcion } else { alias };
            interfaz.tipo = match fila.Type {
                // netioapi.h: bit 0 = hardware, bit 1 = filtro.
                6 | 71 if fila.InterfaceAndOperStatusFlags._bitfield & 3 != 1 => "Virtual o filtro",
                6 => "Ethernet",
                71 => "Wi-Fi",
                24 => "Loopback",
                131 => "Túnel",
                _ => "Otro adaptador",
            };
            interfaz.estado = if fila.OperStatus == IfOperStatusUp
                && fila.MediaConnectState == MediaConnectStateConnected
            {
                "Conectado"
            } else if fila.OperStatus == IfOperStatusUp {
                "Activo; conexión física no confirmada"
            } else {
                "Desconectado o no disponible"
            };
            interfaz.velocidad_bajada_bps = fila.ReceiveLinkSpeed;
            interfaz.velocidad_subida_bps = fila.TransmitLinkSpeed;
        }
    }

    // SAFETY: `tabla` la asignó GetIfTable2 y no se volvió a usar tras liberarla.
    unsafe { FreeMibTable(tabla.cast()) };
}

#[cfg(not(windows))]
pub fn enriquecer_desde_windows(_estadisticas: &mut EstadisticasRed) {}

#[cfg(windows)]
fn convertir_utf16(texto: &[u16]) -> String {
    let fin = texto
        .iter()
        .position(|caracter| *caracter == 0)
        .unwrap_or(texto.len());
    String::from_utf16_lossy(&texto[..fin])
}

/// Clasifica por nombre cuando el controlador expone una etiqueta conocida.
/// Es una pista orientativa; Windows puede usar nombres de fabricante distintos.
fn clasificar_interfaz(nombre: &str) -> &'static str {
    let nombre = nombre.to_ascii_lowercase();
    if nombre.contains("wi-fi") || nombre.contains("wifi") || nombre.contains("wireless") {
        "Posible Wi-Fi (según nombre)"
    } else if nombre.contains("ethernet") || nombre.contains("gigabit") {
        "Posible Ethernet (según nombre)"
    } else if nombre.contains("loopback") || nombre.contains("virtual") || nombre.contains("vpn") {
        "Virtual o VPN (según nombre)"
    } else {
        "Tipo no identificado"
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MuestraIcmp {
    pub enviados: u32,
    pub recibidos: u32,
    pub rtts: Vec<u32>,
}

impl MuestraIcmp {
    pub fn perdida_porcentaje(&self) -> Option<f64> {
        (self.enviados > 0)
            .then(|| (self.enviados - self.recibidos) as f64 / self.enviados as f64 * 100.)
    }
}

/// Envía varias solicitudes ICMP reales para calcular pérdida y jitter.
#[cfg(windows)]
pub fn muestrear_icmp(ipv4: [u8; 4], cantidad: u8) -> MuestraIcmp {
    use std::ffi::c_void;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
    };
    let mut muestra = MuestraIcmp::default();
    // SAFETY: el handle ICMP se crea y se cierra en esta función; cada búfer de
    // respuesta tiene el tamaño que espera IcmpSendEcho y vive hasta la llamada.
    unsafe {
        let handle = IcmpCreateFile();
        if handle.is_null() || handle == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
            return muestra;
        }
        let datos = [0u8; 16];
        for _ in 0..cantidad.clamp(1, 20) {
            let mut respuesta = [0u8; 128];
            muestra.enviados += 1;
            let recibidos = IcmpSendEcho(
                handle,
                u32::from_ne_bytes(ipv4),
                datos.as_ptr().cast::<c_void>(),
                datos.len() as u16,
                std::ptr::null(),
                respuesta.as_mut_ptr().cast::<c_void>(),
                respuesta.len() as u32,
                1_000,
            );
            if recibidos > 0 {
                let eco = std::ptr::read_unaligned(respuesta.as_ptr().cast::<ICMP_ECHO_REPLY>());
                if eco.Status == 0 {
                    muestra.recibidos += 1;
                    muestra.rtts.push(eco.RoundTripTime);
                }
            }
        }
        IcmpCloseHandle(handle);
    }
    muestra
}

#[cfg(not(windows))]
pub fn muestrear_icmp(_ipv4: [u8; 4], _cantidad: u8) -> MuestraIcmp {
    MuestraIcmp::default()
}

/// Jitter en ms como diferencia media absoluta entre muestras consecutivas.
pub fn jitter_ms(rtts: &[u32]) -> Option<f64> {
    if rtts.len() < 2 {
        return None;
    }
    let suma: u64 = rtts
        .windows(2)
        .map(|par| u64::from(par[0].abs_diff(par[1])))
        .sum();
    Some(suma as f64 / (rtts.len() - 1) as f64)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdaptadorDetallado {
    pub nombre: String,
    pub descripcion: String,
    pub estado: &'static str,
    pub tipo: &'static str,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub puertas_enlace: Vec<String>,
    pub dns: Vec<String>,
    pub velocidad_bps: u64,
    pub mtu: u32,
    pub mac: String,
}

#[cfg(windows)]
unsafe fn ip_de_sockaddr(
    sa: *const windows_sys::Win32::Networking::WinSock::SOCKADDR,
) -> Option<std::net::IpAddr> {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, SOCKADDR_IN, SOCKADDR_IN6};
    if sa.is_null() {
        return None;
    }
    // SAFETY: el llamador garantiza que el puntero apunta a una estructura
    // sockaddr válida devuelta por GetAdaptersAddresses durante esta llamada.
    unsafe {
        match (*sa).sa_family {
            AF_INET => {
                let sin = &*sa.cast::<SOCKADDR_IN>();
                Some(IpAddr::V4(Ipv4Addr::from(
                    sin.sin_addr.S_un.S_addr.to_ne_bytes(),
                )))
            }
            AF_INET6 => {
                let sin6 = &*sa.cast::<SOCKADDR_IN6>();
                Some(IpAddr::V6(Ipv6Addr::from(sin6.sin6_addr.u.Byte)))
            }
            _ => None,
        }
    }
}

/// Lee direcciones IP, puerta de enlace, DNS, MTU y velocidad negociada con
/// `GetAdaptersAddresses`. Solo se llama bajo demanda.
#[cfg(windows)]
pub fn adaptadores_detallados() -> Vec<AdaptadorDetallado> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_MULTICAST,
        GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
    };
    let banderas = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
    let mut tam = 16_384u32;
    let mut buffer: Vec<u64> = Vec::new();
    let mut exito = false;
    for _ in 0..3 {
        buffer.resize((tam as usize).div_ceil(8), 0);
        // SAFETY: el búfer está alineado y tiene al menos `tam` bytes; la API
        // escribe las estructuras y actualiza `tam` si necesita más espacio.
        let estado = unsafe {
            GetAdaptersAddresses(
                0,
                banderas,
                std::ptr::null(),
                buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>(),
                &mut tam,
            )
        };
        if estado == 0 {
            exito = true;
            break;
        }
        if estado != 111 {
            // ERROR_BUFFER_OVERFLOW
            break;
        }
        if tam > 8 * 1024 * 1024 {
            break;
        }
    }
    if !exito {
        return Vec::new();
    }
    let mut salida = Vec::new();
    let mut actual = buffer.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
    let mut cantidad = 0usize;
    // SAFETY: GetAdaptersAddresses devolvió una lista enlazada válida dentro de
    // `buffer`; las estructuras anidadas viven mientras no se libera y vivan.
    unsafe {
        while !actual.is_null() && cantidad < 128 {
            cantidad += 1;
            let a = &*actual;
            let mut datos = AdaptadorDetallado {
                nombre: convertir_utf16_ptr(a.FriendlyName),
                descripcion: convertir_utf16_ptr(a.Description),
                estado: if a.OperStatus
                    == windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp
                {
                    "Activo"
                } else {
                    "Desconectado o no disponible"
                },
                tipo: match a.IfType {
                    6 => "Ethernet",
                    71 => "Wi-Fi",
                    24 => "Loopback",
                    131 => "Túnel",
                    _ => "Otro adaptador",
                },
                ipv4: Vec::new(),
                ipv6: Vec::new(),
                puertas_enlace: Vec::new(),
                dns: Vec::new(),
                velocidad_bps: a.ReceiveLinkSpeed,
                mtu: a.Mtu,
                mac: a.PhysicalAddress[..(a.PhysicalAddressLength.min(8) as usize)]
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(":"),
            };
            let mut u = a.FirstUnicastAddress;
            let mut guardia = 0;
            while !u.is_null() && guardia < 64 {
                guardia += 1;
                if let Some(ip) = ip_de_sockaddr((*u).Address.lpSockaddr) {
                    match ip {
                        std::net::IpAddr::V4(v) => datos.ipv4.push(v.to_string()),
                        std::net::IpAddr::V6(v) => {
                            if !v.is_unicast_link_local() || datos.ipv6.len() < 4 {
                                datos.ipv6.push(v.to_string());
                            }
                        }
                    }
                }
                u = (*u).Next;
            }
            let mut d = a.FirstDnsServerAddress;
            let mut guardia = 0;
            while !d.is_null() && guardia < 16 {
                guardia += 1;
                if let Some(ip) = ip_de_sockaddr((*d).Address.lpSockaddr) {
                    datos.dns.push(ip.to_string());
                }
                d = (*d).Next;
            }
            let mut g = a.FirstGatewayAddress;
            let mut guardia = 0;
            while !g.is_null() && guardia < 16 {
                guardia += 1;
                if let Some(ip) = ip_de_sockaddr((*g).Address.lpSockaddr) {
                    datos.puertas_enlace.push(ip.to_string());
                }
                g = (*g).Next;
            }
            if !datos.nombre.is_empty() {
                salida.push(datos);
            }
            actual = a.Next;
        }
    }
    salida.sort_by(|a, b| {
        (a.tipo != "Ethernet" && a.tipo != "Wi-Fi")
            .cmp(&(b.tipo != "Ethernet" && b.tipo != "Wi-Fi"))
            .then_with(|| a.nombre.cmp(&b.nombre))
    });
    salida
}

#[cfg(windows)]
unsafe fn convertir_utf16_ptr(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut n = 0usize;
    // SAFETY: el puntero procede de GetAdaptersAddresses y apunta a una cadena
    // UTF-16 terminada en cero dentro del búfer vivo durante la llamada.
    unsafe {
        while n < 1024 && *ptr.add(n) != 0 {
            n += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr, n))
    }
}

#[cfg(not(windows))]
pub fn adaptadores_detallados() -> Vec<AdaptadorDetallado> {
    Vec::new()
}

/// Calcula tasas de transferencia a partir de dos lecturas y el tiempo transcurrido.
pub fn calcular_velocidades(
    lectura_anterior: &EstadisticasRed,
    lectura_actual: &EstadisticasRed,
    segundos: f64,
) -> (f64, f64) {
    if segundos <= 0.0 {
        return (0.0, 0.0);
    }

    // Solo comparamos contadores de la misma interfaz presente en ambas lecturas.
    let mut descarga = 0.;
    let mut subida = 0.;
    for actual in &lectura_actual.detalles_interfaces {
        if lectura_actual.resumen_fisico_confirmado
            && !(matches!(actual.tipo, "Ethernet" | "Wi-Fi") && actual.estado == "Conectado")
        {
            continue;
        }
        if let Some(previa) = lectura_anterior
            .detalles_interfaces
            .iter()
            .find(|i| i.nombre == actual.nombre && i.estado == actual.estado)
        {
            descarga += actual.recibidos.saturating_sub(previa.recibidos) as f64;
            subida += actual.enviados.saturating_sub(previa.enviados) as f64;
        }
    }
    (descarga / segundos, subida / segundos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn interfaz(nombre: &str, recibidos: u64) -> InterfazRed {
        InterfazRed {
            nombre: nombre.into(),
            tipo: "Ethernet",
            activa: true,
            estado: "Conectado",
            velocidad_bajada_bps: 1_000_000_000,
            velocidad_subida_bps: 1_000_000_000,
            recibidos,
            enviados: recibidos,
            errores_recibidos: 0,
            errores_enviados: 0,
        }
    }

    fn estadisticas(recibidos: u64) -> EstadisticasRed {
        EstadisticasRed {
            interfaces: 1,
            interfaces_fisicas_activas: 1,
            resumen_fisico_confirmado: true,
            recibidos,
            enviados: recibidos,
            descarga_bytes_segundo: 0.,
            subida_bytes_segundo: 0.,
            detalles_interfaces: vec![interfaz("Ethernet", recibidos)],
            conexiones_tcp: Vec::new(),
        }
    }

    #[test]
    fn jitter_y_perdida_se_calculan_con_muestras() {
        assert_eq!(jitter_ms(&[]), None);
        assert_eq!(jitter_ms(&[4]), None);
        assert_eq!(jitter_ms(&[10, 14, 12, 15]), Some((4. + 2. + 3.) / 3.));
        let m = MuestraIcmp {
            enviados: 4,
            recibidos: 1,
            rtts: vec![12],
        };
        assert_eq!(m.perdida_porcentaje(), Some(75.));
        assert_eq!(MuestraIcmp::default().perdida_porcentaje(), None);
    }

    #[test]
    fn calcula_velocidades_por_intervalo() {
        let (bajada, subida) =
            calcular_velocidades(&estadisticas(1_000), &estadisticas(3_000), 2.0);
        assert_eq!((bajada, subida), (1_000., 1_000.));
    }

    #[test]
    fn contadores_reiniciados_no_producen_picos() {
        let anterior = super::EstadisticasRed {
            detalles_interfaces: vec![interfaz("Wi-Fi", 5_000)],
            ..estadisticas(5_000)
        };
        let actual = super::EstadisticasRed {
            detalles_interfaces: vec![interfaz("Wi-Fi", 120)],
            ..estadisticas(120)
        };
        assert_eq!(calcular_velocidades(&anterior, &actual, 1.0), (0., 0.));
    }

    #[test]
    fn ignora_intervalos_nulos_o_interfaces_nuevas() {
        assert_eq!(
            calcular_velocidades(&estadisticas(1_000), &estadisticas(2_000), 0.0),
            (0., 0.)
        );
        let nueva = super::EstadisticasRed {
            detalles_interfaces: vec![interfaz("Wi-Fi", 900)],
            ..estadisticas(900)
        };
        assert_eq!(
            calcular_velocidades(&estadisticas(1_000), &nueva, 1.0),
            (0., 0.)
        );
    }
}
