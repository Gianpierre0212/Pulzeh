//! SMBIOS de Windows. Se omiten números de serie y UUID.
use windows_sys::Win32::System::SystemInformation::{GetSystemFirmwareTable, RSMB};
pub fn leer() -> Vec<(String, String)> {
    // SAFETY: Windows informa el tamaño y después recibe un búfer de esa longitud.
    let n = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
    if !(8..=4_194_304).contains(&n) {
        return vec![];
    }
    let mut bytes = vec![0; n as usize];
    // SAFETY: se descartan tablas truncadas y tamaños cambiantes.
    if unsafe { GetSystemFirmwareTable(RSMB, 0, bytes.as_mut_ptr(), n) } != n {
        return vec![];
    }
    analizar(&bytes[8..])
}
fn analizar(mut datos: &[u8]) -> Vec<(String, String)> {
    let mut filas = vec![];
    while datos.len() >= 4 && filas.len() < 128 {
        let tipo = datos[0];
        let largo = datos[1] as usize;
        if tipo == 127 || largo < 4 || largo > datos.len() {
            break;
        }
        let Some(fin) = datos[largo..].windows(2).position(|w| w == [0, 0]) else {
            break;
        };
        let f = &datos[..largo];
        let cadenas = &datos[largo..largo + fin];
        let texto = |i: usize| {
            let indice = f.get(i).copied().unwrap_or(0);
            if indice == 0 {
                return String::new();
            }
            cadenas
                .split(|b| *b == 0)
                .nth(indice as usize - 1)
                .map(|b| {
                    String::from_utf8_lossy(&b[..b.len().min(128)])
                        .trim()
                        .to_owned()
                })
                .unwrap_or_default()
        };
        let entero = |i: usize| {
            f.get(i..i + 2)
                .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
        };
        match tipo {
            0 => filas.push((
                "BIOS".into(),
                format!("{}  {}  {}", texto(4), texto(5), texto(8)),
            )),
            2 => filas.push(("Placa base".into(), format!("{}  {}", texto(4), texto(5)))),
            17 if largo >= 19 => {
                let tipo = match f[18] {
                    24 => "DDR3",
                    26 => "DDR4",
                    34 => "DDR5",
                    30 => "LPDDR4",
                    35 => "LPDDR5",
                    _ => "Tipo sin identificar",
                };
                let capacidad = match entero(12) {
                    0 => "Ranura vacía".into(),
                    65535 | 32767 => "Capacidad no informada".into(),
                    n if n & 0x8000 == 0 => format!("{:.2} GB", f64::from(n) * 1048576. / 1e9),
                    _ => "Capacidad no disponible".into(),
                };
                let velocidad = match entero(32) {
                    0 | 65535 => String::new(),
                    n => format!(" · {n} MT/s"),
                };
                filas.push((
                    format!("RAM  {}", texto(16)),
                    if entero(12) == 0 {
                        capacidad
                    } else {
                        format!("{tipo} · {capacidad}{velocidad}  {}", texto(23))
                    },
                ));
            }
            _ => {}
        }
        datos = &datos[largo + fin + 2..];
    }
    filas.retain(|(_, v): &(String, String)| !v.trim().is_empty());
    filas
}
#[test]
fn ignora_truncados_y_lee_placa() {
    assert!(analizar(&[17, 255, 0, 0]).is_empty());
    assert_eq!(
        analizar(b"\x02\x06\0\0\x01\x02Marca\0Modelo\0\0")[0].1,
        "Marca  Modelo"
    );
}
