//! Solo metadatos. No se activa la recopilación global ni se inspecciona la carga útil.
use super::red::ConexionAplicacion;
use std::{
    collections::HashMap,
    mem::size_of,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::NetworkManagement::{IpHelper::*, WiFi::*};
use windows_sys::Win32::Networking::WinSock::*;
type Clave = (u32, u64, String, String, u16);
#[derive(Default)]
pub struct Contador {
    previa: HashMap<Clave, (u64, u64)>,
    hora: Option<Instant>,
}
impl Contador {
    pub fn medir(&mut self, lista: &mut [ConexionAplicacion], s: &sysinfo::System, ahora: Instant) {
        let dt = self
            .hora
            .replace(ahora)
            .map(|t| ahora.saturating_duration_since(t).as_secs_f64())
            .unwrap_or_default();
        let mut nuevos = HashMap::new();
        for c in lista {
            let Some(actual) = c.bytes else { continue };
            let Some(p) = s.process(sysinfo::Pid::from_u32(c.pid)) else {
                continue;
            };
            let k = (
                c.pid,
                p.start_time(),
                c.local.clone(),
                c.direccion_remota.clone(),
                c.puerto_remoto,
            );
            if let Some(&prev) = self.previa.get(&k) {
                c.tasa = delta(actual, prev, dt);
            }
            nuevos.insert(k, actual);
        }
        self.previa = nuevos;
    }
}
fn delta(actual: (u64, u64), prev: (u64, u64), dt: f64) -> Option<(f64, f64)> {
    if dt <= 0. {
        return None;
    }
    Some((
        actual.0.checked_sub(prev.0)? as f64 / dt,
        actual.1.checked_sub(prev.1)? as f64 / dt,
    ))
}
macro_rules! datos {
    ($fila:expr,$consulta:ident) => {{
        let mut rw = TCP_ESTATS_DATA_RW_v0::default();
        let mut rod = TCP_ESTATS_DATA_ROD_v0::default();
        // SAFETY: fila nativa y estructuras de salida v0 con sus tamaños exactos.
        let codigo = unsafe {
            $consulta(
                &$fila,
                TcpConnectionEstatsData,
                (&raw mut rw).cast(),
                0,
                size_of::<TCP_ESTATS_DATA_RW_v0>() as u32,
                null_mut(),
                0,
                0,
                (&raw mut rod).cast(),
                0,
                size_of::<TCP_ESTATS_DATA_ROD_v0>() as u32,
            )
        };
        (codigo == 0 && rw.EnableCollection).then_some((rod.DataBytesIn, rod.DataBytesOut))
    }};
}
pub fn bytes4(f: &MIB_TCPROW_OWNER_PID) -> Option<(u64, u64)> {
    let fila = MIB_TCPROW_LH {
        Anonymous: MIB_TCPROW_LH_0 { dwState: f.dwState },
        dwLocalAddr: f.dwLocalAddr,
        dwLocalPort: f.dwLocalPort,
        dwRemoteAddr: f.dwRemoteAddr,
        dwRemotePort: f.dwRemotePort,
    };
    datos!(fila, GetPerTcpConnectionEStats)
}
pub fn bytes6(f: &MIB_TCP6ROW_OWNER_PID) -> Option<(u64, u64)> {
    let fila = MIB_TCP6ROW {
        State: f.dwState as i32,
        LocalAddr: IN6_ADDR {
            u: IN6_ADDR_0 {
                Byte: f.ucLocalAddr,
            },
        },
        RemoteAddr: IN6_ADDR {
            u: IN6_ADDR_0 {
                Byte: f.ucRemoteAddr,
            },
        },
        dwLocalPort: f.dwLocalPort,
        dwRemotePort: f.dwRemotePort,
        dwLocalScopeId: f.dwLocalScopeId,
        dwRemoteScopeId: f.dwRemoteScopeId,
    };
    datos!(fila, GetPerTcp6ConnectionEStats)
}
pub fn wifi() -> String {
    let mut h = null_mut();
    let mut v = 0;
    let mut lista = null_mut();
    let mut filas = Vec::new();
    // SAFETY: la lista y los atributos los reserva WLAN. Los liberamos antes de cerrar la sesión.
    unsafe {
        if WlanOpenHandle(2, null(), &mut v, &mut h) != 0 {
            return "Servicio Wi-Fi no disponible".into();
        }
        if WlanEnumInterfaces(h, null(), &mut lista) == 0 && !lista.is_null() {
            let ptr = std::ptr::addr_of!((*lista).InterfaceInfo).cast::<WLAN_INTERFACE_INFO>();
            for n in 0..(*lista).dwNumberOfItems.min(32) {
                let interfaz = &*ptr.add(n as usize);
                if interfaz.isState != wlan_interface_state_connected {
                    continue;
                }
                let mut tam = 0;
                let mut datos = null_mut();
                if WlanQueryInterface(
                    h,
                    &interfaz.InterfaceGuid,
                    wlan_intf_opcode_current_connection,
                    null(),
                    &mut tam,
                    &mut datos,
                    null_mut(),
                ) == 0
                    && !datos.is_null()
                {
                    if tam as usize >= size_of::<WLAN_CONNECTION_ATTRIBUTES>() {
                        let a =
                            (*datos.cast::<WLAN_CONNECTION_ATTRIBUTES>()).wlanAssociationAttributes;
                        let ssid = String::from_utf8_lossy(
                            &a.dot11Ssid.ucSSID[..a.dot11Ssid.uSSIDLength.min(32) as usize],
                        );
                        let mut linea = format!(
                            "{ssid} · Señal {}% · Enlace {:.1} / {:.1} Mbps",
                            a.wlanSignalQuality,
                            a.ulRxRate as f64 / 1000.,
                            a.ulTxRate as f64 / 1000.
                        );
                        let mut canal = null_mut();
                        if WlanQueryInterface(
                            h,
                            &interfaz.InterfaceGuid,
                            wlan_intf_opcode_channel_number,
                            null(),
                            &mut tam,
                            &mut canal,
                            null_mut(),
                        ) == 0
                            && !canal.is_null()
                        {
                            if tam >= 4 {
                                linea.push_str(&format!(" · Canal {}", *canal.cast::<u32>()));
                            }
                            WlanFreeMemory(canal);
                        }
                        if a.wlanSignalQuality < 50 {
                            linea.push_str(" · Señal débil. Prueba cerca del router o por cable.");
                        }
                        filas.push(linea);
                    }
                    WlanFreeMemory(datos);
                }
            }
            WlanFreeMemory(lista.cast());
        }
        WlanCloseHandle(h, null());
    }
    if filas.is_empty() {
        "Sin Wi-Fi conectado o sin permiso de ubicación.".into()
    } else {
        filas.join("\n")
    }
}
pub fn router() -> String {
    let mut salida = Vec::new();
    for a in super::red::adaptadores_detallados()
        .iter()
        .filter(|a| a.estado == "Activo" && matches!(a.tipo, "Ethernet" | "Wi-Fi"))
        .take(3)
    {
        let Some(ip) = a
            .puertas_enlace
            .iter()
            .find_map(|s| s.parse::<std::net::Ipv4Addr>().ok())
        else {
            continue;
        };
        let m = super::red::muestrear_icmp(ip.octets(), 4);
        let texto = if m.rtts.is_empty() {
            "Sin respuesta ICMP. El router puede bloquearla.".into()
        } else {
            format!(
                "{:.1} ms · {} de {} respuestas",
                m.rtts.iter().sum::<u32>() as f64 / m.rtts.len() as f64,
                m.recibidos,
                m.enviados
            )
        };
        salida.push(format!("{} · {} · {}", a.nombre, ip, texto));
    }
    if salida.is_empty() {
        "Sin puerta de enlace IPv4 en Wi-Fi o Ethernet".into()
    } else {
        salida.join("\n")
    }
}
pub fn udp() -> Vec<(u32, u16, &'static str)> {
    let mut resultado = Vec::new();
    for (af, etiqueta) in [(AF_INET, "IPv4"), (AF_INET6, "IPv6")] {
        let mut n = 0;
        // SAFETY: tabla de propietario con filas alineadas a 4 bytes. Validamos tamaño y cantidad.
        unsafe {
            GetExtendedUdpTable(null_mut(), &mut n, 0, af as u32, UDP_TABLE_OWNER_PID, 0);
            if !(4..=4_194_304).contains(&n) {
                continue;
            }
            let mut buf = vec![0u32; (n as usize).div_ceil(4)];
            if GetExtendedUdpTable(
                buf.as_mut_ptr().cast(),
                &mut n,
                0,
                af as u32,
                UDP_TABLE_OWNER_PID,
                0,
            ) != 0
            {
                continue;
            }
            let ancho = if af == AF_INET {
                size_of::<MIB_UDPROW_OWNER_PID>()
            } else {
                size_of::<MIB_UDP6ROW_OWNER_PID>()
            };
            for fila in buf[1..]
                .chunks_exact(ancho / 4)
                .take((buf[0] as usize).min(2048))
            {
                let pid = fila[fila.len() - 1];
                let puerto = u16::from_be(fila[fila.len() - 2] as u16);
                resultado.push((pid, puerto, etiqueta));
            }
        }
    }
    resultado
}
#[test]
fn cambio_de_contadores() {
    assert_eq!(delta((100, 50), (50, 25), 2.), Some((25., 12.5)));
    assert!(delta((1, 2), (2, 2), 1.).is_none());
    assert!(delta((2, 2), (1, 1), 0.).is_none());
}

#[derive(Default)]
pub struct Local {
    pub rx: Option<std::sync::mpsc::Receiver<String>>,
    pub resultado: String,
}
pub fn resumen_udp() -> String {
    let filas = udp();
    if filas.is_empty() {
        return "Sin puertos UDP disponibles".into();
    }
    let mut grupos = std::collections::BTreeMap::<u32, Vec<String>>::new();
    for (pid, puerto, ip) in filas {
        grupos
            .entry(pid)
            .or_default()
            .push(format!("{ip} {puerto}"));
    }
    grupos
        .into_iter()
        .map(|(pid, puertos)| format!("PID {pid}   ·   {}", puertos.join(", ")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Una prueba puntual por resolvedor. Windows decide la ruta efectiva según sus directivas.
pub fn comparar_dns() -> String {
    use windows_sys::Win32::NetworkManagement::Dns::*;
    let nombre: Vec<_> = "www.microsoft.com.".encode_utf16().chain(Some(0)).collect();
    let mut resultados = Vec::new();
    for (titulo, ip) in [
        ("Sistema", None),
        ("Cloudflare", Some([1, 1, 1, 1])),
        ("Google", Some([8, 8, 8, 8])),
    ] {
        let mut lista = ip.map(|octetos| IP4_ARRAY {
            AddrCount: 1,
            AddrArray: [u32::from_ne_bytes(octetos)],
        });
        let servidor = lista
            .as_mut()
            .map_or(null_mut(), |p| (p as *mut IP4_ARRAY).cast());
        let mut registros = null_mut();
        let reloj = Instant::now();
        // SAFETY: nombre y servidor permanecen durante la consulta síncrona. DNS libera su lista.
        let ok = unsafe {
            DnsQuery_W(
                nombre.as_ptr(),
                DNS_TYPE_A,
                DNS_QUERY_BYPASS_CACHE | DNS_QUERY_WIRE_ONLY,
                servidor,
                &mut registros,
                null_mut(),
            )
        };
        let ms = reloj.elapsed().as_secs_f64() * 1000.;
        let recibido = !registros.is_null();
        if recibido {
            unsafe {
                DnsFree(registros.cast(), DnsFreeRecordList);
            }
        }
        resultados.push(if ok == 0 && recibido {
            format!("{titulo} · {ms:.1} ms")
        } else {
            format!("{titulo} · Sin respuesta válida ({ok})")
        });
    }
    resultados.push("Muestra puntual. Las directivas de Windows o VPN pueden redirigir consultas. No cambia los DNS.".into());
    resultados.join("\n")
}
