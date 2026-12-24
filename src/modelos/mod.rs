#[derive(Default)]
pub struct Centro {
    pub cerrar: Option<(u32, u64)>,
    pub utilidades: crate::sistema::utilidades::Utilidades,
    pub tabla: TablaProcesos,
    pub asistente: crate::sistema::asistente::Asistente,
    pub prioridad: Option<crate::sistema::rendimiento::Prioridad>,
    pub eficiencia: Option<crate::sistema::rendimiento::Eficiencia>,
    pub ajuste: String,
    pub enfocar_detalle: bool,
    pub seleccionado: Option<(u32, u64)>,
    /// Ruta del ejecutable cacheada solo para el proceso seleccionado.
    pub ruta_seleccionada: Option<(u32, u64, Option<String>)>,
    /// Hilos, handles, prioridad, memoria y firma cacheados para el detalle.
    pub detalle_rx:
        Option<std::sync::mpsc::Receiver<(u32, u64, crate::sistema::procesos::DetalleProceso)>>,
    pub detalle_seleccionado: Option<(u32, u64, crate::sistema::procesos::DetalleProceso)>,
    /// Último estado de batería consultado (solo se rellena en portátiles).
    pub bateria: Option<crate::sistema::energia::Bateria>,
    pub gpu_pid: std::collections::HashMap<u32, f32>,
    pub motor: Option<f32>,
    pub historial_gpu: std::collections::VecDeque<f32>,
    pub red: std::collections::VecDeque<(f64, f64)>,
    pub ultima: String,
    pub solo_red: bool,
    pub pagina: usize,

    pub limite: u8,
    pub avisos: std::collections::VecDeque<String>,
    pub alerta_cpu: Alerta,
    pub alerta_ram: Alerta,
    pub orden: usize,
    pub inverso: bool,
    pub gpu: String,
    pub firmware: Vec<(String, String)>,
    pub mensaje: String,
    pub ahorro: bool,
    pub claro: bool,
    pub reducir_movimiento: bool,
    pub red_local: crate::sistema::conectividad::Local,
    pub plan: Option<[bool; 7]>,
    pub perfil: crate::sistema::perfiles::Perfil,
    pub historial: crate::sistema::historial::Historial,
    pub arranque_ms: Option<u64>,
    pub historial_bateria: std::collections::VecDeque<(u8, bool)>,
}

impl Centro {
    pub fn cargar() -> Self {
        let mut datos = Self {
            limite: 85,
            ..Default::default()
        };
        datos.asistente.dias = 7;
        if let Ok(texto) = std::fs::read_to_string(Self::ruta()) {
            let mut campos = texto.split_whitespace();
            datos.limite = campos
                .next()
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(85)
                .clamp(50, 100);
            datos.ahorro = campos.next() == Some("1");
            datos.claro = campos.next() == Some("1");
            datos.reducir_movimiento = campos.next() == Some("1");
            datos.perfil = crate::sistema::perfiles::Perfil::desde_indice(
                campos
                    .next()
                    .and_then(|v| v.parse::<u8>().ok())
                    .unwrap_or(0),
            );
        }
        if let Some(bits) = std::fs::read_to_string(Self::ruta())
            .ok()
            .and_then(|t| t.split_whitespace().nth(5)?.parse::<u8>().ok())
        {
            datos.plan = Some(std::array::from_fn(|n| bits & (1 << n) != 0));
        }
        datos.historial = crate::sistema::historial::Historial::cargar();
        datos
    }

    fn ruta() -> std::path::PathBuf {
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
            .join("Pulzeh-preferencias.txt")
    }

    pub fn guardar(&mut self) {
        self.mensaje = match std::fs::write(
            Self::ruta(),
            format!(
                "{} {} {} {} {} {}",
                self.limite,
                u8::from(self.ahorro),
                u8::from(self.claro),
                u8::from(self.reducir_movimiento),
                self.perfil.indice(),
                self.plan
                    .unwrap_or_else(|| self.perfil.acciones())
                    .iter()
                    .enumerate()
                    .fold(0u8, |v, (i, b)| v | (u8::from(*b) << i))
            ),
        ) {
            Ok(()) => "Preferencias guardadas".into(),
            Err(e) => format!("No se pudo guardar: {e}"),
        };
    }

    pub fn registrar(&mut self, cpu: f32, ram: f32) {
        for (nombre, valor, alerta) in [
            ("CPU", cpu, &mut self.alerta_cpu),
            ("RAM", ram, &mut self.alerta_ram),
        ] {
            if alerta.actualizar(valor, self.limite) {
                let estado = if alerta.activa {
                    "Uso alto"
                } else {
                    "Recuperación"
                };
                let t = sysinfo::System::uptime();
                self.avisos.push_front(format!(
                    "Equipo encendido {} h {:02} min {:02} s · {estado} · {nombre} {valor:.1}%",
                    t / 3600,
                    t / 60 % 60,
                    t % 60
                ));
                self.avisos.truncate(50);
            }
        }
    }
}

#[derive(Default)]
pub struct Alerta {
    pub activa: bool,
    seguidas: u8,
    limite: u8,
}
impl Alerta {
    // Cada recurso confirma sus propios cambios. El margen evita parpadeos cerca del límite.
    fn actualizar(&mut self, valor: f32, limite: u8) -> bool {
        if self.limite != limite {
            self.limite = limite;
            self.seguidas = 0;
        }
        let cambiar = if self.activa {
            valor <= f32::from(limite) - 5.
        } else {
            valor >= f32::from(limite)
        };
        if !cambiar {
            self.seguidas = 0;
            return false;
        }
        self.seguidas += 1;
        if self.seguidas < 3 {
            return false;
        }
        self.seguidas = 0;
        self.activa = !self.activa;
        true
    }
}
/// Representa las pantallas principales de PULZEH.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Vista {
    Optimizar,
    Internet,
    Inicio,
    Dashboard,
    Hardware,
    Procesos,
    Espacio,
    Utilidades,
    Centro,
}

type ClaveProceso = (sysinfo::Pid, u64);

#[derive(Default)]
pub struct TablaProcesos {
    pub fija: bool,
    pub sobre_filas: bool,
    pub filas: Vec<ClaveProceso>,
    pub criterio: (usize, bool, bool),
    pub busqueda: String,
    pub muestra: Option<std::time::Instant>,
    pub ultimo_orden: Option<std::time::Instant>,
    pub tcp: std::collections::HashMap<u32, usize>,
}

// Los procesos recién iniciados se agregan al final aunque reutilicen otro PID.
pub fn orden_estable(
    previas: &[ClaveProceso],
    actuales: Vec<ClaveProceso>,
    reordenar: bool,
) -> Vec<ClaveProceso> {
    if reordenar {
        return actuales;
    }
    let mut pendientes: std::collections::HashSet<_> = actuales.iter().copied().collect();
    let mut filas: Vec<_> = previas
        .iter()
        .copied()
        .filter(|c| pendientes.remove(c))
        .collect();
    filas.extend(actuales.into_iter().filter(|c| pendientes.contains(c)));
    filas
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn alertas_independientes_y_estables() {
        let mut c = Centro {
            limite: 85,
            ..Default::default()
        };
        for _ in 0..5 {
            c.registrar(86., 70.);
            c.registrar(83., 90.);
        }
        assert!(c.avisos.is_empty());
        for _ in 0..3 {
            c.registrar(85., 65.);
        }
        assert!(c.alerta_cpu.activa && !c.alerta_ram.activa);
        for n in [84., 85., 81., 79., 79., 83., 80., 80.] {
            c.registrar(n, 70.);
        }
        assert_eq!(c.avisos.len(), 1);
        c.registrar(80., 70.);
        assert!(!c.alerta_cpu.activa);
        assert_eq!(c.avisos.len(), 2);
    }
    #[test]
    fn cambiar_limite_reinicia_confirmacion() {
        let mut a = Alerta::default();
        for limite in [85, 85, 90, 90] {
            assert!(!a.actualizar(95., limite));
        }
        assert!(a.actualizar(95., 90));
    }
    #[test]
    fn estabiliza_altas_bajas_y_pid_reutilizado() {
        let a = (sysinfo::Pid::from_u32(12), 1);
        let b = (sysinfo::Pid::from_u32(13), 1);
        let c = (sysinfo::Pid::from_u32(14), 1);
        let nuevo = (a.0, 2);
        let anteriores = [a, b, c];
        let lote = vec![c, nuevo, b];
        assert_eq!(
            orden_estable(&anteriores, lote.clone(), false),
            [b, c, nuevo]
        );
        assert_eq!(orden_estable(&anteriores, lote, true), [c, nuevo, b]);
    }
}
