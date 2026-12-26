use eframe::egui;
use std::time::Instant;
use sysinfo::{Disks, Networks, System};

use crate::sistema::muestreo::{Lectura, Monitor, Pedido};
use crate::{interfaz, modelos, sistema};

type Inventario = (
    Option<(String, Vec<(String, String)>)>,
    Vec<sistema::hardware::DiscoFisico>,
);

pub struct AplicacionPulzeh {
    #[cfg(debug_assertions)]
    galeria: Option<crate::galeria::Galeria>,
    recorrido: Option<(Instant, usize)>,
    consultas_inventario: usize,
    logo_pulzeh: egui::TextureHandle,
    sistema: Lectura,
    monitor: Monitor,
    pendiente: bool,
    actualizar_disco: bool,
    nombre_sistema: String,
    version_sistema: String,
    estadisticas_red: sistema::red::EstadisticasRed,
    centro: modelos::Centro,
    motor: std::sync::mpsc::Receiver<Option<sistema::rendimiento::LecturaGpu>>,
    pausar_gpu: std::sync::Arc<std::sync::atomic::AtomicBool>,
    energia_rx: Option<std::sync::mpsc::Receiver<Option<sistema::energia::Bateria>>>,
    inventario: Option<std::sync::mpsc::Receiver<Inventario>>,
    discos: Disks,
    discos_fisicos: Vec<sistema::hardware::DiscoFisico>,
    ultima_actualizacion_hardware: Instant,
    ultima_actualizacion_disco: Instant,
    ultima_actualizacion_energia: Instant,
    // Indica la pantalla que está actualmente activa.
    vista_actual: modelos::Vista,
    filtro_procesos: String,

    // Cola acotada con las últimas mediciones de CPU para calcular un promedio.
    historial_cpu: std::collections::VecDeque<f32>,

    // Guarda los últimos porcentajes de memoria RAM sin desplazar el vector.
    historial_memoria: std::collections::VecDeque<f32>,

    // Guarda la última medición instantánea de CPU.
    uso_cpu_actual: f32,

    // Guarda el momento de la última actualización del sistema.
    ultima_actualizacion: Instant,
}

impl AplicacionPulzeh {
    pub fn nueva(contexto: &egui::Context) -> Self {
        // Decodificamos el logo PNG una vez y reutilizamos su textura en la barra lateral.
        let imagen_logo = eframe::icon_data::from_png_bytes(include_bytes!(
            "../assets/logos/pulzeh_logo_interfaz.png"
        ))
        .expect("El logo de PULZEH debe ser un PNG válido.");
        let color_logo = egui::ColorImage::from_rgba_unmultiplied(
            [imagen_logo.width as usize, imagen_logo.height as usize],
            &imagen_logo.rgba,
        );
        let logo_pulzeh =
            contexto.load_texture("logo_pulzeh", color_logo, egui::TextureOptions::LINEAR);

        let centro = modelos::Centro::cargar();
        // Solo los equipos con batería confirmada por Windows consultan energía.

        interfaz::estilos::aplicar(contexto, centro.claro);
        let mut sistema = System::new();
        sistema.refresh_cpu_all();
        sistema.refresh_memory();
        let redes = Networks::new_with_refreshed_list();
        let mut estadisticas_red = sistema::red::leer(&redes);
        sistema::red::enriquecer_desde_windows(&mut estadisticas_red);
        sistema::red::aplicar_resumen_fisico(&mut estadisticas_red);

        let discos = Disks::new_with_refreshed_list();
        let gpu = sistema::rendimiento::vigilar_gpu();

        Self {
            #[cfg(debug_assertions)]
            galeria: crate::galeria::Galeria::nueva(),
            recorrido: std::env::args()
                .any(|a| a == "--recorrido-prueba")
                .then(|| (Instant::now(), 0)),
            consultas_inventario: 0,
            centro,
            motor: gpu.recibir,
            pausar_gpu: gpu.pausar,
            energia_rx: Some(sistema::trabajos::ejecutar(sistema::energia::bateria)),
            inventario: None,
            logo_pulzeh,
            sistema: Lectura::tomar(&sistema, &sistema),
            monitor: Monitor::iniciar(contexto.clone(), sistema, redes),
            nombre_sistema: System::name().unwrap_or_default(),
            version_sistema: System::os_version().unwrap_or_default(),
            pendiente: false,
            actualizar_disco: false,
            estadisticas_red,
            // Indica la pantalla que está actualmente activa.
            vista_actual: modelos::Vista::Inicio,
            discos,
            discos_fisicos: Vec::new(),
            ultima_actualizacion_hardware: Instant::now(),
            ultima_actualizacion_disco: Instant::now(),
            ultima_actualizacion_energia: Instant::now(),
            filtro_procesos: String::new(),
            historial_cpu: std::collections::VecDeque::new(),
            historial_memoria: std::collections::VecDeque::new(),

            uso_cpu_actual: 0.0,
            ultima_actualizacion: Instant::now(),
        }
    }
}

impl eframe::App for AplicacionPulzeh {
    // Limita el ancho del atlas de fuentes en GPU. Los glifos se añaden bajo demanda.
    fn raw_input_hook(&mut self, _: &egui::Context, entrada: &mut egui::RawInput) {
        entrada.max_texture_side = Some(entrada.max_texture_side.unwrap_or(2048).min(2048));
    }

    fn update(&mut self, contexto: &egui::Context, _marco: &mut eframe::Frame) {
        #[cfg(debug_assertions)]
        if let Some(g) = &mut self.galeria {
            g.actualizar(contexto, &mut self.centro, &mut self.vista_actual);
        }
        // Recorrido de aceptación explícito. No ejecuta ninguna intervención.
        if let Some((inicio, paso)) = &mut self.recorrido {
            let seg = inicio.elapsed().as_secs();
            let (n, vista) = match seg {
                0..60 => (1, modelos::Vista::Inicio),
                60..120 => (2, modelos::Vista::Hardware),
                120..180 => (3, modelos::Vista::Dashboard),
                180..240 => (4, modelos::Vista::Procesos),
                240..280 => {
                    let i = (seg - 240) / 2;
                    (
                        5 + i as usize,
                        if i.is_multiple_of(2) {
                            modelos::Vista::Hardware
                        } else {
                            modelos::Vista::Inicio
                        },
                    )
                }
                280..310 => (25, modelos::Vista::Inicio),
                _ => {
                    contexto.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
            };
            if *paso != n {
                self.vista_actual = vista;
                *paso = n;
                if n == 25 {
                    contexto.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
            }
            contexto.request_repaint_after(std::time::Duration::from_secs(1));
        }
        if self.centro.arranque_ms.is_none() {
            self.centro.arranque_ms = sistema::procesos::tiempo_desde_arranque_ms();
        }
        let gpu_visible = matches!(
            self.vista_actual,
            modelos::Vista::Inicio
                | modelos::Vista::Dashboard
                | modelos::Vista::Hardware
                | modelos::Vista::Procesos
        ) && !contexto.input(|i| i.viewport().minimized.unwrap_or(false));
        self.pausar_gpu
            .store(!gpu_visible, std::sync::atomic::Ordering::Relaxed);
        if sistema::energia::es_portatil()
            && self.energia_rx.is_none()
            && self.ultima_actualizacion_energia.elapsed().as_secs() >= 5
        {
            self.energia_rx = Some(sistema::trabajos::ejecutar(sistema::energia::bateria));
            self.ultima_actualizacion_energia = Instant::now();
        }
        if let Some(bateria) = self.energia_rx.as_ref().and_then(|r| match r.try_recv() {
            Ok(v) => Some(v),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None),
            _ => None,
        }) {
            self.energia_rx = None;
            self.centro.bateria = bateria;
            if let Some(b) = &self.centro.bateria
                && let Some(porcentaje) = b.porcentaje
            {
                let serie = &mut self.centro.historial_bateria;
                if serie
                    .back()
                    .is_none_or(|(p, c)| *p != porcentaje || *c != b.conectado)
                {
                    serie.push_back((porcentaje, b.conectado));
                }
                while serie.len() > 240 {
                    serie.pop_front();
                }
            }
            self.ultima_actualizacion_energia = Instant::now();
        }
        let intervalo = self.centro.perfil.intervalo_segundos(self.centro.ahorro);
        self.actualizar_disco |= self
            .centro
            .utilidades
            .resultado_copia(&mut self.centro.historial);
        self.centro.asistente.recibir();
        // Los resultados llegan incluso si el usuario deja abierta otra vista.
        for resultado in self.centro.optimizacion.recibir() {
            if resultado.id == "disco" {
                self.actualizar_disco = true;
                self.centro.asistente.temporales = None;
            }
            if resultado.id == "ram" {
                self.centro.asistente.tareas.seleccion.clear();
            }
            self.centro.historial.registrar(
                &resultado.titulo,
                resultado.estado.etiqueta(),
                "",
                "",
                0,
                false,
            );
        }
        let termico = self.vista_actual == modelos::Vista::Hardware
            || (self.vista_actual == modelos::Vista::Inicio
                && self.centro.asistente.herramienta == Some(6));
        let tareas = &mut self.centro.asistente.tareas;
        // Una lectura física compartida para Hardware y Temperaturas. Los nombres de GPU se conservan.
        if termico
            && self.inventario.is_none()
            && tareas.hora.is_none_or(|t| t.elapsed().as_secs() >= 15)
        {
            let graficos = self.centro.gpu.is_empty();
            tareas.consulta = true;
            self.consultas_inventario += 1;
            self.inventario = Some(sistema::trabajos::ejecutar(move || {
                (
                    graficos.then(|| {
                        (
                            sistema::hardware::resumen_graficos(),
                            sistema::firmware::leer(),
                        )
                    }),
                    sistema::hardware::discos_fisicos(),
                )
            }));
        }
        if let Some(datos) = self.inventario.as_ref().and_then(|rx| match rx.try_recv() {
            Ok(v) => Some(Some(v)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None),
            _ => None,
        }) {
            self.inventario = None;
            tareas.consulta = false;
            tareas.hora = Some(Instant::now());
            let (graficos, discos) = datos.unwrap_or_default();
            if let Some(g) = graficos {
                self.centro.gpu = g.0;
                self.centro.firmware = g.1;
            }
            tareas.sensores = sistema::sensores::leer(&discos);
            self.discos_fisicos = discos;
        }
        if tareas.actualizar(&mut self.centro.historial) {
            self.actualizar_disco = true;
            self.centro.asistente.temporales = None;
            if self.centro.asistente.herramienta == Some(3) {
                self.centro.asistente.analizar();
            }
        }
        let tareas = &self.centro.asistente.tareas;
        if tareas.impulso.is_some()
            || tareas.borrando.is_some()
            || tareas.red.is_some()
            || tareas.consulta
        {
            contexto.request_repaint_after(std::time::Duration::from_millis(250));
        }
        if self.centro.asistente.pendiente.is_some() || self.centro.asistente.escaneo.is_some() {
            contexto.request_repaint_after(std::time::Duration::from_millis(150));
        }
        if let Ok(muestra) = self.monitor.recibir.try_recv() {
            self.pendiente = false;
            if let Some(d) = muestra.discos {
                self.discos = d;
            }
            self.sistema = muestra.datos;
            let uso_cpu = self.sistema.cpu;
            let lectura_red = muestra.red;
            let ahora = muestra.hora;
            let tiempo_transcurrido = ahora
                .duration_since(self.ultima_actualizacion)
                .as_secs_f64();
            let (descarga, subida) = sistema::red::calcular_velocidades(
                &self.estadisticas_red,
                &lectura_red,
                tiempo_transcurrido,
            );
            while let Ok(dato) = self.motor.try_recv() {
                let d = dato.unwrap_or_default();
                self.centro.motor = d.maximo;
                self.centro.gpu_pid = d.por_pid;
            }
            // Al volver de una pausa no extendemos la última lectura de GPU.
            if !gpu_visible {
                self.centro.motor = None;
                self.centro.gpu_pid.clear();
            }
            if let Some(valor) = self.centro.motor {
                let serie = &mut self.centro.historial_gpu;
                if serie.len() >= 60 {
                    serie.pop_front();
                }
                serie.push_back(valor);
            } else {
                self.centro.historial_gpu.clear();
            }
            self.centro.red.push_back((descarga, subida));
            if self.centro.red.len() > 60 {
                self.centro.red.pop_front();
            }
            let t = System::uptime();
            self.centro.ultima = format!("Activo {} h {:02} min", t / 3600, t / 60 % 60);
            self.estadisticas_red = sistema::red::EstadisticasRed {
                descarga_bytes_segundo: descarga,
                subida_bytes_segundo: subida,
                ..lectura_red
            };

            let porcentaje_memoria = self.sistema.porcentaje;

            // Conservamos las últimas 60 mediciones en una cola acotada.
            if self.historial_memoria.len() >= 60 {
                self.historial_memoria.pop_front();
            }
            self.historial_memoria.push_back(porcentaje_memoria);

            self.uso_cpu_actual = uso_cpu;
            self.centro.registrar(uso_cpu, porcentaje_memoria);
            self.centro
                .asistente
                .medir(uso_cpu, porcentaje_memoria, &self.discos);

            // Conservamos un minuto de mediciones para que el gráfico muestre contexto.
            if self.historial_cpu.len() >= 60 {
                self.historial_cpu.pop_front();
            }
            self.historial_cpu.push_back(uso_cpu);
            self.centro.instantes.push_back(ahora);
            if self.centro.instantes.len() > 60 {
                self.centro.instantes.pop_front();
            }

            // Reiniciamos el reloj para la siguiente actualización.
            self.ultima_actualizacion = ahora;
        }

        if !self.pendiente && self.ultima_actualizacion.elapsed().as_secs() >= intervalo {
            // Solo se refresca frecuencia/discos mientras Hardware está visible y
            // como máximo cada 10 s: el inventario estático ya está cacheado.
            let hardware = termico && self.ultima_actualizacion_hardware.elapsed().as_secs() >= 10;
            let espacio = self.vista_actual == modelos::Vista::Espacio
                && self.ultima_actualizacion_disco.elapsed().as_secs() >= 10;
            let disco = hardware
                || espacio
                || self.actualizar_disco
                || self
                    .centro
                    .asistente
                    .actual
                    .is_some_and(|r| r.cantidad == 4);

            if self
                .monitor
                .pedir
                .try_send(Pedido {
                    hardware,
                    disco,
                    procesos: matches!(
                        self.vista_actual,
                        modelos::Vista::Procesos
                            | modelos::Vista::Optimizar
                            | modelos::Vista::Internet
                            | modelos::Vista::Centro
                            | modelos::Vista::Dashboard
                    ) || matches!(self.centro.asistente.herramienta, Some(0 | 1))
                        || self.centro.asistente.refrescar.is_some(),
                    trafico: self.vista_actual == modelos::Vista::Internet,
                    tcp: matches!(
                        self.vista_actual,
                        modelos::Vista::Procesos
                            | modelos::Vista::Dashboard
                            | modelos::Vista::Internet
                    ),
                })
                .is_ok()
            {
                self.pendiente = true;
                if hardware {
                    self.ultima_actualizacion_hardware = Instant::now();
                }
                if disco {
                    self.ultima_actualizacion_disco = Instant::now();
                }
                self.actualizar_disco = false;
            }
        }
        // Calculamos el promedio usando las mediciones guardadas.
        let suma_cpu: f32 = self.historial_cpu.iter().sum();
        let promedio_cpu = if self.historial_cpu.is_empty() {
            0.0
        } else {
            suma_cpu / self.historial_cpu.len() as f32
        };

        let (memoria_usada, memoria_total, porcentaje_memoria) = (
            self.sistema.usada,
            self.sistema.total,
            self.sistema.porcentaje,
        );

        // sysinfo entrega la memoria en bytes.
        // Convertimos los valores a gigabytes para mostrarlos correctamente.
        let memoria_total_gb = memoria_total as f32 / 1_000_000_000.0;
        let memoria_usada_gb = memoria_usada as f32 / 1_000_000_000.0;

        let estado_cpu = if self.historial_cpu.is_empty() {
            "Esperando"
        } else {
            interfaz::componentes::estado_recurso(self.uso_cpu_actual, self.centro.limite)
        };
        let estado_memoria =
            interfaz::componentes::estado_recurso(porcentaje_memoria, self.centro.limite);
        let estado_general = interfaz::componentes::estado_general(estado_cpu, estado_memoria);

        if let Some(nueva_vista) = interfaz::panel_principal::mostrar(
            contexto,
            &self.logo_pulzeh,
            self.historial_cpu.is_empty(),
            self.uso_cpu_actual,
            promedio_cpu,
            porcentaje_memoria,
            memoria_usada_gb,
            memoria_total_gb,
            estado_cpu,
            estado_memoria,
            estado_general,
            &self.historial_cpu,
            &self.historial_memoria,
            &self.nombre_sistema,
            &self.version_sistema,
            &self.estadisticas_red,
            self.vista_actual,
            &self.sistema,
            &self.discos,
            &self.discos_fisicos,
            &mut self.filtro_procesos,
            &mut self.centro,
        ) {
            if nueva_vista == modelos::Vista::Optimizar && self.centro.asistente.actual.is_none() {
                self.centro.asistente.empezar();
            }
            if nueva_vista != self.vista_actual {
                if self.vista_actual == modelos::Vista::Optimizar
                    && self.centro.optimizacion.fase
                        == sistema::plan::FaseOptimizacion::Confirmacion
                {
                    self.centro.optimizacion.fase = sistema::plan::FaseOptimizacion::Seleccion;
                    self.centro.optimizacion.confirmar = false;
                }
                if nueva_vista == modelos::Vista::Procesos {
                    self.centro.seccion_procesos = 0;
                }
                self.centro.utilidades.salir_vista();
                self.centro.confirmar_dns = false;
                self.actualizar_disco |= nueva_vista == modelos::Vista::Espacio;
            }
            self.vista_actual = nueva_vista;
            contexto.request_repaint();
        }
        if self.centro.claro != interfaz::estilos::es_claro() {
            interfaz::estilos::aplicar(contexto, self.centro.claro);
            contexto.request_repaint();
        }
        if self.pendiente {
            return;
        }
        contexto.request_repaint_after(
            std::time::Duration::from_secs(intervalo)
                .saturating_sub(self.ultima_actualizacion.elapsed()),
        );
    }
}
