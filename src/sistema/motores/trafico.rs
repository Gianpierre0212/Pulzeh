//! Ventana local de cinco segundos. Solo consume PID y tamaño de eventos v0
//! del proveedor Microsoft-Windows-Kernel-Network. No crea archivos de traza.
use std::{
    collections::BTreeMap,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use windows_sys::{
    Win32::{
        NetworkManagement::IpHelper::{GetUdpStatisticsEx, MIB_UDPSTATS},
        System::Diagnostics::Etw::*,
    },
    core::GUID,
};

const PROVEEDOR: GUID = GUID::from_u128(0x7dd42a49_5329_4832_8dfd_43d979153a88);
static TURNO: Mutex<()> = Mutex::new(());
static CERRANDO: AtomicBool = AtomicBool::new(false);

pub fn finalizar() {
    CERRANDO.store(true, Ordering::Release);
    drop(TURNO.lock());
}

#[derive(Default)]
struct Medidas {
    bytes: BTreeMap<u32, [u64; 4]>,
    parcial: bool,
}

impl Medidas {
    fn sumar(&mut self, evento: u16, pid: u32, tamano: u32) {
        let indice = match evento {
            11 | 27 => 0,
            10 | 26 => 1,
            43 | 59 => 2,
            42 | 58 => 3,
            _ => return,
        };
        if pid == 0 || tamano == 0 {
            return;
        }
        if self.bytes.len() >= 256 && !self.bytes.contains_key(&pid) {
            self.parcial = true;
            return;
        }
        let fila = self.bytes.entry(pid).or_default();
        fila[indice] = fila[indice].saturating_add(u64::from(tamano));
    }
}

unsafe extern "system" fn contar(evento: *mut EVENT_RECORD) {
    // SAFETY: ProcessTrace entrega el evento y su contexto durante esta llamada.
    let Some(e) = (unsafe { evento.as_ref() }) else {
        return;
    };
    let g = e.EventHeader.ProviderId;
    if (g.data1, g.data2, g.data3, g.data4)
        != (
            PROVEEDOR.data1,
            PROVEEDOR.data2,
            PROVEEDOR.data3,
            PROVEEDOR.data4,
        )
        || e.EventHeader.EventDescriptor.Version != 0
        || e.UserDataLength < 8
        || e.UserData.is_null()
        || e.UserContext.is_null()
    {
        return;
    }
    // SAFETY: en estos eventos los primeros 8 bytes son dos UInt32. El contexto
    // vive hasta que ProcessTrace regresa, con un único consumidor síncrono.
    unsafe {
        let p = e.UserData.cast::<u32>();
        let m = &mut *e.UserContext.cast::<Medidas>();
        m.sumar(
            e.EventHeader.EventDescriptor.Id,
            p.read_unaligned(),
            p.add(1).read_unaligned(),
        );
    }
}

#[repr(C)]
struct Propiedades {
    datos: EVENT_TRACE_PROPERTIES,
    nombre: [u16; 128],
}
fn propiedades() -> Propiedades {
    let mut p = Propiedades {
        datos: Default::default(),
        nombre: [0; 128],
    };
    p.datos.Wnode.BufferSize = std::mem::size_of::<Propiedades>() as u32;
    p.datos.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    p.datos.Wnode.ClientContext = 1;
    p.datos.LoggerNameOffset = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() as u32;
    p.datos.LogFileMode = EVENT_TRACE_REAL_TIME_MODE | EVENT_TRACE_NO_PER_PROCESSOR_BUFFERING;
    p.datos.BufferSize = 64;
    p.datos.MinimumBuffers = 4;
    p.datos.MaximumBuffers = 16;
    p.datos.FlushTimer = 1;
    p
}
struct Sesion(CONTROLTRACE_HANDLE);
impl Sesion {
    fn detener(&mut self) -> Result<bool, u32> {
        let mut p = propiedades();
        // SAFETY: solo se detiene la sesión creada por esta instancia.
        let codigo = unsafe {
            ControlTraceW(
                self.0,
                std::ptr::null(),
                &mut p.datos,
                EVENT_TRACE_CONTROL_STOP,
            )
        };
        if codigo != 0 {
            return Err(codigo);
        }
        self.0.Value = 0;
        Ok(p.datos.EventsLost > 0 || p.datos.RealTimeBuffersLost > 0)
    }
}
impl Drop for Sesion {
    fn drop(&mut self) {
        if self.0.Value != 0 {
            let _ = self.detener();
        }
    }
}

fn leer() -> Result<Medidas, u32> {
    let mut p = propiedades();
    let mut h = CONTROLTRACE_HANDLE::default();
    let mut nombre: Vec<u16> = format!("PULZEH-Red-{}", std::process::id())
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: el nombre está terminado en cero y se reserva espacio contiguo para la salida.
    let codigo = unsafe { StartTraceW(&mut h, nombre.as_ptr(), &mut p.datos) };
    if codigo != 0 {
        return Err(codigo);
    }
    let mut sesion = Sesion(h);
    let mut m = Medidas::default();
    let mut config = EVENT_TRACE_LOGFILEW {
        LoggerName: nombre.as_mut_ptr(),
        Context: (&raw mut m).cast(),
        ..Default::default()
    };
    config.Anonymous1.ProcessTraceMode =
        PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
    config.Anonymous2.EventRecordCallback = Some(contar);
    // SAFETY: el proveedor y el contexto permanecen válidos hasta cerrar el consumidor.
    let codigo = unsafe {
        EnableTraceEx2(
            h,
            &PROVEEDOR,
            EVENT_CONTROL_CODE_ENABLE_PROVIDER,
            5,
            0,
            0,
            1000,
            std::ptr::null(),
        )
    };
    if codigo != 0 {
        return Err(codigo);
    }
    let lector = unsafe { OpenTraceW(&mut config) };
    if lector.Value == u64::MAX {
        return Err(std::io::Error::last_os_error().raw_os_error().unwrap_or(1) as u32);
    }
    // El hilo solo usa el identificador numérico de lectura. El productor se
    // cierra antes de esperar al consumidor para drenar los últimos eventos.
    let trabajo = std::thread::Builder::new()
        .spawn(move || unsafe { ProcessTrace(&lector, 1, std::ptr::null(), std::ptr::null()) });
    let Ok(trabajo) = trabajo else {
        unsafe { CloseTrace(lector) };
        return Err(8);
    };
    for _ in 0..50 {
        if CERRANDO.load(Ordering::Acquire) || trabajo.is_finished() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let fin = sesion.detener();
    if fin.is_err() {
        unsafe { CloseTrace(lector) };
    }
    let estado = trabajo.join().unwrap_or(1);
    if fin.is_ok() {
        unsafe { CloseTrace(lector) };
    }
    m.parcial |= fin?;
    if estado != 0 {
        return Err(estado);
    }
    Ok(m)
}

fn datagramas(familia: u32) -> Option<(u32, u32)> {
    let mut stats = MIB_UDPSTATS::default();
    // SAFETY: salida de tamaño fijo. No se modifican contadores ni puertos.
    (unsafe { GetUdpStatisticsEx(&mut stats, familia) } == 0)
        .then_some((stats.dwInDatagrams, stats.dwOutDatagrams))
}
fn procesos() -> BTreeMap<u32, (u64, String)> {
    let mut s = sysinfo::System::new();
    s.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing(),
    );
    s.processes()
        .values()
        .filter(|p| p.start_time() > 0)
        .map(|p| {
            (
                p.pid().as_u32(),
                (p.start_time(), p.name().to_string_lossy().into_owned()),
            )
        })
        .collect()
}
pub fn medir() -> String {
    let Ok(_turno) = TURNO.try_lock() else {
        return "Otra medición está en curso.".into();
    };
    if CERRANDO.load(Ordering::Acquire) {
        return "Medición cancelada.".into();
    }
    let nombres = procesos();
    let antes = [2, 23].map(datagramas);
    let reloj = std::time::Instant::now();
    let resultado = leer();
    if resultado.is_err() {
        while reloj.elapsed() < Duration::from_secs(5) && !CERRANDO.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    let despues = [2, 23].map(datagramas);
    let mut texto = format!(
        "Muestra local · {:.1} s · ↓ recibido · ↑ enviado",
        reloj.elapsed().as_secs_f32()
    );
    for (i, (a, b)) in antes.into_iter().zip(despues).enumerate() {
        if let (Some((x, y)), Some((rx, tx))) = (a, b)
            && rx >= x
            && tx >= y
        {
            texto.push_str(&format!(
                "\nUDP IPv{} del equipo · ↓ {} · ↑ {} datagramas",
                if i == 0 { 4 } else { 6 },
                rx - x,
                tx - y
            ));
        }
    }
    match resultado {
        Err(codigo)=>texto.push_str(&format!("\nWindows no permitió completar la medición ETW (código {codigo}). Sin bytes por aplicación en esta prueba.")),
        Ok(m)=>{
            let actuales=procesos();
            let mut filas=m.bytes.into_iter().collect::<Vec<_>>();
            filas.sort_by_key(|(_,v)|std::cmp::Reverse(v.iter().copied().fold(0_u64,u64::saturating_add)));
            if filas.is_empty(){ texto.push_str("\nNo hubo eventos compatibles durante la muestra."); }
            if m.parcial || filas.len()>20{texto.push_str("\nInforme parcial · hasta 20 procesos por volumen.");}
            for (pid,[a,b,c,d]) in filas.into_iter().take(20){
                let nombre=nombres.get(&pid).filter(|v|Some(*v)==actuales.get(&pid)).map_or("Sin identidad estable",|(_,n)|n);
                texto.push_str(&format!("\n{nombre} · PID {pid} · TCP ↓ {a} ↑ {b} B · UDP ↓ {c} ↑ {d} B"));
            }
        }
    }
    texto
}
#[test]
fn separa_familias_y_sentidos() {
    let mut m = Medidas::default();
    for (id, n) in [
        (10, 8),
        (26, 4),
        (27, 7),
        (11, 3),
        (42, 25),
        (43, 50),
        (58, 1),
        (59, 2),
        (14, 900),
    ] {
        m.sumar(id, 125, n);
    }
    assert_eq!(m.bytes[&125], [10, 12, 52, 26]);
    assert!(datagramas(2).is_some());
}
#[test]
fn comprobacion_local_acotada() {
    let texto = medir();
    assert!(texto.contains("datagramas"));
    println!(
        "Cobertura nativa por proceso disponible: {}",
        !texto.contains("código")
    );
    if let Some(m) = texto.lines().find(|l| l.contains("código")) {
        println!("{m}");
    }
}
