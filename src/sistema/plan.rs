//! Flujo de mantenimiento revisado y ejecutable paso a paso.
//!
//! La ejecución ordena los pasos elegidos, comprueba la cancelación antes de
//! cada uno, registra un resultado individual por paso y nunca rellena un éxito
//! si la operación no devuelve un mensaje verificable. La interfaz y las
//! pruebas pueden inyectar el ejecutor; las operaciones reales se construyen
//! en `mantenimiento` con sus propias revalidaciones previas a actuar.
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};

/// Índice que indica que no hay ningún paso en curso.
pub const SIN_PASO: usize = usize::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FaseOptimizacion {
    #[default]
    Revision,
    Seleccion,
    Confirmacion,
    Ejecucion,
    Resultado,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoResultado {
    Exito,
    Fallido,
    Cancelado,
}

impl EstadoResultado {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Exito => "Completado",
            Self::Fallido => "Fallido",
            Self::Cancelado => "Cancelado",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasoEjecutable {
    pub id: String,
    pub titulo: String,
    pub detalle: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultadoPaso {
    pub id: String,
    pub titulo: String,
    pub estado: EstadoResultado,
    pub mensaje: String,
}

impl ResultadoPaso {
    pub fn cancelado(paso: &PasoEjecutable) -> Self {
        Self {
            id: paso.id.clone(),
            titulo: paso.titulo.clone(),
            estado: EstadoResultado::Cancelado,
            mensaje: "No se ejecutó: ejecución cancelada antes de este paso.".into(),
        }
    }
}

/// Ejecuta los pasos en orden. `ejecutar` debe revalidar sus objetivos justo
/// antes de actuar. Un fallo no borra los resultados anteriores y los pasos
/// restantes se marcan como cancelados si se activó la señal entre pasos.
pub fn ejecutar_plan<F, A>(
    pasos: &[PasoEjecutable],
    cancelado: &AtomicBool,
    en_curso: &AtomicUsize,
    mut ejecutar: F,
    mut avisar: A,
) -> Vec<ResultadoPaso>
where
    F: FnMut(&PasoEjecutable) -> Result<String, String>,
    A: FnMut(&ResultadoPaso),
{
    let mut resultados = Vec::with_capacity(pasos.len());
    for (indice, paso) in pasos.iter().enumerate() {
        en_curso.store(indice, Ordering::Relaxed);
        let resultado = if cancelado.load(Ordering::Relaxed) {
            ResultadoPaso::cancelado(paso)
        } else {
            let estado = match ejecutar(paso) {
                Ok(mensaje) if !mensaje.trim().is_empty() => (EstadoResultado::Exito, mensaje),
                Ok(_) => (
                    EstadoResultado::Fallido,
                    "La operación terminó sin un resultado verificable.".into(),
                ),
                Err(mensaje) if !mensaje.trim().is_empty() => (EstadoResultado::Fallido, mensaje),
                Err(_) => (
                    EstadoResultado::Fallido,
                    "La operación falló sin detalle adicional.".into(),
                ),
            };
            ResultadoPaso {
                id: paso.id.clone(),
                titulo: paso.titulo.clone(),
                estado: estado.0,
                mensaje: estado.1,
            }
        };
        avisar(&resultado);
        resultados.push(resultado);
    }
    en_curso.store(SIN_PASO, Ordering::Relaxed);
    resultados
}

/// Rechaza planes vacíos para que la interfaz no confirme acciones sin efecto.
pub fn validar_plan(pasos: &[PasoEjecutable]) -> Result<(), String> {
    if pasos.is_empty() {
        Err("Selecciona al menos una acción compatible antes de aplicar.".into())
    } else if pasos
        .iter()
        .any(|p| p.id.trim().is_empty() || p.titulo.trim().is_empty())
    {
        Err("Hay una acción sin identificar; vuelve a preparar la selección.".into())
    } else {
        let mut ids = std::collections::HashSet::new();
        if pasos.iter().any(|p| !ids.insert(p.id.as_str())) {
            Err("Hay acciones duplicadas en la selección.".into())
        } else {
            Ok(())
        }
    }
}

pub struct PlanMantenimiento {
    pub fase: FaseOptimizacion,
    pub pasos: Vec<PasoEjecutable>,
    pub cancelar: Arc<AtomicBool>,
    pub en_curso: Arc<AtomicUsize>,
    rx: Option<Receiver<ResultadoPaso>>,
    pub resultados: Vec<ResultadoPaso>,
    pub terminado: bool,
    pub mensaje: String,
    /// Acciones marcadas por el usuario en la fase de selección.
    pub seleccion: std::collections::BTreeSet<String>,
    /// Confirmación explícita para acciones con pérdida de datos.
    pub confirmar: bool,
    /// Estado anterior de la selección que se puede restaurar tras un fallo.
    pub seleccion_previa: Option<Vec<PasoEjecutable>>,
}

impl Default for PlanMantenimiento {
    fn default() -> Self {
        Self {
            fase: FaseOptimizacion::Revision,
            pasos: Vec::new(),
            cancelar: Arc::new(AtomicBool::new(false)),
            en_curso: Arc::new(AtomicUsize::new(SIN_PASO)),
            rx: None,
            resultados: Vec::new(),
            terminado: false,
            mensaje: String::new(),
            seleccion: std::collections::BTreeSet::new(),
            confirmar: false,
            seleccion_previa: None,
        }
    }
}

impl PlanMantenimiento {
    pub fn ocupado(&self) -> bool {
        self.rx.is_some()
    }

    /// Prepara el plan pendiente y guarda la selección anterior para poder
    /// volver a ella sin perderla si la ejecución se cancela o falla.
    pub fn preparar(&mut self, pasos: Vec<PasoEjecutable>) {
        if self.ocupado() {
            return;
        }
        if !self.pasos.is_empty() && self.pasos != pasos {
            self.seleccion_previa = Some(std::mem::replace(&mut self.pasos, pasos));
        } else {
            self.pasos = pasos;
        }
        self.resultados.clear();
        self.terminado = false;
        self.mensaje.clear();
        self.confirmar = false;
        self.cancelar.store(false, Ordering::Relaxed);
        self.en_curso.store(SIN_PASO, Ordering::Relaxed);
    }

    pub fn restaurar_seleccion(&mut self) -> bool {
        if self.ocupado() {
            return false;
        }
        if let Some(previa) = self.seleccion_previa.take() {
            self.pasos = previa;
            self.resultados.clear();
            self.terminado = false;
            self.fase = FaseOptimizacion::Seleccion;
            true
        } else {
            false
        }
    }

    /// Inicia el plan si hay pasos válidos y no hay otra ejecución activa.
    pub fn iniciar<F>(&mut self, pasos: Vec<PasoEjecutable>, trabajo: F) -> Result<(), String>
    where
        F: FnMut(&PasoEjecutable) -> Result<String, String> + Send + 'static,
    {
        if self.ocupado() {
            return Err("Ya hay una aplicación en curso. Espera a que termine o ciérrala.".into());
        }
        validar_plan(&pasos)?;
        self.pasos = pasos.clone();
        self.resultados.clear();
        self.terminado = false;
        self.mensaje.clear();
        self.confirmar = false;
        self.cancelar = Arc::new(AtomicBool::new(false));
        self.en_curso = Arc::new(AtomicUsize::new(SIN_PASO));
        let (tx, rx) = mpsc::channel();
        let cancelado = Arc::clone(&self.cancelar);
        let en_curso = Arc::clone(&self.en_curso);
        super::trabajos::ejecutar(move || {
            ejecutar_plan(&pasos, &cancelado, &en_curso, trabajo, |resultado| {
                let _ = tx.send(resultado.clone());
            });
        });
        self.rx = Some(rx);
        self.fase = FaseOptimizacion::Ejecucion;
        Ok(())
    }

    pub fn cancelar(&self) {
        if self.ocupado() {
            self.cancelar.store(true, Ordering::Relaxed);
        }
    }

    pub fn cancelado(&self) -> bool {
        self.cancelar.load(Ordering::Relaxed)
    }

    pub fn indice_en_curso(&self) -> Option<usize> {
        let indice = self.en_curso.load(Ordering::Relaxed);
        (indice != SIN_PASO && indice < self.pasos.len()).then_some(indice)
    }

    /// Recoge solo resultados nuevos, sin duplicarlos, y cierra la ejecución
    /// cuando el canal termina. Si el trabajador se interrumpió sin completar
    /// todos los pasos, los ausentes quedan como fallidos visibles.
    pub fn recibir(&mut self) -> Vec<ResultadoPaso> {
        let mut nuevos = Vec::new();
        let mut cerrar = false;
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(resultado) => {
                        if !self.resultados.iter().any(|r| r.id == resultado.id) {
                            self.resultados.push(resultado.clone());
                            nuevos.push(resultado);
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        cerrar = true;
                        break;
                    }
                }
            }
        }
        if cerrar {
            self.rx = None;
            self.terminado = true;
            for paso in &self.pasos {
                if !self.resultados.iter().any(|r| r.id == paso.id) {
                    let resultado = ResultadoPaso {
                        id: paso.id.clone(),
                        titulo: paso.titulo.clone(),
                        estado: EstadoResultado::Fallido,
                        mensaje: "La ejecución se interrumpió antes de completar este paso.".into(),
                    };
                    self.resultados.push(resultado.clone());
                    nuevos.push(resultado);
                }
            }
            self.fase = FaseOptimizacion::Resultado;
        }
        nuevos
    }

    pub fn reiniciar_flujo(&mut self) {
        if self.ocupado() {
            return;
        }
        self.fase = FaseOptimizacion::Revision;
        self.resultados.clear();
        self.terminado = false;
        self.mensaje.clear();
        self.confirmar = false;
        self.seleccion.clear();
        self.en_curso.store(SIN_PASO, Ordering::Relaxed);
        self.cancelar.store(false, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::time::Duration;

    fn paso(id: &str, titulo: &str) -> PasoEjecutable {
        PasoEjecutable {
            id: id.into(),
            titulo: titulo.into(),
            detalle: String::new(),
        }
    }

    #[test]
    fn plan_vacio_o_duplicado_se_rechaza() {
        assert!(validar_plan(&[]).is_err());
        assert!(validar_plan(&[paso("ram", "Memoria"), paso("ram", "Memoria otra vez")]).is_err());
        assert!(validar_plan(&[paso("", "Sin id")]).is_err());
        assert!(validar_plan(&[paso("dns", "DNS")]).is_ok());
    }

    #[test]
    fn recorrido_completo_con_fallo_parcial_conserva_resultados() {
        let pasos = vec![
            paso("ram", "Liberar memoria"),
            paso("disco", "Limpiar temporales"),
            paso("dns", "Vaciar caché DNS"),
        ];
        let cancelado = AtomicBool::new(false);
        let en_curso = AtomicUsize::new(SIN_PASO);
        let mut orden = Vec::new();
        let mut avisos = Vec::new();
        let resultados = ejecutar_plan(
            &pasos,
            &cancelado,
            &en_curso,
            |p| {
                orden.push(p.id.clone());
                match p.id.as_str() {
                    "ram" => Ok("2 aplicaciones ajustadas; lectura posterior a 2 s".into()),
                    "disco" => Err("1 archivo cambió y no se eliminó".into()),
                    _ => Ok("Caché vaciada y comprobada".into()),
                }
            },
            |r| avisos.push(r.id.clone()),
        );
        assert_eq!(orden, ["ram", "disco", "dns"]);
        assert_eq!(resultados.len(), 3);
        assert_eq!(avisos, ["ram", "disco", "dns"]);
        assert_eq!(resultados[0].estado, EstadoResultado::Exito);
        assert_eq!(resultados[1].estado, EstadoResultado::Fallido);
        assert_eq!(resultados[2].estado, EstadoResultado::Exito);
        assert!(resultados[0].mensaje.contains("2 s"));
        assert!(resultados[1].mensaje.contains("cambió"));
        assert_eq!(en_curso.load(Ordering::Relaxed), SIN_PASO);
    }

    #[test]
    fn cancelacion_entre_pasos_no_ejecuta_los_siguientes() {
        let pasos = vec![
            paso("uno", "Primero"),
            paso("dos", "Segundo"),
            paso("tres", "Tercero"),
        ];
        let cancelado = AtomicBool::new(false);
        let en_curso = AtomicUsize::new(SIN_PASO);
        let mut ejecutados = Vec::new();
        let resultados = ejecutar_plan(
            &pasos,
            &cancelado,
            &en_curso,
            |p| {
                ejecutados.push(p.id.clone());
                if p.id == "uno" {
                    cancelado.store(true, Ordering::Relaxed);
                }
                Ok("hecho".into())
            },
            |_| {},
        );
        assert_eq!(ejecutados, ["uno"]);
        assert_eq!(resultados[0].estado, EstadoResultado::Exito);
        assert_eq!(resultados[1].estado, EstadoResultado::Cancelado);
        assert_eq!(resultados[2].estado, EstadoResultado::Cancelado);
        assert_eq!(resultados.len(), pasos.len());
    }

    #[test]
    fn exito_vacio_no_se_presenta_como_completado() {
        let pasos = vec![paso("dns", "DNS")];
        let cancelado = AtomicBool::new(false);
        let en_curso = AtomicUsize::new(SIN_PASO);
        let resultados = ejecutar_plan(&pasos, &cancelado, &en_curso, |_| Ok("   ".into()), |_| {});
        assert_eq!(resultados[0].estado, EstadoResultado::Fallido);
        assert!(resultados[0].mensaje.contains("sin un resultado"));
    }

    #[test]
    fn revalidacion_antes_de_actuar_marca_fallo_sin_borrar_lo_anterior() {
        let pasos = vec![paso("disco", "Disco"), paso("dns", "DNS")];
        let cancelado = AtomicBool::new(false);
        let en_curso = AtomicUsize::new(SIN_PASO);
        // Simula un objetivo que cambia justo después de preparar el plan.
        let mut sigue_existiendo = true;
        let resultados = ejecutar_plan(
            &pasos,
            &cancelado,
            &en_curso,
            |p| {
                if p.id == "disco" {
                    sigue_existiendo = false;
                    Ok("Archivo eliminado y verificado".into())
                } else if sigue_existiendo {
                    Ok("DNS comprobado".into())
                } else {
                    Err("El objetivo cambió antes de actuar; no se modificó".into())
                }
            },
            |_| {},
        );
        assert_eq!(resultados[0].estado, EstadoResultado::Exito);
        assert_eq!(resultados[1].estado, EstadoResultado::Fallido);
        assert_eq!(resultados.len(), 2);
    }

    #[test]
    fn recibir_no_duplica_resultados_y_cierra_sin_exitos_inventados() {
        let mut plan = PlanMantenimiento::default();
        plan.preparar(vec![paso("uno", "Uno"), paso("dos", "Dos")]);
        plan.iniciar(vec![paso("uno", "Uno"), paso("dos", "Dos")], |p| {
            if p.id == "uno" {
                Ok("Primer paso completado".into())
            } else {
                Err("Segundo paso falló".into())
            }
        })
        .unwrap();
        let mut todos = Vec::new();
        for _ in 0..200 {
            todos.extend(plan.recibir());
            if plan.terminado {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(plan.terminado);
        let mut ids: Vec<_> = todos.iter().map(|r| r.id.clone()).collect();
        ids.sort();
        assert_eq!(ids, ["dos", "uno"]);
        assert_eq!(plan.resultados.len(), 2);
        // Una segunda recogida no vuelve a entregar los mismos resultados.
        assert!(plan.recibir().is_empty());
        assert_eq!(plan.fase, FaseOptimizacion::Resultado);
    }

    #[test]
    fn restaurar_seleccion_previa_no_pierde_el_plan_anterior() {
        let mut plan = PlanMantenimiento::default();
        plan.preparar(vec![paso("ram", "Memoria")]);
        plan.preparar(vec![paso("dns", "DNS")]);
        plan.fase = FaseOptimizacion::Resultado;
        assert!(plan.restaurar_seleccion());
        assert_eq!(plan.pasos[0].id, "ram");
        assert_eq!(plan.fase, FaseOptimizacion::Seleccion);
        assert!(plan.resultados.is_empty());
        assert!(!plan.restaurar_seleccion());
    }
}
