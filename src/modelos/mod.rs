#[derive(Default)]
pub struct Centro {
    pub revision_procesos: crate::sistema::motores::revision::RevisionProcesos,
    pub modulos: crate::sistema::motores::inspeccion::Consulta,
    pub diagnostico: crate::sistema::diagnostico::Diagnostico,
    pub foto_ram: Option<crate::sistema::memoria::Instantanea>,
    pub compromiso: Option<(u64, u64, u64)>,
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
    pub modelo_cpu: String,
    pub gpu: String,
    pub actividad_gpu: bool,
    pub firmware: Vec<(String, String)>,
    pub mensaje: String,
    pub ahorro: bool,
    pub claro: bool,
    pub tema_windows: bool,
    pub cpu_sostenida: std::collections::HashMap<(u32, u64), u8>,
    pub reducir_movimiento: bool,
    pub red_local: crate::sistema::conectividad::Local,

    pub perfil: crate::sistema::perfiles::Perfil,
    pub historial: crate::sistema::historial::Historial,
    pub arranque_ms: Option<u64>,
    pub historial_bateria: std::collections::VecDeque<(u8, bool)>,
    /// Recurso seleccionado en el gráfico histórico de Inicio (CPU, RAM, GPU o red).
    pub recurso_grafico: usize,
    pub instantes: std::collections::VecDeque<std::time::Instant>,
    pub mostrar_limpieza: bool,
    pub seccion_hardware: usize,
    pub seccion_preferencias: usize,
    pub seccion_internet: usize,
    pub seccion_procesos: usize,
}

impl Centro {
    pub fn cargar() -> Self {
        let mut datos = Self {
            limite: 85,
            tema_windows: true,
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
            datos.tema_windows = campos.next() == Some("1");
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
                u8::from(self.tema_windows),
            ),
        ) {
            Ok(()) => "Preferencias guardadas".into(),
            Err(e) => format!("No se pudo guardar: {e}"),
        };
    }

    fn revisar_ajustes(&mut self, s: &crate::sistema::muestreo::Lectura) {
        let Some(pid) = self
            .prioridad
            .as_ref()
            .map(|p| p.pid)
            .or_else(|| self.eficiencia.as_ref().map(|p| p.pid))
        else {
            return;
        };
        if s.minimizadas.contains(&pid) {
            return;
        }
        let ok = if let Some(p) = &self.prioridad {
            p.finalizada() || p.restaurar()
        } else {
            self.eficiencia
                .as_ref()
                .is_some_and(|e| e.finalizada() || e.restaurar())
        };
        if ok {
            self.prioridad = None;
            self.eficiencia = None;
            self.ajuste =
                format!("Ajuste retirado del PID {pid}. Ya no se detecta una ventana minimizada.");
            self.historial
                .registrar("Fin del ajuste temporal", &self.ajuste, "", "", 0, false);
        } else {
            self.ajuste = format!(
                "Windows no confirmó la restauración del PID {pid}. Se volverá a intentar."
            );
        }
    }

    pub fn evaluar_muestra(
        &mut self,
        s: &crate::sistema::muestreo::Lectura,
        ahora: std::time::Instant,
    ) {
        self.revisar_ajustes(s);
        self.asistente
            .tareas
            .seguir(ahora, s.disponible, &mut self.historial);
        let ahora_unix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let apto = |p: &crate::sistema::muestreo::Proceso| {
            crate::sistema::motores::candidato_cpu(
                s.minimizadas.contains(&p.pid.as_u32()),
                p.inicio,
                p.cpu,
                p.lectura == 0 && p.escritura == 0,
                ahora_unix,
            ) && crate::sistema::inicio::permitida("", &p.nombre.to_string_lossy())
        };
        let sostenida = &mut self.cpu_sostenida;
        sostenida.retain(|(pid, inicio), _| {
            s.minimizadas.contains(pid)
                && s.procesos
                    .get(&sysinfo::Pid::from_u32(*pid))
                    .is_some_and(|p| p.inicio == *inicio && apto(p))
        });
        for p in s.procesos.values().filter(|p| apto(p)) {
            let n = sostenida.entry((p.pid.as_u32(), p.inicio)).or_default();
            *n = n.saturating_add(1);
        }
        if self.asistente.tareas.vigilancia.solicitada
            && let Some(r) = self.asistente.actual
        {
            self.revision_procesos.medir(s, r.cantidad, sostenida);
        }
        let presion = crate::sistema::impulso::presion(s.total, s.disponible);
        let t = &mut self.asistente.tareas;
        if t.vigilancia.solicitada
            && let Some(r) = self.asistente.actual.filter(|r| r.cantidad == 5)
        {
            t.vigilancia.solicitada = false;
            self.revision_procesos.completar(r, s, self.limite);
            t.vigilancia.resumen = if presion || r.ram >= 85. {
                "Memoria bajo presión. Revisa los procesos antes de liberar RAM."
            } else if r.libre.is_some_and(|b| b < 5_000_000_000) {
                "Queda poco espacio. Revisa la limpieza antes de borrar archivos."
            } else if r.cpu >= self.limite as f32 {
                "CPU elevada. Revisa los procesos para identificar la carga."
            } else {
                "No se necesitan ajustes de memoria. No se modificó el equipo."
            }
            .into();
        }
    }

    pub fn registrar(&mut self, cpu: f32, ram: f32) {
        self.registrar_en(cpu, ram, std::time::Instant::now());
    }

    /// Variante con reloj explícito para pruebas deterministas.
    pub fn registrar_en(&mut self, cpu: f32, ram: f32, ahora: std::time::Instant) {
        for (nombre, valor, alerta) in [
            ("CPU", cpu, &mut self.alerta_cpu),
            ("RAM", ram, &mut self.alerta_ram),
        ] {
            if alerta.actualizar_en_instante(valor, self.limite, ahora) {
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

/// Tiempo mínimo que una condición debe sostenerse antes de activar o retirar un aviso.
pub const DURACION_MINIMA_ALERTA: std::time::Duration = std::time::Duration::from_secs(5);
/// Margen de histéresis por debajo del límite para retirar un aviso activo.
pub const HISTERESIS_ALERTA: f32 = 5.0;
/// Tiempo mínimo entre dos activaciones del mismo recurso para evitar avisos repetidos.
pub const ENFRIAMIENTO_ALERTA: std::time::Duration = std::time::Duration::from_secs(30);

#[derive(Default)]
pub struct Alerta {
    pub activa: bool,
    limite: u8,
    condicion_desde: Option<std::time::Instant>,
    ultima_activacion: Option<std::time::Instant>,
}
impl Alerta {
    /// Un aviso solo cambia si la condición se sostiene durante el tiempo mínimo;
    /// la recuperación exige histéresis y una nueva activación espera al enfriamiento.
    pub fn actualizar_en_instante(
        &mut self,
        valor: f32,
        limite: u8,
        ahora: std::time::Instant,
    ) -> bool {
        self.actualizar_con_reloj(
            valor,
            limite,
            ahora,
            DURACION_MINIMA_ALERTA,
            ENFRIAMIENTO_ALERTA,
        )
    }

    pub fn actualizar_con_reloj(
        &mut self,
        valor: f32,
        limite: u8,
        ahora: std::time::Instant,
        duracion_minima: std::time::Duration,
        enfriamiento: std::time::Duration,
    ) -> bool {
        if self.limite != limite {
            self.limite = limite;
            self.condicion_desde = None;
        }
        let cumple = if self.activa {
            valor <= f32::from(limite) - HISTERESIS_ALERTA
        } else {
            valor >= f32::from(limite)
        };
        if !cumple {
            self.condicion_desde = None;
            return false;
        }
        let desde = *self.condicion_desde.get_or_insert(ahora);
        if ahora.saturating_duration_since(desde) < duracion_minima {
            return false;
        }
        self.condicion_desde = None;
        if self.activa {
            self.activa = false;
            return true;
        }
        if self
            .ultima_activacion
            .is_some_and(|anterior| ahora.saturating_duration_since(anterior) < enfriamiento)
        {
            return false;
        }
        self.activa = true;
        self.ultima_activacion = Some(ahora);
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
        use std::time::Duration;
        let base = std::time::Instant::now();
        let mut c = Centro {
            limite: 85,
            ..Default::default()
        };
        // Un pico corto intermitente no dispara alertas.
        for s in 0..3 {
            c.registrar_en(86., 70., base + Duration::from_secs(s * 2));
            c.registrar_en(83., 90., base + Duration::from_secs(s * 2 + 1));
        }
        assert!(c.avisos.is_empty());
        assert!(!c.alerta_cpu.activa && !c.alerta_ram.activa);
        // Cinco segundos sostenidos sí activan CPU; RAM baja no.
        for s in 10..16 {
            c.registrar_en(85., 65., base + Duration::from_secs(s));
        }
        assert!(c.alerta_cpu.activa && !c.alerta_ram.activa);
        assert_eq!(c.avisos.len(), 1);
        // La histéresis mantiene el aviso dentro de la banda 80..85.
        for s in 15..22 {
            c.registrar_en(81., 70., base + Duration::from_secs(s));
        }
        assert!(c.alerta_cpu.activa);
        assert_eq!(c.avisos.len(), 1);
        // Recuperación sostenida por debajo del límite menos histéresis.
        for s in 22..29 {
            c.registrar_en(79., 70., base + Duration::from_secs(s));
        }
        assert!(!c.alerta_cpu.activa);
        assert_eq!(c.avisos.len(), 2);
    }

    #[test]
    fn alerta_no_repite_aviso_cada_segundo_y_respeta_enfriamiento() {
        use std::time::Duration;
        let base = std::time::Instant::now();
        let mut a = Alerta::default();
        // Ocho segundos por encima del límite: solo una activación.
        let mut avisos = 0;
        for s in 0..9 {
            if a.actualizar_con_reloj(
                90.,
                85,
                base + Duration::from_secs(s),
                Duration::from_secs(5),
                Duration::from_secs(30),
            ) {
                avisos += 1;
            }
        }
        assert!(a.activa);
        assert_eq!(avisos, 1);
        // Recuperación a los 5 s de bajar del límite menos histéresis.
        for s in 9..16 {
            if a.actualizar_con_reloj(
                75.,
                85,
                base + Duration::from_secs(s),
                Duration::from_secs(5),
                Duration::from_secs(30),
            ) {
                avisos += 1;
            }
        }
        assert!(!a.activa);
        assert_eq!(avisos, 2);
        // Nuevo pico dentro del enfriamiento de 30 s: no se vuelve a avisar.
        for s in 16..25 {
            if a.actualizar_con_reloj(
                95.,
                85,
                base + Duration::from_secs(s),
                Duration::from_secs(5),
                Duration::from_secs(30),
            ) {
                avisos += 1;
            }
        }
        assert!(!a.activa);
        assert_eq!(avisos, 2);
        // Pasado el enfriamiento y sostenido 5 s, se activa una sola vez más.
        for s in 45..56 {
            if a.actualizar_con_reloj(
                95.,
                85,
                base + Duration::from_secs(s),
                Duration::from_secs(5),
                Duration::from_secs(30),
            ) {
                avisos += 1;
            }
        }
        assert!(a.activa);
        assert_eq!(avisos, 3);
    }

    #[test]
    fn cambiar_limite_reinicia_confirmacion() {
        use std::time::Duration;
        let base = std::time::Instant::now();
        let mut a = Alerta::default();
        for (s, limite) in [
            (0, 85),
            (1, 85),
            (2, 90),
            (3, 90),
            (4, 90),
            (5, 90),
            (6, 90),
            (7, 90),
            (8, 90),
        ] {
            let aviso = a.actualizar_en_instante(95., limite, base + Duration::from_secs(s));
            if limite == 85 {
                assert!(!aviso);
            }
        }
        assert!(a.activa);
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
