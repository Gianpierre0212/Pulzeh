//! La revisión usa muestras del monitor. La intervención comprueba de nuevo la presión
//! y la actividad en el trabajador, justo antes de modificar procesos.
use super::mantenimiento::{minimizadas, misma_sesion};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Default)]
pub struct Vigilancia {
    pub solicitada: bool,
    pub resumen: String,
    ultimo: Option<Instant>,
}

impl Vigilancia {
    pub fn en_pausa(&self) -> bool {
        self.ultimo
            .is_some_and(|t| t.elapsed() < Duration::from_secs(300))
    }

    pub fn registrar(&mut self) {
        self.ultimo = Some(Instant::now());
    }
}

pub fn presion(total: u64, libre: u64) -> bool {
    total > 0 && libre < (total / 8).min(2_000_000_000)
}

fn elegible(ram: u64, segundos: u64, cpu: f32, lectura: u64, escritura: u64) -> bool {
    ram >= 96_000_000
        && segundos >= 180
        && (0.0..1.0).contains(&cpu)
        && lectura == 0
        && escritura == 0
}

pub(super) fn seleccionar() -> Result<Vec<(u32, u64)>, String> {
    seleccionar_entre(None)
}

// Una selección manual solo restringe los candidatos. Nunca concede permiso
// para ignorar presión, antigüedad, inactividad o identidad de la aplicación.
pub(super) fn seleccionar_entre(
    solicitados: Option<&[(u32, u64)]>,
) -> Result<Vec<(u32, u64)>, String> {
    let mut equipo = System::new();
    equipo.refresh_memory();
    if !presion(equipo.total_memory(), equipo.available_memory()) {
        return Err("Hay suficiente RAM disponible. Se mantuvieron las páginas en memoria.".into());
    }
    let ids: Vec<_> = minimizadas()
        .into_iter()
        .filter(|p| misma_sesion(*p))
        .filter(|p| solicitados.is_none_or(|lista| lista.iter().any(|(pid, _)| pid == p)))
        .map(Pid::from_u32)
        .collect();
    if ids.is_empty() {
        return Err("No hay aplicaciones minimizadas de esta sesión.".into());
    }
    let tipo = ProcessRefreshKind::nothing()
        .with_memory()
        .with_disk_usage()
        .with_cpu();
    equipo.refresh_processes_specifics(ProcessesToUpdate::Some(&ids), true, tipo);
    let mut inicial: Vec<_> = equipo
        .processes()
        .iter()
        .map(|(pid, p)| (*pid, p.start_time()))
        .filter(|(pid, inicio)| {
            solicitados.is_none_or(|lista| lista.contains(&(pid.as_u32(), *inicio)))
        })
        .collect();
    if inicial.is_empty() {
        return Err(
            "La selección ya no corresponde a una aplicación minimizada de esta sesión.".into(),
        );
    }
    for _ in 0..2 {
        std::thread::sleep(Duration::from_millis(850));
        equipo.refresh_processes_specifics(ProcessesToUpdate::Some(&ids), true, tipo);
        let siguen = minimizadas();
        equipo.refresh_memory();
        if !presion(equipo.total_memory(), equipo.available_memory()) {
            return Err("La presión de memoria ya cedió. Sin cambios.".into());
        }
        // Una sola muestra con actividad descarta al candidato durante toda la revisión.
        inicial.retain(|(id, inicio)| {
            let Some(p) = equipo.process(*id) else {
                return false;
            };
            let io = p.disk_usage();
            siguen.contains(&id.as_u32())
                && *inicio == p.start_time()
                && p.start_time() != 0
                && elegible(
                    p.memory(),
                    p.run_time(),
                    p.cpu_usage(),
                    io.read_bytes,
                    io.written_bytes,
                )
        });
    }
    let mut lista: Vec<_> = inicial
        .into_iter()
        .filter_map(|(id, t)| equipo.process(id).map(|p| (p.memory(), id.as_u32(), t)))
        .collect();
    lista.sort_unstable_by(|a, b| b.cmp(a));
    if lista.is_empty() {
        return Err(
            "Ninguna aplicación minimizada cumple los criterios de inactividad. Sin cambios."
                .into(),
        );
    }
    Ok(lista
        .into_iter()
        .take(2)
        .map(|(_, id, inicio)| (id, inicio))
        .collect())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn exige_presion_y_reposo() {
        assert!(!presion(0, 0));
        assert!(presion(8_000_000_000, 999_000_000));
        assert!(!presion(64_000_000_000, 2_000_000_000));
        assert!(elegible(100_000_000, 180, 0.1, 0, 0));
        assert!(!elegible(100_000_000, 180, 0.1, 0, 1));
        assert!(!elegible(100_000_000, 180, f32::NAN, 0, 0));
        assert!(!elegible(100_000_000, 10, 0., 0, 0));
    }
    #[test]
    fn pausa_solo_despues_de_una_solicitud_manual() {
        let mut v = Vigilancia::default();
        assert!(!v.en_pausa());
        v.registrar();
        assert!(v.en_pausa());
    }
}
