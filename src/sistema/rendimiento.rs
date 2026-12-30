use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, FILETIME, HANDLE},
    System::{Performance::*, Threading::*},
};

// Verificamos la ruta del mismo proceso que se va a cambiar, sin confiar en la fila de la interfaz.
pub(super) fn ruta_permitida(proceso: HANDLE) -> bool {
    let mut ruta = [0u16; 1024];
    let mut longitud = ruta.len() as u32;
    // SAFETY: el identificador sigue abierto y el tamaño de salida coincide con el búfer.
    if unsafe { QueryFullProcessImageNameW(proceso, 0, ruta.as_mut_ptr(), &mut longitud) } == 0 {
        return false;
    }
    String::from_utf16(&ruta[..longitud as usize]).is_ok_and(|r| super::inicio::permitida("", &r))
}

pub(super) fn proceso_valido(proceso: HANDLE, inicio: u64, exigir_no_critico: bool) -> bool {
    let mut creacion = FILETIME::default();
    let mut salida = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut usuario = FILETIME::default();
    // SAFETY: `proceso` es un handle válido abierto por el llamador.
    let leido = unsafe {
        GetProcessTimes(
            proceso,
            &mut creacion,
            &mut salida,
            &mut kernel,
            &mut usuario,
        )
    } != 0;
    let t = ((creacion.dwHighDateTime as u64) << 32) | creacion.dwLowDateTime as u64;
    if !leido || (t / 10_000_000).checked_sub(11_644_473_600) != Some(inicio) {
        return false;
    }
    if exigir_no_critico {
        let mut critico = 1;
        // SAFETY: el handle permite consulta y `critico` es una variable local.
        let consultado = unsafe { IsProcessCritical(proceso, &mut critico) } != 0;
        if !consultado || critico != 0 || !ruta_permitida(proceso) {
            return false;
        }
    }
    true
}

/// Mantener el identificador abierto evita restaurar la prioridad de otro proceso que reutilice el PID.
pub struct Prioridad {
    proceso: HANDLE,
    pub pid: u32,
    pub nombre: String,
}

impl Prioridad {
    pub fn finalizada(&self) -> bool {
        // El identificador sigue abierto mientras exista la instancia.
        let mut codigo = 0;
        unsafe { GetExitCodeProcess(self.proceso, &mut codigo) != 0 && codigo != 259 }
    }

    pub fn reducir(pid: u32, inicio: u64, nombre: String) -> Result<Self, String> {
        if !super::mantenimiento::minimizadas().contains(&pid) {
            return Err("Minimiza primero la aplicación.".into());
        }
        if pid <= 4 || pid == std::process::id() || !super::mantenimiento::misma_sesion(pid) {
            return Err("Selecciona otra aplicación de tu sesión".into());
        }
        // Abrimos solo con permisos de consulta y ajuste de prioridad.
        // SAFETY: los identificadores y estructuras locales se pasan con su
        // tamaño y tipo correctos; el handle se cierra en todas las ramas o en Drop.
        unsafe {
            let proceso = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_INFORMATION, 0, pid);
            if proceso.is_null() {
                return Err("Windows no permite ajustar este proceso".into());
            }
            if !proceso_valido(proceso, inicio, true)
                || GetPriorityClass(proceso) != NORMAL_PRIORITY_CLASS
                || SetPriorityClass(proceso, BELOW_NORMAL_PRIORITY_CLASS) == 0
            {
                CloseHandle(proceso);
                return Err("Solo se pueden ajustar procesos vigentes con prioridad normal y permisos suficientes".into());
            }
            Ok(Self {
                proceso,
                pid,
                nombre,
            })
        }
    }
    pub fn restaurar(&self) -> bool {
        // SAFETY: `self.proceso` se mantiene abierto mientras vive `Prioridad`.
        unsafe {
            match GetPriorityClass(self.proceso) {
                0 => false,
                BELOW_NORMAL_PRIORITY_CLASS => {
                    SetPriorityClass(self.proceso, NORMAL_PRIORITY_CLASS) != 0
                        && GetPriorityClass(self.proceso) == NORMAL_PRIORITY_CLASS
                }
                _ => true,
            }
        }
    }
}
impl Drop for Prioridad {
    fn drop(&mut self) {
        self.restaurar();
        // SAFETY: el handle se abrió en `reducir` y solo se cierra aquí una vez.
        unsafe {
            CloseHandle(self.proceso);
        }
    }
}

/// Modo de eficiencia (EcoQoS): reduce la velocidad de ejecución del proceso
/// sin bajarlo de prioridad. Se restaura el estado anterior al desactivarlo o
/// al cerrar PULZEH.
pub struct Eficiencia {
    proceso: HANDLE,
    pub pid: u32,
    pub nombre: String,
    anterior: PROCESS_POWER_THROTTLING_STATE,
}

impl Eficiencia {
    pub fn minimizada(pid: u32, inicio: u64, nombre: String) -> Result<Self, String> {
        if !super::mantenimiento::minimizadas().contains(&pid) {
            return Err("La aplicación ya no está minimizada. No se hicieron cambios.".into());
        }
        Self::activar(pid, inicio, nombre)
    }
    pub fn finalizada(&self) -> bool {
        // El identificador sigue abierto mientras exista la instancia.
        let mut codigo = 0;
        unsafe { GetExitCodeProcess(self.proceso, &mut codigo) != 0 && codigo != 259 }
    }

    pub fn activar(pid: u32, inicio: u64, nombre: String) -> Result<Self, String> {
        if pid <= 4 || pid == std::process::id() || !super::mantenimiento::misma_sesion(pid) {
            return Err("Selecciona otra aplicación de tu sesión".into());
        }
        // SAFETY: se valida el proceso y se consulta su estado antes de cambiarlo;
        // el handle se cierra en todas las salidas de error y en Drop.
        unsafe {
            let proceso = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_INFORMATION,
                0,
                pid,
            );
            if proceso.is_null() {
                return Err("Windows no permite ajustar este proceso".into());
            }
            if !proceso_valido(proceso, inicio, true) {
                CloseHandle(proceso);
                return Err("El proceso cambió o es crítico para el sistema".into());
            }
            let mut previo = PROCESS_POWER_THROTTLING_STATE {
                Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
                ControlMask: 0,
                StateMask: 0,
            };
            let consultado = GetProcessInformation(
                proceso,
                ProcessPowerThrottling,
                (&mut previo as *mut PROCESS_POWER_THROTTLING_STATE).cast::<c_void>(),
                size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            ) != 0;
            if !consultado {
                CloseHandle(proceso);
                return Err("No se puede preservar el estado energético original".into());
            }
            if previo.StateMask & previo.ControlMask & PROCESS_POWER_THROTTLING_EXECUTION_SPEED != 0
            {
                CloseHandle(proceso);
                return Err("La aplicación ya utiliza EcoQoS.".into());
            }
            let estado = PROCESS_POWER_THROTTLING_STATE {
                Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
                ControlMask: previo.ControlMask | PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
                StateMask: previo.StateMask | PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            };
            if SetProcessInformation(
                proceso,
                ProcessPowerThrottling,
                (&estado as *const PROCESS_POWER_THROTTLING_STATE).cast::<c_void>(),
                size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            ) == 0
            {
                CloseHandle(proceso);
                return Err(
                    "Windows no permitió activar el modo eficiencia en este proceso".into(),
                );
            }
            Ok(Self {
                proceso,
                pid,
                nombre,
                anterior: previo,
            })
        }
    }

    pub fn restaurar(&self) -> bool {
        let estado = self.anterior;
        // SAFETY: el handle pertenece a este proceso y se mantiene abierto.
        unsafe {
            let mut actual = estado;
            if GetProcessInformation(
                self.proceso,
                ProcessPowerThrottling,
                (&mut actual as *mut PROCESS_POWER_THROTTLING_STATE).cast(),
                size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            ) == 0
            {
                return false;
            }
            let bit = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
            // Conserva los cambios posteriores de otras aplicaciones y de Windows.
            if actual.ControlMask & actual.StateMask & bit == 0 {
                return true;
            }
            let estado = PROCESS_POWER_THROTTLING_STATE {
                Version: actual.Version,
                ControlMask: (actual.ControlMask & !bit) | (estado.ControlMask & bit),
                StateMask: (actual.StateMask & !bit) | (estado.StateMask & bit),
            };
            SetProcessInformation(
                self.proceso,
                ProcessPowerThrottling,
                (&estado as *const PROCESS_POWER_THROTTLING_STATE).cast::<c_void>(),
                size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            ) != 0
                && {
                    let mut lectura = PROCESS_POWER_THROTTLING_STATE {
                        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
                        ControlMask: 0,
                        StateMask: 0,
                    };
                    GetProcessInformation(
                        self.proceso,
                        ProcessPowerThrottling,
                        (&mut lectura as *mut PROCESS_POWER_THROTTLING_STATE).cast(),
                        size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
                    ) != 0
                        && lectura.ControlMask == estado.ControlMask
                        && ((lectura.StateMask ^ estado.StateMask) & estado.ControlMask) == 0
                }
        }
    }
}

impl Drop for Eficiencia {
    fn drop(&mut self) {
        self.restaurar();
        // SAFETY: el handle se abrió en `activar` y solo se cierra aquí.
        unsafe {
            CloseHandle(self.proceso);
        }
    }
}

/// Solicita el cierre de una ventana normal sin terminar el proceso.
pub fn solicitar_cierre(pid: u32, inicio: u64) -> Result<String, String> {
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM},
        UI::WindowsAndMessaging::*,
    };
    struct Objetivo {
        pid: u32,
        enviado: bool,
    }
    unsafe extern "system" fn ventana(hwnd: HWND, dato: LPARAM) -> i32 {
        // SAFETY: EnumWindows invoca este callback de forma síncrona sobre el objetivo vivo.
        unsafe {
            let o = &mut *(dato as *mut Objetivo);
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == o.pid
                && IsWindowVisible(hwnd) != 0
                && GetWindow(hwnd, GW_OWNER).is_null()
                && GetWindowTextLengthW(hwnd) > 0
            {
                o.enviado = PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0;
                return 0;
            }
        }
        1
    }
    if !super::mantenimiento::misma_sesion(pid) {
        return Err("Selecciona otra aplicación de tu sesión".into());
    }
    let mut objetivo = Objetivo {
        pid,
        enviado: false,
    };
    // SAFETY: mantenemos el handle abierto mientras se verifica y se enumera. Solo se envía WM_CLOSE.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return Err("Windows denegó la consulta".into());
        }
        if proceso_valido(h, inicio, true) {
            EnumWindows(Some(ventana), (&raw mut objetivo) as isize);
        }
        CloseHandle(h);
    }
    if objetivo.enviado {
        Ok(format!(
            "Solicitud enviada al PID {pid}. La aplicación puede pedir confirmación."
        ))
    } else {
        Err("Proceso protegido, modificado o sin ventana disponible".into())
    }
}

/// Windows registra una instancia por proceso y motor. Sumamos por motor físico.
struct Consulta(PDH_HQUERY);
impl Drop for Consulta {
    fn drop(&mut self) {
        // SAFETY: la consulta se creó con PdhOpenQueryW y pertenece a esta estructura.
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}

/// Datos de GPU. El monitor se libera cuando deja de verse su indicador.
#[derive(Default)]
pub struct LecturaGpu {
    pub maximo: Option<f32>,
    pub por_pid: std::collections::HashMap<u32, f32>,
}
pub struct VigilanciaGpu {
    pub recibir: std::sync::mpsc::Receiver<Option<LecturaGpu>>,
    detener: std::sync::mpsc::Sender<()>,
}

impl Drop for VigilanciaGpu {
    fn drop(&mut self) {
        let _ = self.detener.send(());
    }
}
pub fn vigilar_gpu() -> VigilanciaGpu {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let (detener, fin) = std::sync::mpsc::channel();
    // SAFETY: todas las llamadas PDH usan handles devueltos por la API, punteros
    // locales válidos y cadenas UTF-16 terminadas en cero; `Consulta` los libera.
    std::thread::spawn(move || unsafe {
        let mut q = null_mut();
        if PdhOpenQueryW(null(), 0, &mut q) != 0 {
            return;
        }
        let consulta = Consulta(q);
        let mut contador = null_mut();
        let ruta: Vec<u16> = r"\GPU Engine(*)\Utilization Percentage"
            .encode_utf16()
            .chain([0])
            .collect();
        if PdhAddEnglishCounterW(consulta.0, ruta.as_ptr(), 0, &mut contador) != 0 {
            return;
        }
        PdhCollectQueryData(consulta.0);
        let mut memoria = Vec::<u64>::new();
        while matches!(
            fin.recv_timeout(std::time::Duration::from_secs(1)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ) {
            let valor = if PdhCollectQueryData(consulta.0) == 0 {
                leer_motor(contador, &mut memoria)
            } else {
                None
            };
            if matches!(
                tx.try_send(valor),
                Err(std::sync::mpsc::TrySendError::Disconnected(_))
            ) {
                break;
            }
        }
    });
    VigilanciaGpu {
        recibir: rx,
        detener,
    }
}

fn leer_motor(contador: PDH_HCOUNTER, memoria: &mut Vec<u64>) -> Option<LecturaGpu> {
    let (mut bytes, mut cantidad) = (0, 0);
    // SAFETY: PDH escribe registros y cadenas en un único bloque alineado en
    // `memoria`, cuyo tamaño se consultó antes con PDH_MORE_DATA y se respeta.
    unsafe {
        if PdhGetFormattedCounterArrayW(
            contador,
            PDH_FMT_DOUBLE,
            &mut bytes,
            &mut cantidad,
            null_mut(),
        ) != PDH_MORE_DATA
            || bytes > 16_777_216
        {
            return None;
        }
        memoria.resize((bytes as usize).div_ceil(8), 0);
        let puntero = memoria.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        if PdhGetFormattedCounterArrayW(
            contador,
            PDH_FMT_DOUBLE,
            &mut bytes,
            &mut cantidad,
            puntero,
        ) != 0
        {
            return None;
        }
        let mut motores = std::collections::HashMap::new();
        let mut lectura = LecturaGpu::default();
        for fila in std::slice::from_raw_parts(puntero, cantidad as usize) {
            if fila.FmtValue.CStatus > 1 || fila.szName.is_null() {
                continue;
            }
            let valor = fila.FmtValue.Anonymous.doubleValue;
            if !valor.is_finite() || valor < 0. {
                continue;
            }
            let mut largo = 0;
            while *fila.szName.add(largo) != 0 {
                largo += 1;
            }
            let nombre = String::from_utf16_lossy(std::slice::from_raw_parts(fila.szName, largo));
            if let Some((prefijo, id)) = nombre.split_once("_luid_") {
                if let Some(pid) = prefijo
                    .strip_prefix("pid_")
                    .and_then(|n| n.parse::<u32>().ok())
                {
                    let v = lectura.por_pid.entry(pid).or_default();
                    *v = v.max(valor.min(100.) as f32);
                }
                *motores.entry(id.to_owned()).or_insert(0f64) += valor;
            }
        }
        lectura.maximo = motores
            .into_values()
            .reduce(f64::max)
            .map(|v| v.min(100.) as f32);
        Some(lectura)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn no_ajusta_el_propio_proceso_ni_pids_del_sistema() {
        let propio = std::process::id();
        assert!(Prioridad::reducir(propio, 0, "PULZEH".into()).is_err());
        assert!(Eficiencia::activar(propio, 0, "PULZEH".into()).is_err());
        assert!(Eficiencia::activar(4, 0, "Sistema".into()).is_err());
    }

    #[test]
    fn no_activa_eficiencia_si_cambio_el_instante_de_inicio() {
        let propio = std::process::id();
        assert!(Eficiencia::activar(propio, 123, "PULZEH".into()).is_err());
    }
}
