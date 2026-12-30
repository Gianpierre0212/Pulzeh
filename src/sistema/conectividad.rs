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
            c.incremento = None;
            c.tasa = None;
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
            if p.start_time() == 0 {
                continue;
            }
            if let Some(&prev) = self.previa.get(&k) {
                c.tasa = delta(actual, prev, dt);
                if c.tasa.is_some() {
                    c.incremento = Some((p.start_time(), actual.0 - prev.0, actual.1 - prev.1));
                }
            }
            nuevos.insert(k, actual);
        }
        self.previa = nuevos;
    }
}
fn delta(actual: (u64, u64), prev: (u64, u64), dt: f64) -> Option<(f64, f64)> {
    if !dt.is_finite() || dt <= 0. || dt > 10. {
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
    assert!(delta((2, 2), (1, 1), 20.).is_none());
}

#[derive(Default)]
pub struct Local {
    pub consumo: super::motores::conexion::Consumo,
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

/// Rota el orden para que cada resolvedor ocupe cada posición una vez.
pub fn comparar_dns() -> String {
    use windows_sys::Win32::NetworkManagement::Dns::*;
    let nombre: Vec<_> = "www.microsoft.com.".encode_utf16().chain(Some(0)).collect();
    let mut muestras = [[None; 3]; 3];
    let servidores = [
        ("Sistema", None),
        ("Cloudflare", Some([1, 1, 1, 1])),
        ("Google", Some([8, 8, 8, 8])),
    ];
    for ronda in [0, 1, 2] {
        for turno in 0..3 {
            let i = (ronda + turno) % 3;
            let ip = servidores[i].1;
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
            if ok == 0 && recibido {
                muestras[i][ronda] = Some(ms);
            }
        }
    }
    resumen_dns(servidores.map(|s| s.0), muestras)
}

fn resumen_dns(nombres: [&str; 3], muestras: [[Option<f64>; 3]; 3]) -> String {
    let mut lineas = Vec::new();
    let mut series = Vec::new();
    for (nombre, m) in nombres.into_iter().zip(muestras) {
        let mut tiempos: Vec<_> = m
            .into_iter()
            .flatten()
            .filter(|t| t.is_finite() && *t >= 0.)
            .collect();
        let variacion = tiempos.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / 2.;
        tiempos.sort_by(f64::total_cmp);
        if let [min, med, max] = tiempos.as_slice() {
            lineas.push(format!(
                "{nombre} · 3/3 · mediana {med:.1} ms · variación media {variacion:.1} ms · rango {min:.1}–{max:.1} ms"
            ));
            series.push((nombre, *min, *med, *max));
        } else {
            lineas.push(format!("{nombre} · {}/3 respuestas válidas", tiempos.len()));
        }
    }
    series.sort_by(|a, b| a.2.total_cmp(&b.2));
    let conclusion = match series.as_slice() {
        [mejor, otro, _]
            if mejor.3 < otro.1 && otro.2 - mejor.2 >= 5. && mejor.2 <= otro.2 * 0.8 =>
        {
            format!(
                "{} tuvo el menor tiempo en esta prueba. Repite en otro momento antes de decidir.",
                mejor.0
            )
        }
        _ => "Resultados incompletos o sin ventaja clara. Conserva tu configuración.".into(),
    };
    lineas.push(conclusion);
    lineas.push(
        "Windows o una VPN pueden redirigir las consultas. La prueba no cambia los servidores."
            .into(),
    );
    lineas.join("\n")
}
#[test]
fn comparacion_exige_tres_series_estables() {
    let n = ["A", "B", "C"];
    let a = [Some(10.); 3];
    let b = [Some(30.); 3];
    for c in [[None; 3], [Some(11.); 3], [Some(1.), Some(17.), Some(50.)]] {
        assert!(resumen_dns(n, [a, b, c]).contains("Conserva"));
    }
    assert!(resumen_dns(n, [b, a, b]).contains("B tuvo"));
}

#[test]
fn solo_suma_incrementos_tcp_consecutivos_y_sin_reinicios() {
    let pid = std::process::id();
    let mut sistema = sysinfo::System::new();
    sistema.refresh_processes(
        sysinfo::ProcessesToUpdate::Some(&[sysinfo::Pid::from_u32(pid)]),
        true,
    );
    let mut tabla = [ConexionAplicacion {
        local: "local:1".into(),
        bytes: Some((100, 50)),
        tasa: None,
        incremento: None,
        pid,
        nombre_proceso: "Ensayo".into(),
        estado: "Establecida",
        direccion_remota: "destino".into(),
        puerto_remoto: 443,
    }];
    let mut c = Contador::default();
    let inicio = Instant::now();
    for (paso, (datos, esperado)) in [
        (Some((100, 50)), None),
        (Some((300, 70)), Some((200, 20))),
        (Some((4, 5)), None),
        (None, None),
        (Some((20, 10)), None),
        (Some((40, 30)), Some((20, 20))),
    ]
    .into_iter()
    .enumerate()
    {
        tabla[0].bytes = datos;
        c.medir(
            &mut tabla,
            &sistema,
            inicio + std::time::Duration::from_secs(paso as u64),
        );
        assert_eq!(tabla[0].incremento.map(|(_, a, b)| (a, b)), esperado);
    }
}

#[test]
fn variacion_respeta_el_orden_temporal() {
    let m = [Some(20.), Some(80.), Some(30.)];
    let texto = resumen_dns(["X", "Y", "Z"], [m, [None; 3], [None; 3]]);
    assert!(texto.contains("variación media 55.0 ms"));
    assert!(texto.contains("0/3 respuestas"));
}
