use super::trabajos::ejecutar;
use std::{
    os::windows::process::CommandExt,
    process::Command,
    sync::mpsc::{self, Receiver},
};

#[derive(Default, Clone, Copy)]
pub struct Revision {
    pub cantidad: usize,
    pub cpu: f32,
    pub ram: f32,
    pub libre: Option<u64>,
}

#[derive(Default)]
pub struct Asistente {
    pub dias: u8,
    pub tareas: super::mantenimiento::Tareas,
    pub temporales: Option<Temporales>,
    pub escaneo: Option<Receiver<Temporales>>,

    pub actual: Option<Revision>,
    pub anterior: Option<Revision>,
    pub consulta: String,
    pub historial: std::collections::VecDeque<(String, Vec<usize>, String)>,
    pub herramienta: Option<usize>,
    pub planes: Vec<(String, String)>,
    pub activo: String,
    pub previo: String,
    pub mensaje: String,
    pub pendiente: Option<Receiver<Result<Planes, String>>>,
    /// Consulta a la espera de una muestra con procesos para adjuntar evidencia real.
    pub refrescar: Option<(String, std::time::Instant)>,
}

type Planes = (Vec<(String, String)>, String);

impl Asistente {
    pub fn empezar(&mut self) {
        if let Some(r) = self.actual.filter(|r| r.cantidad == 5) {
            self.anterior = Some(r);
        }
        self.actual = Some(Revision::default());
    }
    pub fn medir(&mut self, cpu: f32, ram: f32, discos: &sysinfo::Disks) {
        if let Some(r) = self.actual.as_mut().filter(|r| r.cantidad < 5) {
            r.cpu += cpu / 5.;
            r.ram += ram / 5.;
            r.cantidad += 1;
            r.libre = espacio_libre(discos);
        }
    }
    pub fn energia(&mut self, plan: Option<String>) {
        if self.pendiente.is_some() {
            return;
        }
        let esperado = self.activo.clone();
        self.pendiente = Some(ejecutar(move || consultar(plan.as_deref(), &esperado)));
        self.mensaje = "Consultando Windows…".into();
    }
    pub fn analizar(&mut self) {
        if self.escaneo.is_some() || self.tareas.borrando.is_some() {
            return;
        }

        self.tareas.pagina = 0;
        self.temporales = None;
        self.tareas.buscar.clear();
        self.tareas.categoria = 0;
        let dias = self.dias.max(1);
        self.escaneo = Some(ejecutar(move || {
            let mut t = temporales(dias);
            t.lista.sort_unstable_by_key(|v| std::cmp::Reverse(v.bytes));
            t
        }));
    }

    pub fn recibir(&mut self, limpieza_abierta: bool) {
        if let Some(rx) = &self.escaneo {
            match rx.try_recv() {
                Ok(datos) => {
                    if limpieza_abierta || self.herramienta == Some(3) {
                        self.temporales = Some(datos);
                    }
                    self.escaneo = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.escaneo = None;
                    self.temporales = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some(rx) = &self.pendiente else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok((lista, activo))) => {
                if !self.activo.is_empty() && activo != self.activo {
                    self.previo = self.activo.clone();
                }
                self.planes = lista;
                self.activo = activo;
                self.mensaje = "Plan activo verificado".into();
            }
            Ok(Err(e)) => self.mensaje = e,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => self.mensaje = "Consulta interrumpida".into(),
        }
        self.pendiente = None;
    }
}

// Solo se aceptan identificadores que Windows haya devuelto en la consulta actual.
fn consultar(destino: Option<&str>, esperado: &str) -> Result<Planes, String> {
    let ruta =
        std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("Windows no disponible")?)
            .join("System32/powercfg.exe");
    let ejecutar = |args: &[&str]| -> Result<String, String> {
        let salida = Command::new(&ruta)
            .args(args)
            .creation_flags(0x08000000)
            .output()
            .map_err(|e| e.to_string())?;
        if !salida.status.success() {
            return Err("Windows no permitió la operación de energía.".into());
        }
        Ok(String::from_utf8_lossy(&salida.stdout).into_owned())
    };
    let lista = || -> Result<Planes, String> {
        let mut planes = Vec::new();
        let mut activo = String::new();
        for linea in ejecutar(&["/list"])?.lines() {
            let Some(id) = linea.split_whitespace().find(|v| {
                v.len() == 36
                    && v.bytes().enumerate().all(|(i, b)| {
                        if matches!(i, 8 | 13 | 18 | 23) {
                            b == b'-'
                        } else {
                            b.is_ascii_hexdigit()
                        }
                    })
            }) else {
                continue;
            };
            let nombre = match id.to_ascii_lowercase().as_str() {
                "381b4222-f694-41f0-9685-ff5bb260df2e" => "Equilibrado",
                "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c" => "Alto rendimiento",
                "a1841308-3541-4fab-bc81-f71556f20b4a" => "Economizador",
                _ => linea
                    .split_once('(')
                    .and_then(|(_, s)| s.rsplit_once(')'))
                    .map_or(id, |(n, _)| n),
            };
            if linea.trim_end().ends_with('*') {
                activo = id.into();
            }
            planes.push((id.to_owned(), nombre.to_owned()));
        }
        if activo.is_empty() {
            return Err("No se pudo identificar el plan activo".into());
        }
        Ok((planes, activo))
    };
    let datos = lista()?;
    if let Some(id) = destino {
        if datos.1 != esperado || !datos.0.iter().any(|(i, _)| i == id) {
            return Err("Los planes cambiaron. Actualiza antes de continuar.".into());
        }
        ejecutar(&["/setactive", id])?;
        let nuevo = lista()?;
        if nuevo.1 != id {
            return Err("No se confirmó el cambio. Actualiza los planes.".into());
        }
        return Ok(nuevo);
    }
    Ok(datos)
}

#[derive(Default)]
pub struct Temporales {
    pub lista: Vec<super::mantenimiento::Archivo>,
    pub bytes: u64,
    pub archivos: u64,
    pub omitidos: u64,
    pub parcial: bool,
}

// Inventario acotado y de solo lectura. No seguimos enlaces ni puntos de unión.
fn temporales(dias: u8) -> Temporales {
    use std::os::windows::fs::MetadataExt;
    let mut datos = Temporales::default();
    let mut pendientes: Vec<_> = super::mantenimiento::Origen::TODOS
        .into_iter()
        .rev()
        .filter_map(|origen| origen.raiz().map(|base| (origen, base)))
        .collect();
    if pendientes.is_empty() {
        datos.parcial = true;
        return datos;
    }
    let mut entradas = 0;
    let inicio = std::time::Instant::now();
    while let Some((origen, ruta)) = pendientes.pop() {
        let Ok(lista) = std::fs::read_dir(ruta) else {
            datos.omitidos += 1;
            continue;
        };
        for entrada in lista {
            entradas += 1;
            if entradas > 50000 || inicio.elapsed().as_secs() >= 8 {
                datos.parcial = true;
                return datos;
            }
            let Ok(archivo) = entrada else {
                datos.omitidos += 1;
                continue;
            };
            let Ok(meta) = archivo.metadata() else {
                datos.omitidos += 1;
                continue;
            };
            if meta.file_attributes() & 0x1400 != 0 {
                datos.omitidos += 1;
                continue;
            }
            if meta.is_dir()
                && !matches!(
                    origen,
                    super::mantenimiento::Origen::Temporal | super::mantenimiento::Origen::Informes
                )
            {
                continue;
            }
            if meta.is_dir() {
                pendientes.push((origen, archivo.path()));
                continue;
            }
            if meta.is_file()
                && meta.file_attributes() & 5 == 0
                && let Some(grupo) = origen.clasificar(&archivo.path())
                && meta
                    .modified()
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .is_some_and(|t| {
                        t.as_secs()
                            >= u64::from(if origen == super::mantenimiento::Origen::Windows {
                                dias.max(7)
                            } else {
                                dias
                            }) * 86400
                    })
            {
                datos.bytes = datos.bytes.saturating_add(meta.len());
                datos.archivos += 1;
                datos.lista.push(super::mantenimiento::Archivo {
                    origen,
                    grupo,
                    ruta: archivo.path(),
                    bytes: meta.len(),
                    fecha: meta.last_write_time(),
                    creacion: meta.creation_time(),
                    elegido: false,
                });
            }
        }
    }
    datos
}

pub fn espacio_libre(discos: &sysinfo::Disks) -> Option<u64> {
    let unidad = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    discos
        .list()
        .iter()
        .find(|d| {
            d.mount_point()
                .to_string_lossy()
                .trim_end_matches('\\')
                .eq_ignore_ascii_case(&unidad)
                && d.total_space() > 0
        })
        .map(|d| d.available_space())
}

#[test]
fn conserva_inventario_solo_mientras_esta_abierta_la_limpieza() {
    for (herramienta, optimizar, esperado) in [
        (None, true, true),
        (Some(3), false, true),
        (None, false, false),
    ] {
        let (tx, rx) = mpsc::channel();
        let mut a = Asistente {
            herramienta,
            escaneo: Some(rx),
            ..Default::default()
        };
        tx.send(Temporales::default()).unwrap();
        a.recibir(optimizar);
        assert_eq!(a.temporales.is_some(), esperado);
        assert!(a.escaneo.is_none());
    }
}
