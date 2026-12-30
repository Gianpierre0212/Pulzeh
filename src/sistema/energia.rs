//! Alimentación y batería con APIs nativas.
//!
//! La batería solo se consulta y se muestra cuando Windows confirma que el
//! equipo es un portátil (`BatteryPresent`). En equipos de escritorio el
//! módulo no realiza ninguna lectura periódica de energía.
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
    CM_Get_Device_Interface_ListW,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Power::{
    BATTERY_INFORMATION, BATTERY_QUERY_INFORMATION, BATTERY_UNKNOWN_CAPACITY, BatteryInformation,
    CallNtPowerInformation, GUID_DEVICE_BATTERY, GetSystemPowerStatus,
    IOCTL_BATTERY_QUERY_INFORMATION, IOCTL_BATTERY_QUERY_TAG, SYSTEM_BATTERY_STATE,
    SYSTEM_POWER_STATUS, SystemBatteryState,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Bateria {
    pub conectado: bool,
    pub porcentaje: Option<u8>,
    pub cargando: bool,
    pub descargando: bool,
    pub tiempo_restante_min: Option<u32>,
    pub capacidad_max_mwh: Option<u32>,
    pub capacidad_restante_mwh: Option<u32>,
    /// Capacidad de diseño y ciclos que expone el firmware de la batería.
    pub capacidad_diseno_mwh: Option<u32>,
    pub ciclos: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct InfoBateria {
    diseno_mwh: Option<u32>,
    llena_mwh: Option<u32>,
    ciclos: Option<u32>,
}

fn capacidad_valida(valor: u32) -> Option<u32> {
    (valor > 0 && valor != BATTERY_UNKNOWN_CAPACITY).then_some(valor)
}

fn interfaces_bateria() -> Vec<Vec<u16>> {
    // SAFETY: primero se consulta el tamaño requerido y después se rellena un
    // búfer de ese tamaño con las rutas UTF-16 de las interfaces de batería.
    unsafe {
        let mut largo = 0u32;
        let estado = CM_Get_Device_Interface_List_SizeW(
            &mut largo,
            &GUID_DEVICE_BATTERY,
            null(),
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        );
        if estado != 0 || largo == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u16; largo as usize];
        let estado = CM_Get_Device_Interface_ListW(
            &GUID_DEVICE_BATTERY,
            null(),
            buffer.as_mut_ptr(),
            largo,
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        );
        if estado != 0 {
            return Vec::new();
        }
        buffer
            .split(|&c| c == 0)
            .filter(|ruta| !ruta.is_empty())
            .map(|ruta| {
                let mut terminada = ruta.to_vec();
                terminada.push(0);
                terminada
            })
            .collect()
    }
}

fn leer_info_bateria() -> Option<InfoBateria> {
    for ruta in interfaces_bateria() {
        // SAFETY: las rutas están terminadas en cero; el handle se valida y se
        // cierra en todas las salidas. Los IOCTL usan estructuras locales del
        // tamaño exacto y búferes de salida válidos.
        unsafe {
            let mut handle = CreateFileW(
                ruta.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            );
            if handle == INVALID_HANDLE_VALUE || handle.is_null() {
                handle = CreateFileW(
                    ruta.as_ptr(),
                    GENERIC_READ,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    null(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL,
                    null_mut(),
                );
            }
            if handle == INVALID_HANDLE_VALUE || handle.is_null() {
                continue;
            }
            let mut tag = 0u32;
            let mut devueltos = 0u32;
            let espera = 0u32;
            let tag_ok = DeviceIoControl(
                handle,
                IOCTL_BATTERY_QUERY_TAG,
                (&espera as *const u32).cast::<c_void>(),
                size_of::<u32>() as u32,
                (&mut tag as *mut u32).cast::<c_void>(),
                size_of::<u32>() as u32,
                &mut devueltos,
                null_mut(),
            ) != 0;
            let mut info = BATTERY_INFORMATION::default();
            let consulta = BATTERY_QUERY_INFORMATION {
                BatteryTag: tag,
                InformationLevel: BatteryInformation,
                AtRate: 0,
            };
            let info_ok = tag_ok
                && DeviceIoControl(
                    handle,
                    IOCTL_BATTERY_QUERY_INFORMATION,
                    (&consulta as *const BATTERY_QUERY_INFORMATION).cast::<c_void>(),
                    size_of::<BATTERY_QUERY_INFORMATION>() as u32,
                    (&mut info as *mut BATTERY_INFORMATION).cast::<c_void>(),
                    size_of::<BATTERY_INFORMATION>() as u32,
                    &mut devueltos,
                    null_mut(),
                ) != 0;
            CloseHandle(handle);
            if info_ok {
                return Some(InfoBateria {
                    diseno_mwh: capacidad_valida(info.DesignedCapacity),
                    llena_mwh: capacidad_valida(info.FullChargedCapacity),
                    ciclos: (info.CycleCount > 0).then_some(info.CycleCount),
                });
            }
        }
    }
    None
}

fn estado_sistema() -> Option<SYSTEM_BATTERY_STATE> {
    let mut estado = SYSTEM_BATTERY_STATE::default();
    // SAFETY: el búfer apunta a una estructura local del tamaño exacto que
    // Windows espera para SystemBatteryState y no se comparte entre hilos.
    let resultado = unsafe {
        CallNtPowerInformation(
            SystemBatteryState,
            null_mut(),
            0,
            (&mut estado as *mut SYSTEM_BATTERY_STATE).cast(),
            size_of::<SYSTEM_BATTERY_STATE>() as u32,
        )
    };
    (resultado == 0).then_some(estado)
}

/// Indica si el equipo tiene batería (portátil). Se calcula una sola vez.
pub fn es_portatil() -> bool {
    static PORTATIL: OnceLock<bool> = OnceLock::new();
    *PORTATIL.get_or_init(|| estado_sistema().is_some_and(|e| e.BatteryPresent))
}

fn capacidad_real(valor: u32) -> Option<u32> {
    // El bit 30 indica una capacidad relativa, no expresada en mWh.
    let relativa = windows_sys::Win32::System::Power::BATTERY_CAPACITY_RELATIVE;
    (valor > 0 && valor & relativa == 0).then_some(valor)
}

/// Estado de la batería. Devuelve `None` en equipos de escritorio o si
/// Windows no confirma la presencia de batería.
pub fn bateria() -> Option<Bateria> {
    if !es_portatil() {
        return None;
    }
    let estado = estado_sistema()?;
    let mut energia = SYSTEM_POWER_STATUS::default();
    // SAFETY: `energia` es una estructura local válida del tipo exacto que
    // exige GetSystemPowerStatus; Windows solo escribe en ella.
    let ok = unsafe { GetSystemPowerStatus(&mut energia) } != 0;
    let porcentaje = ok
        .then_some(energia.BatteryLifePercent)
        .filter(|v| *v <= 100);
    let tiempo_restante_min = ok
        .then_some(energia.BatteryLifeTime)
        .filter(|v| *v != u32::MAX && *v > 0)
        .map(|v| v / 60);
    // El número de ciclos y la capacidad de diseño no cambian cada cinco segundos.
    static CACHE: std::sync::Mutex<Option<(std::time::Instant, InfoBateria)>> =
        std::sync::Mutex::new(None);
    let info = if let Ok(mut cache) = CACHE.lock() {
        if cache.is_none_or(|(t, _)| t.elapsed().as_secs() >= 300) {
            *cache = Some((
                std::time::Instant::now(),
                leer_info_bateria().unwrap_or_default(),
            ));
        }
        cache.map(|(_, info)| info).unwrap_or_default()
    } else {
        InfoBateria::default()
    };
    Some(Bateria {
        conectado: estado.AcOnLine,
        porcentaje,
        cargando: estado.Charging,
        descargando: estado.Discharging,
        tiempo_restante_min,
        capacidad_max_mwh: capacidad_real(estado.MaxCapacity).or(info.llena_mwh),
        capacidad_restante_mwh: capacidad_real(estado.RemainingCapacity),
        capacidad_diseno_mwh: info.diseno_mwh,
        ciclos: info.ciclos,
    })
}

fn formato_duracion(minutos: u32) -> String {
    let horas = minutos / 60;
    let resto = minutos % 60;
    if horas > 0 {
        format!("{horas} h {resto:02} min")
    } else {
        format!("{resto} min")
    }
}

impl Bateria {
    pub fn resumen(&self) -> String {
        let fuente = if self.conectado {
            "Conectado a la red"
        } else {
            "Con batería"
        };
        let mut texto = fuente.to_owned();
        if let Some(p) = self.porcentaje {
            texto.push_str(&format!(" · Batería {p}%"));
        } else {
            texto.push_str(" · Batería sin porcentaje");
        }
        if self.cargando {
            texto.push_str(" · Cargando");
        } else if self.descargando {
            texto.push_str(" · Descargando");
        }
        if let Some(min) = self.tiempo_restante_min {
            texto.push_str(&format!(" · Quedan {}", formato_duracion(min)));
        }
        texto
    }

    pub fn detalle_capacidad(&self) -> String {
        let mut texto = match (self.capacidad_restante_mwh, self.capacidad_max_mwh) {
            (Some(restante), Some(maxima)) if maxima > 0 => {
                let uso = (restante as f64 / maxima as f64 * 100.).clamp(0., 100.);
                format!(
                    "Carga {:.1} Wh de {:.1} Wh · {:.0}% de la capacidad máxima",
                    restante as f64 / 1000.,
                    maxima as f64 / 1000.,
                    uso
                )
            }
            (_, Some(maxima)) => format!("Capacidad máxima {:.1} Wh", maxima as f64 / 1000.),
            _ => "Capacidad en mWh no disponible".into(),
        };
        if let Some(diseno) = self.capacidad_diseno_mwh {
            texto.push_str(&format!(" · Diseño {:.1} Wh", diseno as f64 / 1000.));
            if let Some(maxima) = self.capacidad_max_mwh.filter(|m| *m > 0) {
                let salud = (maxima as f64 / diseno as f64 * 100.).clamp(0., 100.);
                texto.push_str(&format!(
                    " · Salud estimada por capacidad {salud:.0}% (Windows puede limitar la carga máxima)"
                ));
            }
        } else {
            texto.push_str(" · Diseño y desgaste no disponibles por API nativa");
        }
        if let Some(ciclos) = self.ciclos {
            texto.push_str(&format!(" · {ciclos} ciclos"));
        }
        texto
    }
}

const CLAVE_PLAN: &str = r"Software\Pulzeh\Cambios";
fn ancho_plan(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}
fn validar_respaldo(valor: &str, actual: &str) -> Option<String> {
    let (anterior, destino) = valor.split_once('|')?;
    let guid = |s: &str| {
        s.len() == 36
            && s.bytes().enumerate().all(|(i, b)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    b == b'-'
                } else {
                    b.is_ascii_hexdigit()
                }
            })
    };
    (guid(anterior) && guid(destino) && destino == actual && anterior != destino)
        .then(|| anterior.to_owned())
}
pub(super) fn anterior(actual: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    let mut buf = [0u16; 74];
    let mut n = std::mem::size_of_val(&buf) as u32;
    // SAFETY: se limita la lectura a un par de GUID UTF-16 terminado en cero.
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            ancho_plan(CLAVE_PLAN).as_ptr(),
            ancho_plan("Energia").as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut n,
        )
    };
    if r != 0 || n != 148 || buf[73] != 0 {
        return None;
    }
    validar_respaldo(&String::from_utf16(&buf[..73]).ok()?, actual)
}
pub(super) fn respaldar(inicio: &str, destino: &str) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};
    let datos = ancho_plan(&format!("{inicio}|{destino}"));
    if datos.len() != 74 {
        return Err("Identificador inválido".into());
    }
    // SAFETY: se guarda un único valor de usuario con el número de bytes de su búfer.
    let r = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            ancho_plan(CLAVE_PLAN).as_ptr(),
            ancho_plan("Energia").as_ptr(),
            REG_SZ,
            datos.as_ptr().cast(),
            (datos.len() * 2) as u32,
        )
    };
    if r != 0 || anterior(destino).as_deref() != Some(inicio) {
        return Err("No se pudo verificar el respaldo. Se conserva el plan actual.".into());
    }
    Ok(())
}

#[test]
fn deshacer_respeta_cambios_externos() {
    let a = "381b4222-f694-41f0-9685-ff5bb260df2e";
    let b = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
    let par = format!("{a}|{b}");
    assert_eq!(validar_respaldo(&par, b).as_deref(), Some(a));
    assert!(validar_respaldo(&par, a).is_none());
    assert!(validar_respaldo(&format!("otro|{b}"), b).is_none());
    assert!(validar_respaldo("", b).is_none());
}

pub fn suspension() -> String {
    use windows_sys::Win32::System::Power::{GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES};
    let mut c = SYSTEM_POWER_CAPABILITIES::default();
    // SAFETY: la API recibe una estructura local de salida con el tamaño de Windows.
    if !unsafe { GetPwrCapabilities(&mut c) } {
        return "Windows no facilitó las capacidades de energía.".into();
    }
    let estado = |v| if v { "sí" } else { "no" };
    format!(
        "Capacidades del equipo · Modern Standby {} · suspensión S3 {} · hibernación S4 {} · archivo de hibernación presente {}",
        estado(c.AoAc),
        estado(c.SystemS3),
        estado(c.SystemS4),
        estado(c.HiberFilePresent)
    )
}

pub(super) fn identificador(g: &windows_sys::core::GUID) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        g.data1,
        g.data2,
        g.data3,
        u16::from_be_bytes([g.data4[0], g.data4[1]]),
        u64::from_be_bytes(g.data4) & 0xffff_ffff_ffff
    )
}

pub(super) fn activo() -> Result<String, String> {
    use windows_sys::Win32::{Foundation::LocalFree, System::Power::PowerGetActiveScheme};
    let mut ptr = null_mut();
    // SAFETY: Windows escribe un puntero de salida válido en caso de éxito.
    let estado = unsafe { PowerGetActiveScheme(null_mut(), &mut ptr) };
    if estado != 0 || ptr.is_null() {
        return Err(format!("No se pudo leer el plan activo ({estado})."));
    }
    // SAFETY: copiamos el GUID y liberamos una sola vez la memoria de PowerGetActiveScheme.
    let guid = unsafe {
        let valor = *ptr;
        LocalFree(ptr.cast());
        valor
    };
    Ok(identificador(&guid))
}

pub(super) fn enumerar() -> Result<Vec<(windows_sys::core::GUID, String)>, String> {
    use windows_sys::{
        Win32::{
            Foundation::ERROR_NO_MORE_ITEMS,
            System::Power::{ACCESS_SCHEME, PowerEnumerate, PowerReadFriendlyName},
        },
        core::GUID,
    };
    let mut lista = Vec::new();
    for indice in 0..128 {
        let mut guid = GUID::from_u128(0);
        let mut tam = size_of::<GUID>() as u32;
        // SAFETY: se proporciona un GUID alineado con su tamaño exacto en bytes.
        let estado = unsafe {
            PowerEnumerate(
                null_mut(),
                null(),
                null(),
                ACCESS_SCHEME,
                indice,
                (&mut guid as *mut GUID).cast(),
                &mut tam,
            )
        };
        if estado == ERROR_NO_MORE_ITEMS {
            return Ok(lista);
        }
        if estado != 0 || tam as usize != size_of::<GUID>() {
            return Err(format!("No se pudieron listar los planes ({estado})."));
        }
        let mut texto = [0u16; 256];
        let mut bytes = (texto.len() * 2) as u32;
        // SAFETY: el búfer UTF-16 vive durante la llamada y bytes indica su capacidad.
        let codigo = unsafe {
            PowerReadFriendlyName(
                null_mut(),
                &guid,
                null(),
                null(),
                texto.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        let nombre = if codigo == 0 && bytes > 2 && bytes <= 512 && bytes.is_multiple_of(2) {
            String::from_utf16_lossy(&texto[..bytes as usize / 2])
                .trim_end_matches(char::from(0))
                .to_owned()
        } else {
            identificador(&guid)
        };
        lista.push((guid, nombre));
    }
    Err("Demasiados planes para verificar la selección.".into())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn coherencia_portatil_y_bateria() {
        if es_portatil() {
            let b = bateria().expect("un portátil debe exponer estado de batería");
            assert!(b.conectado || b.descargando || b.cargando);
            if let Some(p) = b.porcentaje {
                assert!(p <= 100);
            }
        } else {
            assert!(bateria().is_none());
        }
    }

    #[test]
    fn duracion_legible() {
        assert_eq!(formato_duracion(45), "45 min");
        assert_eq!(formato_duracion(125), "2 h 05 min");
    }

    #[test]
    fn capacidad_relativa_se_descarta() {
        assert_eq!(capacidad_real(0), None);
        use windows_sys::Win32::System::Power::BATTERY_CAPACITY_RELATIVE;
        assert_eq!(capacidad_real(BATTERY_CAPACITY_RELATIVE | 10), None);
        assert_eq!(capacidad_real(50_000), Some(50_000));
        assert_eq!(capacidad_valida(0), None);
        assert_eq!(capacidad_valida(BATTERY_UNKNOWN_CAPACITY), None);
        assert_eq!(capacidad_valida(45_000), Some(45_000));
    }

    #[test]
    fn detalle_incluye_diseno_y_ciclos_si_existen() {
        let b = Bateria {
            conectado: true,
            porcentaje: Some(80),
            cargando: false,
            descargando: false,
            tiempo_restante_min: None,
            capacidad_max_mwh: Some(45_000),
            capacidad_restante_mwh: Some(36_000),
            capacidad_diseno_mwh: Some(50_000),
            ciclos: Some(120),
        };
        let texto = b.detalle_capacidad();
        assert!(texto.contains("Diseño 50.0 Wh"));
        assert!(texto.contains("Salud estimada por capacidad 90%"));
        assert!(texto.contains("120 ciclos"));
        let sin = Bateria {
            capacidad_diseno_mwh: None,
            ciclos: None,
            ..b
        };
        assert!(sin.detalle_capacidad().contains("no disponibles"));
    }
}
