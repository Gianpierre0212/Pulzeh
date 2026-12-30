use sysinfo::System;

/// Actualiza la información de memoria RAM.
pub fn actualizar(sistema: &mut System) {
    sistema.refresh_memory();
}

/// Devuelve la memoria usada, total y el porcentaje utilizado.
pub fn leer(sistema: &System) -> (u64, u64, f32) {
    let memoria_total = sistema.total_memory();
    let memoria_usada = sistema.used_memory();
    let porcentaje = calcular_porcentaje(memoria_usada, memoria_total);

    (memoria_usada, memoria_total, porcentaje)
}

/// Calcula el porcentaje de memoria utilizada de forma segura.
pub fn calcular_porcentaje(usada: u64, total: u64) -> f32 {
    if total > 0 {
        usada as f32 / total as f32 * 100.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod pruebas {
    use super::calcular_porcentaje;

    #[test]
    fn calcula_la_mitad_de_la_memoria() {
        assert_eq!(calcular_porcentaje(50, 100), 50.0);
    }

    #[test]
    fn devuelve_cero_si_no_hay_memoria_total() {
        assert_eq!(calcular_porcentaje(50, 0), 0.0);
    }
}

pub fn compromiso() -> Option<(u64, u64, u64)> {
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetPerformanceInfo, PERFORMANCE_INFORMATION,
    };
    let mut estado = PERFORMANCE_INFORMATION::default();
    // SAFETY: el tamaño coincide con la estructura local en la que Windows escribe.
    if unsafe { K32GetPerformanceInfo(&mut estado, size_of::<PERFORMANCE_INFORMATION>() as u32) }
        == 0
        || estado.PageSize == 0
    {
        return None;
    }
    let bytes = |n: usize| (n as u64).checked_mul(estado.PageSize as u64);
    Some((
        bytes(estado.CommitTotal)?,
        bytes(estado.CommitLimit)?,
        bytes(estado.SystemCache)?,
    ))
}

#[test]
fn compromiso_del_sistema() {
    let (actual, limite, _) = compromiso().unwrap();
    assert!(actual > 0 && limite >= actual);
}

/// Referencia efímera para comparar el conjunto residente de procesos vivos.
/// No se suman páginas compartidas para estimar la RAM disponible del equipo.
pub struct Instantanea {
    pub instante: std::time::Instant,
    pub disponible: u64,
    pub compromiso: Option<(u64, u64, u64)>,
    residentes: std::collections::HashMap<(u32, u64), u64>,
}

impl Instantanea {
    pub fn tomar(
        s: &super::muestreo::Lectura,
        compromiso: Option<(u64, u64, u64)>,
    ) -> Option<Self> {
        let residentes: std::collections::HashMap<_, _> = s
            .procesos
            .values()
            .filter(|p| p.inicio > 0 && p.pid.as_u32() > 4)
            .map(|p| ((p.pid.as_u32(), p.inicio), p.bytes))
            .collect();
        if residentes.is_empty() || s.total == 0 {
            return None;
        }
        Some(Self {
            instante: s.instante,
            disponible: s.disponible,
            compromiso,
            residentes,
        })
    }
    pub fn cambios<'a>(
        &self,
        s: &'a super::muestreo::Lectura,
    ) -> Vec<(&'a super::muestreo::Proceso, i128)> {
        let mut filas: Vec<_> = s
            .procesos
            .values()
            .filter_map(|p| {
                let base = self.residentes.get(&(p.pid.as_u32(), p.inicio))?;
                let cambio = i128::from(p.bytes) - i128::from(*base);
                (cambio != 0).then_some((p, cambio))
            })
            .collect();
        filas.sort_unstable_by_key(|(p, n)| (std::cmp::Reverse(n.abs()), p.pid));
        filas.truncate(8);
        filas
    }
}

#[test]
fn compara_residentes_solo_con_la_misma_identidad() {
    let mut s = super::muestreo::Lectura::tomar(&System::new(), &System::new());
    s.total = 800_000_000;
    assert!(Instantanea::tomar(&s, None).is_none());
    let pid = sysinfo::Pid::from_u32(42);
    s.procesos.insert(
        pid,
        super::muestreo::Proceso {
            pid,
            inicio: 10,
            nombre: "prueba".into(),
            bytes: 100,
            cpu: 0.,
            duracion: 100,
            lectura: 0,
            escritura: 0,
            padre: None,
        },
    );
    let foto = Instantanea::tomar(&s, None).unwrap();
    s.procesos.get_mut(&pid).unwrap().bytes = 20;
    assert_eq!(foto.cambios(&s)[0].1, -80);
    s.procesos.get_mut(&pid).unwrap().inicio = 11;
    assert!(foto.cambios(&s).is_empty());
}
