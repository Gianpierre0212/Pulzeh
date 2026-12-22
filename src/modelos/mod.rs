#[derive(Default)]
pub struct Centro {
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
}

impl Centro {
    pub fn cargar() -> Self {
        let mut datos = Self {
            limite: 85,
            ..Default::default()
        };
        if let Ok(texto) = std::fs::read_to_string(Self::ruta()) {
            let mut campos = texto.split_whitespace();
            datos.limite = campos
                .next()
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(85)
                .clamp(50, 100);
            datos.ahorro = campos.next() == Some("1");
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
            format!("{} {}", self.limite, u8::from(self.ahorro)),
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
    Centro,
}
