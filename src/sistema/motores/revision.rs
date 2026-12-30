//! Atribución local durante una revisión. La primera lectura fija la base.
//! Se descartan PID reutilizados y procesos ausentes en algún intervalo.
use crate::sistema::muestreo::Lectura;
use std::collections::HashMap;

#[derive(Default)]
pub struct RevisionProcesos {
    base: HashMap<(u32, u64), Registro>,
    pub destacados: Vec<Hallazgo>,
    pub candidatas: usize,
    pub red: super::conexion::Consumo,
    pub informe: Vec<String>,
    pub consejos: Vec<(&'static str, crate::modelos::Vista)>,
    pub guardando: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub aviso: String,
    pub contexto: Option<std::sync::mpsc::Receiver<Vec<String>>>,
}

struct Registro {
    ram: u64,
    cpu: f32,
    io: u64,
    tramos: u8,
}

pub struct Hallazgo {
    pub nombre: String,
    pub proceso: (u32, u64),
    pub detalle: String,
}

impl RevisionProcesos {
    pub fn medir(&mut self, s: &Lectura, paso: usize, sostenida: &HashMap<(u32, u64), u8>) {
        if paso == 1 {
            *self = Self::default();
            for p in s
                .procesos
                .values()
                .filter(|p| p.pid.as_u32() > 4 && p.inicio > 0)
            {
                self.base.insert(
                    (p.pid.as_u32(), p.inicio),
                    Registro {
                        ram: p.bytes,
                        cpu: 0.,
                        io: 0,
                        tramos: 0,
                    },
                );
            }
            return;
        }
        if !(2..=5).contains(&paso) {
            return;
        }
        let logicos = s.logicos() as f32;
        self.base.retain(|&(pid, inicio), r| {
            let Some(p) = s.procesos.get(&sysinfo::Pid::from_u32(pid)) else {
                return false;
            };
            if p.inicio != inicio
                || !p.cpu.is_finite()
                || p.cpu < 0.
                || usize::from(r.tramos) + 2 != paso
            {
                return false;
            }
            r.cpu += (p.cpu / logicos).min(100.) / 4.;
            r.io = r.io.saturating_add(p.lectura).saturating_add(p.escritura);
            r.tramos += 1;
            true
        });
        if paso != 5 {
            return;
        }
        self.candidatas = sostenida.values().filter(|&&n| n >= 3).count();
        let mut filas = Vec::with_capacity(self.base.len());
        for (&proceso, r) in &self.base {
            let p = &s.procesos[&sysinfo::Pid::from_u32(proceso.0)];
            filas.push((proceso, p, r));
        }
        let mut listas: [Vec<(u64, Hallazgo)>; 4] = Default::default();
        filas.sort_unstable_by_key(|(id, _, _)| *id);
        for (proceso, p, r) in filas {
            let nombre = p.nombre.to_string_lossy();
            let red = self
                .red
                .datos
                .get(&proceso)
                .map_or(0, |(_, rx, tx)| rx.saturating_add(*tx));
            for (i, peso) in [(r.cpu * 1000.) as u64, p.bytes, r.io, red]
                .into_iter()
                .enumerate()
            {
                if peso == 0 {
                    continue;
                }
                let lista = &mut listas[i];
                if lista.len() == 5
                    && lista
                        .last()
                        .is_some_and(|(min, _): &(u64, Hallazgo)| peso <= *min)
                {
                    continue;
                }
                let detalle = match i {
                    0 => format!("CPU media · {:.2} %", r.cpu),
                    1 => format!(
                        "RAM residente · {:.1} MB ({:+.1} MB)",
                        p.bytes as f64 / 1e6,
                        (p.bytes as f64 - r.ram as f64) / 1e6
                    ),
                    2 => format!("E/S acumulada · {:.2} MB", r.io as f64 / 1e6),
                    _ => format!("TCP observado · {:.2} MB", red as f64 / 1e6),
                };
                lista.push((
                    peso,
                    Hallazgo {
                        nombre: nombre.to_string(),
                        proceso,
                        detalle,
                    },
                ));
                lista.sort_by_key(|(n, h)| (std::cmp::Reverse(*n), h.proceso));
                lista.truncate(5);
            }
        }
        if listas[3].is_empty() {
            self.informe
                .push("Sin tráfico TCP atribuible en esta muestra.".into());
        }
        if self.red.parcial {
            self.informe.push("Cobertura TCP parcial.".into());
        }
        for lista in listas {
            self.destacados.extend(lista.into_iter().map(|(_, h)| h));
        }
        self.base = HashMap::new();
    }
}

#[test]
fn usa_cuatro_intervalos_y_descarta_pid_reutilizado() {
    use crate::sistema::muestreo::Proceso;
    let mut s = Lectura::tomar(&sysinfo::System::new(), &sysinfo::System::new());
    let pid = sysinfo::Pid::from_u32(102);
    let otro = sysinfo::Pid::from_u32(103);
    for id in [pid, otro] {
        s.procesos.insert(
            id,
            Proceso {
                pid: id,
                nombre: "Ensayo.exe".into(),
                inicio: 100,
                cpu: 90.,
                bytes: 120_000_000,
                padre: None,
                duracion: 500,
                lectura: 500_000,
                escritura: 500_000,
            },
        );
    }
    let mut r = RevisionProcesos::default();
    for paso in 1..=5 {
        if paso == 2 {
            s.procesos.get_mut(&otro).unwrap().inicio = 200;
        }
        if paso == 5 {
            s.procesos.get_mut(&pid).unwrap().bytes += 4_000_000;
        }
        if paso > 1 {
            r.red.sumar((102, 100), "Ensayo.exe", 250_000, 0);
        }
        r.medir(&s, paso, &HashMap::new());
    }
    assert!(r.destacados.iter().all(|h| h.proceso == (102, 100)));
    assert!(r.destacados.iter().any(|h| h.detalle.contains("+4.0 MB")));
    assert!(r.destacados.iter().any(|h| h.detalle.contains("4.00 MB")));
    assert!(
        r.destacados
            .iter()
            .any(|h| h.detalle.contains("TCP observado · 1.00 MB"))
    );
    assert!(r.base.is_empty());
}
