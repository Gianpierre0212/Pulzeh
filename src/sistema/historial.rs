//! Historial local y ligero de acciones realizadas por el usuario.
//!
//! Se guarda en `%LOCALAPPDATA%\Pulzeh-historial.tsv`, con un máximo de 100
//! entradas. No contiene rutas personales ni datos de archivos: solo la
//! acción, el resultado y, cuando se conoce, el estado anterior y posterior.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_ENTRADAS: usize = 100;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntradaHistorial {
    pub fecha_utc: String,
    pub accion: String,
    pub resultado: String,
    pub antes: String,
    pub despues: String,
    pub duracion_ms: u64,
    pub reversible: bool,
}

#[derive(Default)]
pub struct Historial {
    pub error: Option<String>,
    pub entradas: std::collections::VecDeque<EntradaHistorial>,
}

fn ruta_archivo() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    base.is_absolute()
        .then(|| base.join("Pulzeh-historial.tsv"))
}

fn limpiar_campo(texto: &str) -> String {
    texto
        .chars()
        .map(|c| {
            if matches!(c, '\t' | '\r' | '\n') {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(600)
        .collect()
}

fn fecha_actual_utc() -> String {
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let dias = (segundos / 86_400) as i64;
    let resto = segundos % 86_400;
    // Conversión civil a partir del día Unix (algoritmo de Hinnant).
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut anio = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = mp + if mp < 10 { 3 } else { -9 };
    if mes <= 2 {
        anio += 1;
    }
    format!(
        "{anio:04}-{mes:02}-{dia:02} {:02}:{:02}:{:02} UTC",
        resto / 3_600,
        resto % 3_600 / 60,
        resto % 60
    )
}

fn escapar_json(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len() + 2);
    for caracter in texto.chars() {
        match caracter {
            '"' => salida.push_str("\\\""),
            '\\' => salida.push_str("\\\\"),
            '\n' => salida.push_str("\\n"),
            '\r' => salida.push_str("\\r"),
            '\t' => salida.push_str("\\t"),
            c if c < ' ' => {
                let _ = write!(salida, "\\u{:04x}", c as u32);
            }
            c => salida.push(c),
        }
    }
    salida
}

fn escapar_csv(texto: &str) -> String {
    if texto.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", texto.replace('"', "\"\""))
    } else {
        texto.to_owned()
    }
}

impl Historial {
    pub fn cargar() -> Self {
        let mut historial = Self::default();
        let Some(ruta) = ruta_archivo() else {
            return historial;
        };
        let Ok(texto) = std::fs::read_to_string(ruta) else {
            return historial;
        };
        for linea in texto.lines().take(MAX_ENTRADAS) {
            let campos: Vec<_> = linea.split('\t').collect();
            if campos.len() < 7 {
                continue;
            }
            historial.entradas.push_back(EntradaHistorial {
                fecha_utc: campos[0].to_string(),
                accion: campos[1].to_string(),
                resultado: campos[2].to_string(),
                antes: campos[3].to_string(),
                despues: campos[4].to_string(),
                duracion_ms: campos[5].parse().unwrap_or(0),
                reversible: campos[6] == "1",
            });
        }
        historial.entradas.truncate(MAX_ENTRADAS);
        historial
    }

    fn serializar(&self) -> String {
        let mut texto = String::new();
        for entrada in &self.entradas {
            let _ = writeln!(
                texto,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                limpiar_campo(&entrada.fecha_utc),
                limpiar_campo(&entrada.accion),
                limpiar_campo(&entrada.resultado),
                limpiar_campo(&entrada.antes),
                limpiar_campo(&entrada.despues),
                entrada.duracion_ms,
                u8::from(entrada.reversible)
            );
        }
        texto
    }

    pub fn guardar(&self) -> Result<(), String> {
        let Some(ruta) = ruta_archivo() else {
            return Err("No se encontró LOCALAPPDATA para guardar el historial.".into());
        };
        std::fs::write(ruta, self.serializar()).map_err(|e| e.to_string())
    }

    /// Registra una acción y persiste el historial acotado.
    pub fn registrar(
        &mut self,
        accion: &str,
        resultado: &str,
        antes: &str,
        despues: &str,
        duracion_ms: u64,
        reversible: bool,
    ) {
        self.entradas.push_front(EntradaHistorial {
            fecha_utc: fecha_actual_utc(),
            accion: accion.trim().chars().take(120).collect(),
            resultado: resultado.trim().chars().take(600).collect(),
            antes: antes.trim().chars().take(300).collect(),
            despues: despues.trim().chars().take(300).collect(),
            duracion_ms,
            reversible,
        });
        self.entradas.truncate(MAX_ENTRADAS);
        if !cfg!(test) {
            self.error = self.guardar().err();
        }
    }

    pub fn limpiar(&mut self) {
        self.entradas.clear();
        if !cfg!(test) {
            self.error = self.guardar().err();
        }
    }

    pub fn a_csv(&self) -> String {
        let mut salida = String::from(
            "fecha_utc;accion;resultado;estado_anterior;estado_posterior;duracion_ms;reversible\n",
        );
        for e in &self.entradas {
            let _ = writeln!(
                salida,
                "{};{};{};{};{};{};{}",
                escapar_csv(&e.fecha_utc),
                escapar_csv(&e.accion),
                escapar_csv(&e.resultado),
                escapar_csv(&e.antes),
                escapar_csv(&e.despues),
                e.duracion_ms,
                e.reversible
            );
        }
        salida
    }

    pub fn a_json(&self) -> String {
        let mut salida = String::from("[\n");
        for (i, e) in self.entradas.iter().enumerate() {
            if i > 0 {
                salida.push_str(",\n");
            }
            let _ = write!(
                salida,
                "  {{\"fecha_utc\":\"{}\",\"accion\":\"{}\",\"resultado\":\"{}\",\"antes\":\"{}\",\"despues\":\"{}\",\"duracion_ms\":{},\"reversible\":{}}}",
                escapar_json(&e.fecha_utc),
                escapar_json(&e.accion),
                escapar_json(&e.resultado),
                escapar_json(&e.antes),
                escapar_json(&e.despues),
                e.duracion_ms,
                e.reversible
            );
        }
        salida.push_str("\n]\n");
        salida
    }

    /// Escribe el historial en `%LOCALAPPDATA%\Pulzeh-historial.csv` o `.json`.
    pub fn exportar(&self, json: bool) -> Result<PathBuf, String> {
        let base =
            PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("No se encontró LOCALAPPDATA.")?);
        if !base.is_absolute() {
            return Err("LOCALAPPDATA no es una ruta absoluta.".into());
        }
        let ruta = base.join(if json {
            "Pulzeh-historial.json"
        } else {
            "Pulzeh-historial.csv"
        });
        std::fs::write(&ruta, if json { self.a_json() } else { self.a_csv() })
            .map_err(|e| e.to_string())?;
        Ok(ruta)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn csv_y_json_escapan_caracteres() {
        let mut h = Historial::default();
        h.entradas.push_front(EntradaHistorial {
            fecha_utc: "2026-01-02 03:04:05 UTC".into(),
            accion: "Prueba \"acción\"".into(),
            resultado: "Línea 1\nLínea 2".into(),
            antes: "antes".into(),
            despues: "después".into(),
            duracion_ms: 12,
            reversible: true,
        });
        let csv = h.a_csv();
        assert!(csv.contains("\"Prueba \"\"acción\"\"\""));
        let json = h.a_json();
        assert!(json.contains("\\\"acción\\\""));
        assert!(json.contains("\\n"));
        assert!(json.contains("\"duracion_ms\":12"));
        assert!(json.contains("\"reversible\":true"));
    }

    #[test]
    fn limite_de_entradas_y_limpieza() {
        let mut h = Historial::default();
        for i in 0..(MAX_ENTRADAS + 10) {
            h.entradas.push_back(EntradaHistorial {
                accion: i.to_string(),
                ..Default::default()
            });
        }
        h.entradas.truncate(MAX_ENTRADAS);
        assert_eq!(h.entradas.len(), MAX_ENTRADAS);
        h.entradas.clear();
        assert!(h.entradas.is_empty());
    }

    #[test]
    fn fecha_utc_tiene_formato_estable() {
        let fecha = fecha_actual_utc();
        assert_eq!(fecha.len(), 23, "{fecha}");
        assert!(fecha.ends_with(" UTC"));
        assert_eq!(&fecha[4..5], "-");
    }
}
