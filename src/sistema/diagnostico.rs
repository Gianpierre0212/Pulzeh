//! Solo avisos locales. No concede permisos para intervenir en otros procesos.
use super::{energia::Bateria, muestreo::Lectura, red::EstadisticasRed};
use crate::modelos::{Alerta, Vista};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Diagnostico {
    red: Alerta,
    bateria: Alerta,
    energia: Option<(Instant, u8)>,
    tasa: Option<f32>,
    candidato: Option<(u32, u64, Instant)>,
    pub aviso: Option<(String, Vista)>,
    anterior: Option<Instant>,
}
impl Diagnostico {
    fn descarga(&mut self, ahora: Instant, porcentaje: Option<u8>) -> Option<f32> {
        let Some(p) = porcentaje else {
            self.energia = None;
            self.tasa = None;
            return None;
        };
        let (desde, base) = *self.energia.get_or_insert((ahora, p));
        let seg = ahora.saturating_duration_since(desde).as_secs_f32();
        if seg >= 300. || p > base {
            self.tasa =
                (seg >= 300. && p <= base).then(|| base.saturating_sub(p) as f32 * 3600. / seg);
            self.energia = Some((ahora, p));
        }
        self.tasa
    }
    pub fn evaluar(
        &mut self,
        s: &Lectura,
        red: &EstadisticasRed,
        b: Option<&Bateria>,
        libre: Option<u64>,
        ahora: Instant,
    ) {
        if self
            .anterior
            .is_some_and(|t| ahora.saturating_duration_since(t).as_secs() > 25)
        {
            *self = Self::default();
        }
        self.anterior = Some(ahora);
        let sin_enlace = red.detalles_interfaces.iter().any(|i| {
            matches!(i.tipo, "Wi-Fi" | "Ethernet") && i.estado.starts_with("Desconectado")
        }) && !red
            .detalles_interfaces
            .iter()
            .any(|i| i.estado == "Conectado");
        self.red.actualizar_con_reloj(
            if sin_enlace { 100. } else { 0. },
            90,
            ahora,
            Duration::from_secs(12),
            Duration::from_secs(60),
        );
        let porcentaje = b
            .filter(|b| !b.conectado && b.descargando)
            .and_then(|b| b.porcentaje);
        let tasa = self.descarga(ahora, porcentaje);
        self.bateria
            .actualizar_en_instante(tasa.unwrap_or_default(), 30, ahora);
        let top = s
            .procesos
            .values()
            .filter(|p| p.cpu.is_finite())
            .max_by(|a, b| a.cpu.total_cmp(&b.cpu));
        let mut intensa = None;
        if let Some(p) = top {
            let carga = p.cpu / s.logicos() as f32;
            let pid = p.pid.as_u32();
            let mismo = self
                .candidato
                .filter(|(id, inicio, _)| (*id, *inicio) == (pid, p.inicio));
            if carga >= if mismo.is_some() { 20. } else { 25. } {
                let desde = mismo.map_or(ahora, |e| e.2);
                self.candidato = Some((pid, p.inicio, desde));
                if ahora.saturating_duration_since(desde).as_secs() >= 3 {
                    intensa = Some((
                        format!(
                            "PID {pid} · {carga:.0} % de CPU en la última muestra tras varias lecturas altas. Revisa si esperabas esta actividad."
                        ),
                        Vista::Procesos,
                    ));
                }
            } else {
                self.candidato = None;
            }
        } else {
            self.candidato = None;
        }
        self.aviso = if libre.is_some_and(|x| x < 5_000_000_000) {
            Some(("Quedan menos de 5 GB en la unidad del sistema. Revisa las categorías antes de borrar.".into(),Vista::Espacio))
        } else if let Some(t) = tasa.filter(|t| self.bateria.activa && *t > 25.) {
            Some((
                format!(
                    "Descarga reciente equivalente a {t:.0} puntos por hora. Revisa las aplicaciones activas."
                ),
                Vista::Procesos,
            ))
        } else if self.red.activa && sin_enlace {
            Some((
                "Windows no muestra un enlace activo. Comprueba el cable o la conexión Wi-Fi."
                    .into(),
                Vista::Internet,
            ))
        } else {
            intensa
        };
    }
}

#[test]
fn descarga_requiere_cinco_minutos_sin_carga() {
    let mut d = Diagnostico::default();
    let t = Instant::now();
    assert_eq!(d.descarga(t, Some(85)), None);
    assert_eq!(d.descarga(t + Duration::from_secs(200), Some(81)), None);
    assert_eq!(
        d.descarga(t + Duration::from_secs(300), Some(82)),
        Some(36.)
    );
    assert_eq!(d.descarga(t + Duration::from_secs(310), None), None);
    assert_eq!(d.descarga(t + Duration::from_secs(620), Some(68)), None);
}
