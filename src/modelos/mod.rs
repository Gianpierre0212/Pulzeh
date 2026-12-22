#[derive(Default)]
pub struct Centro {
    pub utilidades: crate::sistema::utilidades::Utilidades,
    pub tabla: TablaProcesos,
    pub asistente: crate::sistema::asistente::Asistente,
    pub prioridad: Option<crate::sistema::rendimiento::Prioridad>,
    pub ajuste: String,
    pub enfocar_detalle: bool,
    pub seleccionado: Option<(u32, u64)>,
    pub motor: Option<f32>,
    pub historial_gpu: Vec<f32>,
    pub red: std::collections::VecDeque<(f64, f64)>,
    pub ultima: String,
    pub solo_red: bool,
    pub pagina: usize,

    pub limite: u8,
    pub avisos: std::collections::VecDeque<String>,
    pub alto: bool,
    pub orden: usize,
    pub inverso: bool,
    pub gpu: String,
    pub mensaje: String,
    pub ahorro: bool,
    pub claro: bool,
    pub reducir_movimiento: bool,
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
        }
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
                "{} {} {} {}",
                self.limite,
                u8::from(self.ahorro),
                u8::from(self.claro),
                u8::from(self.reducir_movimiento)
            ),
        ) {
            Ok(()) => "Preferencias guardadas".into(),
            Err(e) => format!("No se pudo guardar: {e}"),
        };
    }

    pub fn registrar(&mut self, cpu: f32, ram: f32) {
        let alto = cpu.max(ram) >= self.limite as f32;
        if alto != self.alto {
            self.alto = alto;
            let estado = if alto {
                "Umbral alcanzado"
            } else {
                "Recuperación"
            };
            let t = sysinfo::System::uptime();
            self.avisos.push_front(format!("Equipo encendido {} h {:02} min {:02} s · {estado} · CPU {cpu:.1}% · RAM {ram:.1}%",t/3600,t/60%60,t%60));
            self.avisos.truncate(50);
        }
    }
}
/// Representa las pantallas principales de PULZEH.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Vista {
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
