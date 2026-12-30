//! Consulta local del registro de diagnóstico de arranque. Solo lectura.
use std::collections::BTreeMap;
use windows_sys::Win32::System::EventLog::{EVT_HANDLE, EvtClose, EvtNext, EvtQuery, EvtRender};

struct Consulta(EVT_HANDLE);

impl Drop for Consulta {
    fn drop(&mut self) {
        // SAFETY: un propietario por identificador válido devuelto por Windows.
        unsafe {
            EvtClose(self.0);
        }
    }
}

fn valor<'a>(xml: &'a str, clave: &str) -> Option<&'a str> {
    let contenido = xml
        .split_once("<EventData")?
        .1
        .split_once('>')?
        .1
        .split_once("</EventData>")?
        .0;
    contenido.split("<Data ").skip(1).find_map(|trozo| {
        let (atributos, resto) = trozo.split_once('>')?;
        let campo = atributos.trim().strip_prefix("Name=")?;
        let comilla = campo.chars().next()?;
        if !matches!(comilla, '"' | '\'') || campo[1..].split_once(comilla)?.0 != clave {
            return None;
        }
        Some(resto.split_once("</Data>")?.0.trim())
    })
}

fn lectura(xml: &str) -> Option<(String, u32, u32)> {
    let nombre = valor(xml, "Name")?
        .rsplit(['/', '\\'])
        .next()?
        .to_lowercase();
    if !nombre.ends_with(".exe")
        || nombre.len() > 120
        || nombre
            .chars()
            .any(|c| c.is_control() || matches!(c, '<' | '>' | '&'))
    {
        return None;
    }
    let ms: u32 = valor(xml, "TotalTime")?.parse().ok()?;
    let extra: u32 = valor(xml, "DegradationTime")?.parse().ok()?;
    (ms > 0 && extra <= ms).then_some((nombre, ms, extra))
}

pub fn incidencias() -> String {
    fn contar(filtro: &str) -> String {
        let ancho = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        let canal = ancho("System");
        let consulta = ancho(&format!(
            "*[System[({filtro}) and TimeCreated[timediff(@SystemTime) <= 86400000]]]"
        ));
        // SAFETY: los dos búferes UTF-16 permanecen vivos durante la consulta local.
        let h = unsafe { EvtQuery(Default::default(), canal.as_ptr(), consulta.as_ptr(), 0x201) };
        if h == EVT_HANDLE::default() {
            return "sin acceso".into();
        }
        let canal = Consulta(h);
        let mut serie = [EVT_HANDLE::default(); 20];
        let mut cantidad = 0;
        // SAFETY: la matriz tiene capacidad para el número de identificadores solicitado.
        let ok = unsafe {
            EvtNext(
                canal.0,
                serie.len() as u32,
                serie.as_mut_ptr(),
                200,
                0,
                &mut cantidad,
            )
        };
        if ok == 0 {
            return if std::io::Error::last_os_error().raw_os_error() == Some(259) {
                "0".into()
            } else {
                "sin datos".into()
            };
        }
        for e in serie.into_iter().filter(|&v| v != EVT_HANDLE::default()) {
            drop(Consulta(e));
        }
        format!("{cantidad}{}", if cantidad >= 20 { "+" } else { "" })
    }
    format!(
        "Últimas 24 h · errores de sistema visibles {} · fallos de instalación de Windows Update visibles {}",
        contar("Level=1 or Level=2"),
        contar("Provider[@Name='Microsoft-Windows-WindowsUpdateClient'] and EventID=20")
    )
}

pub fn medir() -> String {
    let ancho = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let ruta = ancho("Microsoft-Windows-Diagnostics-Performance/Operational");
    let filtro = ancho(
        "*[System[Provider[@Name='Microsoft-Windows-Diagnostics-Performance'] and (EventID=100 or EventID=101) and TimeCreated[timediff(@SystemTime) <= 2592000000]]]",
    );
    // SAFETY: cadenas UTF-16 terminadas y vivas. Canal local en orden inverso.
    let h = unsafe { EvtQuery(Default::default(), ruta.as_ptr(), filtro.as_ptr(), 0x201) };
    if h == EVT_HANDLE::default() {
        let codigo = std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or_default();
        return match codigo {
            5 => "Windows no permite consultar el registro de rendimiento con los permisos actuales. No se pudo medir la demora de arranque.".into(),
            15007 => "Windows no permite consultar este canal de diagnóstico porque no está disponible.".into(),
            _ => format!("Windows no permite consultar el registro de rendimiento de inicio (código {codigo})."),
        };
    }
    let consulta = Consulta(h);
    let mut datos = BTreeMap::<String, (u32, u32, usize)>::new();
    let mut xml = vec![0u16; 32768];
    let mut parcial = true;
    let inicio = std::time::Instant::now();
    let mut omitidos = 0;
    let mut inicios = Vec::new();
    for _ in 0..128 {
        if inicio.elapsed().as_secs() >= 3 {
            break;
        }
        let mut h = EVT_HANDLE::default();
        let mut n = 0;
        // SAFETY: hay espacio para un identificador. Se cierra antes del siguiente.
        if unsafe { EvtNext(consulta.0, 1, &mut h, 150, 0, &mut n) } == 0 {
            parcial = std::io::Error::last_os_error().raw_os_error() != Some(259);
            break;
        }
        if n != 1 || h == EVT_HANDLE::default() {
            break;
        }
        let evento = Consulta(h);
        let (mut usados, mut campos) = (0, 0);
        // SAFETY: EvtRenderEventXml usa capacidad en bytes y no conserva el búfer.
        let ok = unsafe {
            EvtRender(
                Default::default(),
                evento.0,
                1,
                (xml.len() * 2) as u32,
                xml.as_mut_ptr().cast(),
                &mut usados,
                &mut campos,
            )
        };
        if ok == 0 || usados == 0 || !usados.is_multiple_of(2) || usados as usize / 2 > xml.len() {
            omitidos += 1;
            continue;
        }
        let s = String::from_utf16_lossy(&xml[..usados as usize / 2]);
        if let Some(ms) = duracion_arranque(&s) {
            inicios.push(ms);
        } else if let Some((app, ms, extra)) = lectura(&s) {
            datos.entry(app).or_insert((ms, extra, 0)).2 += 1;
        } else {
            omitidos += 1;
        }
    }
    let mut filas = datos.into_iter().collect::<Vec<_>>();
    filas.sort_by_key(|(_, (_, extra, _))| std::cmp::Reverse(*extra));
    let mut texto = "Diagnósticos de Windows · últimos 30 días · eventos 100 y 101\nSolo episodios de lentitud detectados por Windows. La demora de una aplicación no equivale al ahorro posible del arranque.".to_string();
    if let Some(resumen) = resumir(&inicios) {
        texto.push_str(&resumen);
    }
    if filas.is_empty() {
        texto.push_str("\nSin mediciones compatibles de demora por aplicación.");
    }
    if parcial || omitidos > 0 {
        texto.push_str(&format!(
            "\nLectura parcial · {omitidos} registros sin datos utilizables."
        ));
    }
    for (app, (ms, extra, veces)) in filas.into_iter().take(8) {
        texto.push_str(&format!(
            "\n{app} · {veces} avisos · último caso {ms} ms · demora {extra} ms"
        ));
    }
    texto
}

#[test]
fn interpreta_solo_duraciones_presentes() {
    let s = r#"<EventData><Data Name="Name">C:\Demo\Prueba.exe</Data><Data Name='TotalTime'>987</Data><Data Name='DegradationTime'>124</Data></EventData>"#;
    assert_eq!(lectura(s), Some(("prueba.exe".into(), 987, 124)));
    assert!(lectura(&s.replace("124", "1200")).is_none());
    assert!(lectura(&s.replace("TotalTime", "Otro")).is_none());
    assert!(lectura(&s.replace("987", "-4")).is_none());
    assert!(lectura(&s.replace("Prueba.exe", "datos.txt")).is_none());
}

#[test]
fn consulta_local_devuelve_informe_o_limite_explicito() {
    let informe = medir();
    let disponible = informe.starts_with("Diagnósticos de Windows");
    assert!(disponible || informe.starts_with("Windows no permite consultar"));
    println!(
        "Canal de diagnósticos accesible: {disponible}. Con mediciones compatibles: {}",
        disponible && !informe.contains("Sin mediciones")
    );
}

fn duracion_arranque(xml: &str) -> Option<u32> {
    let ms = valor(xml, "BootTime")?.parse::<u32>().ok()?;
    (ms > 0 && ms < 86_400_000).then_some(ms)
}
fn resumir(serie: &[u32]) -> Option<String> {
    let ultimo = *serie.first()?;
    let mut tiempos = serie.to_vec();
    tiempos.sort_unstable();
    let mediana = (f64::from(tiempos[(tiempos.len() - 1) / 2])
        + f64::from(tiempos[tiempos.len() / 2]))
        / 2000.;
    Some(format!(
        "\n{} arranques medidos · último {:.1} s · mediana {mediana:.1} s · incluye la fase posterior al escritorio",
        serie.len(),
        ultimo as f64 / 1000.
    ))
}

#[test]
fn arranque_global_no_se_confunde_con_demoras() {
    let xml = r#"<EventData Name="BootPerformance"><Data Name="BootTime">65000</Data></EventData>"#;
    assert_eq!(duracion_arranque(xml), Some(65000));
    assert!(lectura(xml).is_none());
    assert!(duracion_arranque(&xml.replace("65000", "0")).is_none());
    assert!(
        resumir(&[65000, 30000, 40000, 90000])
            .unwrap()
            .contains("52.5 s")
    );
    assert!(resumir(&[]).is_none());
}
