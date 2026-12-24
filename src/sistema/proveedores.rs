//! Consultas locales y explícitas, fuera del muestreo y sin intérprete de comandos.
use windows::{
    Win32::System::{Com::*, Wmi::*},
    core::{BSTR, PCWSTR, VARIANT},
};
struct Sesion;
impl Drop for Sesion {
    fn drop(&mut self) {
        // SAFETY: cada sesión corresponde a una inicialización COM exitosa del mismo hilo.
        unsafe { CoUninitialize() }
    }
}
fn consultar(espacio: &str, consulta: &str, campos: &[&str]) -> Option<Vec<Vec<String>>> {
    // SAFETY: las interfaces se usan en el mismo hilo y se liberan antes de finalizar COM.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
        let _sesion = Sesion;
        let local: IWbemLocator =
            CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
        let vacio = BSTR::new();
        let servicio = local
            .ConnectServer(
                &BSTR::from(espacio),
                &vacio,
                &vacio,
                &vacio,
                128,
                &vacio,
                None,
            )
            .ok()?;
        let cursor = servicio
            .ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from(consulta),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )
            .ok()?;
        let inicio = std::time::Instant::now();
        let mut filas = Vec::new();
        for _ in 0..96 {
            let mut objetos = [None];
            let mut n = 0;
            if inicio.elapsed().as_secs() >= 3
                || cursor.Next(800, &mut objetos, &mut n).is_err()
                || n == 0
            {
                break;
            }
            let objeto = objetos[0].take()?;
            let mut valores = vec![];
            for campo in campos {
                let w: Vec<_> = campo.encode_utf16().chain(Some(0)).collect();
                let mut v = VARIANT::default();
                let valor = if objeto
                    .Get(PCWSTR(w.as_ptr()), 0, &mut v, None, None)
                    .is_ok()
                {
                    BSTR::try_from(&v)
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                valores.push(valor);
            }
            filas.push(valores);
        }
        Some(filas)
    }
}
pub fn termicos() -> Vec<super::sensores::Sensor> {
    let mut salida = vec![];
    for (ns, origen) in [
        (r"ROOT\LibreHardwareMonitor", "LibreHardwareMonitor"),
        (r"ROOT\OpenHardwareMonitor", "OpenHardwareMonitor"),
    ] {
        let Some(filas) = consultar(
            ns,
            "SELECT Name,Identifier,Value FROM Sensor WHERE SensorType='Temperature'",
            &["Name", "Identifier", "Value"],
        ) else {
            continue;
        };
        for fila in filas {
            if let Ok(t) = fila[2].replace(',', ".").parse::<f32>()
                && (-20.0..150.0).contains(&t)
            {
                salida.push(super::sensores::Sensor {
                    origen,
                    nombre: format!("{} · {}", fila[0], fila[1]),
                    valor: format!("{t:.1} °C"),
                });
            }
        }
        if !salida.is_empty() {
            break;
        }
    }
    salida
}
pub fn antivirus() -> String {
    let nombres: Vec<_> = consultar(
        r"ROOT\SecurityCenter2",
        "SELECT displayName FROM AntiVirusProduct",
        &["displayName"],
    )
    .unwrap_or_default()
    .into_iter()
    .filter_map(|f| f.into_iter().next().filter(|v| !v.is_empty()))
    .collect();
    if nombres.is_empty() {
        "No disponible".into()
    } else {
        nombres.join(" · ")
    }
}
