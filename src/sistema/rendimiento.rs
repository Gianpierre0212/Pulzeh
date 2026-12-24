use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, FILETIME, HANDLE},
    System::{Performance::*, Threading::*},
};

fn proceso_valido(proceso: HANDLE, inicio: u64, exigir_no_critico: bool) -> bool {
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
    if !leido || t / 10_000_000 != inicio + 11_644_473_600 {
        return false;
    }
    if exigir_no_critico {
        let mut critico = 1;
        // SAFETY: el handle permite consulta y `critico` es una variable local.
        let consultado = unsafe { IsProcessCritical(proceso, &mut critico) } != 0;
        if !consultado || critico != 0 {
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
    pub fn reducir(pid: u32, inicio: u64, nombre: String) -> Result<Self, String> {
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
            GetPriorityClass(self.proceso) != BELOW_NORMAL_PRIORITY_CLASS
                || SetPriorityClass(self.proceso, NORMAL_PRIORITY_CLASS) != 0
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

/// Vigilancia de GPU en segundo plano. `pausar` evita consultar PDH cuando la
/// ventana está minimizada o la pantalla visible no muestra el motor gráfico.
pub struct VigilanciaGpu {
    pub recibir: std::sync::mpsc::Receiver<Option<f32>>,
    pub pausar: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

pub fn vigilar_gpu() -> VigilanciaGpu {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let pausar = Arc::new(AtomicBool::new(false));
    let bandera = Arc::clone(&pausar);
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
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            if bandera.load(Ordering::Relaxed) {
                // Al reanudar se descarta el intervalo pausado para no mezclar muestras.
                PdhCollectQueryData(consulta.0);
                continue;
            }
            let valor = if PdhCollectQueryData(consulta.0) == 0 {
                leer_motor(contador, &mut memoria)
            } else {
                None
            };
            if tx.send(valor).is_err() {
                break;
            }
        }
    });
    VigilanciaGpu {
        recibir: rx,
        pausar,
    }
}

fn leer_motor(contador: PDH_HCOUNTER, memoria: &mut Vec<u64>) -> Option<f32> {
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
            if let Some((_, id)) = nombre.split_once("_luid_") {
                *motores.entry(id.to_owned()).or_insert(0f64) += valor;
            }
        }
        motores
            .into_values()
            .reduce(f64::max)
            .map(|v| v.min(100.) as f32)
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
