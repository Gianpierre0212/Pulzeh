//! Windows se consulta en un único hilo. La interfaz solo lee muestras terminadas.
use super::{cpu, memoria, red};
use std::{collections::HashMap, ffi::OsString, sync::mpsc, time::Instant};
use sysinfo::{Disks, Networks, Pid, ProcessesToUpdate, System};

pub struct Proceso {
    pub pid: Pid,
    pub nombre: OsString,
    pub inicio: u64,
    pub cpu: f32,
    pub bytes: u64,
    pub padre: Option<Pid>,
    pub duracion: u64,
    pub lectura: u64,
    pub escritura: u64,
}
pub struct Nucleo {
    pub uso: f32,
    pub frecuencia: u64,
}

pub struct Lectura {
    pub minimizadas: std::collections::HashSet<u32>,
    pub instante: Instant,
    pub procesos: HashMap<Pid, Proceso>,
    pub nucleos: Vec<Nucleo>,
    pub marca: String,
    pub total: u64,
    pub disponible: u64,
    pub usada: u64,
    pub porcentaje: f32,
    pub cpu: f32,
}
impl Lectura {
    pub fn logicos(&self) -> usize {
        if !self.nucleos.is_empty() {
            return self.nucleos.len();
        }
        static TOTAL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *TOTAL.get_or_init(|| std::thread::available_parallelism().map_or(1, usize::from))
    }
    pub fn tomar(s: &System, procesos: &System) -> Self {
        let (usada, total, porcentaje) = memoria::leer(s);
        Self {
            minimizadas: Default::default(),
            instante: Instant::now(),
            procesos: procesos
                .processes()
                .iter()
                .map(|(&pid, p)| {
                    (
                        pid,
                        Proceso {
                            pid,
                            nombre: p.name().to_owned(),
                            inicio: p.start_time(),
                            cpu: p.cpu_usage(),
                            bytes: p.memory(),
                            padre: p.parent(),
                            duracion: p.run_time(),
                            lectura: p.disk_usage().read_bytes,
                            escritura: p.disk_usage().written_bytes,
                        },
                    )
                })
                .collect(),
            marca: s
                .cpus()
                .first()
                .map_or_else(String::new, |c| c.brand().trim().to_owned()),
            nucleos: s
                .cpus()
                .iter()
                .map(|c| Nucleo {
                    uso: c.cpu_usage(),
                    frecuencia: c.frequency(),
                })
                .collect(),
            total,
            disponible: s.available_memory(),
            usada,
            porcentaje,
            cpu: s.global_cpu_usage(),
        }
    }
}

pub struct Pedido {
    pub optimizar: bool,
    pub hardware: bool,
    pub ver_nucleos: bool,
    pub disco: bool,
    pub procesos: bool,
    pub tcp: bool,
    pub trafico: bool,
}
pub struct Muestra {
    pub compromiso: Option<(u64, u64, u64)>,
    pub datos: Lectura,
    pub red: red::EstadisticasRed,
    pub hora: Instant,
    pub discos: Option<Disks>,
}
pub struct Monitor {
    pub pedir: mpsc::SyncSender<Pedido>,
    pub recibir: mpsc::Receiver<Muestra>,
}
impl Monitor {
    pub fn iniciar(ctx: egui::Context, mut sistema: System, mut redes: Networks) -> Self {
        // Capacidad acotada para no acumular trabajo al minimizar o suspender el equipo.
        let (pedir, cola) = mpsc::sync_channel::<Pedido>(1);
        let (enviar, recibir) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let mut procesos = System::new();
            let mut con_procesos = false;
            let mut contador = super::conectividad::Contador::default();
            // Los volúmenes se refrescan reutilizando la lista y solo cuando la
            // interfaz lo pide (como máximo cada 10 s en Hardware o Almacenamiento).
            let mut tiempos = cpu::Tiempos::leer();
            let mut nucleos = false;
            while let Ok(pedido) = cola.recv() {
                let discos = pedido.disco.then(Disks::new_with_refreshed_list);
                let nucleos_listos = pedido.ver_nucleos && nucleos;
                if pedido.ver_nucleos {
                    if !nucleos || pedido.hardware {
                        sistema.refresh_cpu_frequency();
                    }
                    sistema.refresh_cpu_usage();
                    nucleos = true;
                } else if nucleos {
                    sistema = System::new();
                    nucleos = false;
                }
                if pedido.procesos {
                    procesos.refresh_processes_specifics(
                        ProcessesToUpdate::All,
                        true,
                        sysinfo::ProcessRefreshKind::nothing()
                            .with_cpu()
                            .with_memory()
                            .with_disk_usage(),
                    );
                } else if con_procesos {
                    // Suelta los identificadores de Windows y la tabla al salir de las vistas que la usan.
                    procesos = System::new();
                }
                con_procesos = pedido.procesos;
                let nuevos = cpu::Tiempos::leer();
                let uso = tiempos
                    .zip(nuevos)
                    .and_then(|(a, b)| a.uso(b))
                    .unwrap_or_else(|| {
                        sistema.refresh_cpu_usage();
                        sistema.global_cpu_usage()
                    });
                tiempos = nuevos;
                memoria::actualizar(&mut sistema);
                red::actualizar(&mut redes);
                let hora = Instant::now();
                let mut red = red::leer(&redes);
                red::enriquecer_desde_windows(&mut red);
                red::aplicar_resumen_fisico(&mut red);
                if pedido.tcp {
                    red.conexiones_tcp =
                        red::leer_conexiones_por_aplicacion(&procesos, pedido.trafico);
                }
                if pedido.trafico {
                    contador.medir(&mut red.conexiones_tcp, &procesos, hora);
                } else {
                    contador = Default::default();
                }
                if enviar
                    .send(Muestra {
                        compromiso: super::memoria::compromiso(),
                        datos: {
                            let mut datos = Lectura::tomar(&sistema, &procesos);
                            datos.cpu = uso;
                            // El primer contador PDH todavía no tiene intervalo.
                            if !nucleos_listos {
                                datos.nucleos.clear();
                            }
                            if pedido.optimizar {
                                datos.minimizadas = super::mantenimiento::minimizadas();
                            }
                            datos
                        },
                        red,
                        hora,
                        discos,
                    })
                    .is_err()
                {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Self { pedir, recibir }
    }
}
