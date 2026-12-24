use eframe::egui;
use std::time::Instant;
use sysinfo::{Disks, Networks, System};

use crate::sistema::muestreo::{Lectura, Monitor, Pedido};
use crate::{interfaz, modelos, sistema};

type Inventario = (String, Vec<sistema::hardware::DiscoFisico>);

pub struct AplicacionPulzeh {
    logo_pulzeh: egui::TextureHandle,
    sistema: Lectura,
    monitor: Monitor,
    pendiente: bool,
    actualizar_disco: bool,
    nombre_sistema: String,
    version_sistema: String,
    estadisticas_red: sistema::red::EstadisticasRed,
    centro: modelos::Centro,
    motor: std::sync::mpsc::Receiver<Option<f32>>,
    pausar_gpu: std::sync::Arc<std::sync::atomic::AtomicBool>,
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

        let mut centro = modelos::Centro::cargar();
        // Solo los equipos con batería confirmada por Windows consultan energía.
        centro.bateria = sistema::energia::bateria();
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
            centro,
            motor: gpu.recibir,
            pausar_gpu: gpu.pausar,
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
        if self.centro.arranque_ms.is_none() {
            self.centro.arranque_ms = sistema::procesos::tiempo_desde_arranque_ms();
        }
        if self.vista_actual == modelos::Vista::Hardware && self.inventario.is_none() {
            // Inventario estático (registro de Windows e IOCTL), una sola vez y
            // fuera del hilo gráfico. No lanza PowerShell ni consulta WMI.
            self.inventario = Some(sistema::trabajos::ejecutar(|| {
                (
                    sistema::hardware::resumen_graficos(),
                    sistema::hardware::discos_fisicos(),
                )
            }));
        }
        let inventario = self.inventario.as_ref().and_then(|rx| match rx.try_recv() {
            Ok(datos) => Some(Some(datos)),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None),
        });
        if let Some(datos) = inventario {
            if let Some((graficos, discos)) = datos {
                self.centro.gpu = graficos;
                self.discos_fisicos = discos;
            }
            self.inventario = None;
        }
        let gpu_visible = matches!(
            self.vista_actual,
            modelos::Vista::Inicio | modelos::Vista::Dashboard | modelos::Vista::Hardware
        ) && !contexto.input(|i| i.viewport().minimized.unwrap_or(false));
        self.pausar_gpu
            .store(!gpu_visible, std::sync::atomic::Ordering::Relaxed);
        if sistema::energia::es_portatil()
            && self.ultima_actualizacion_energia.elapsed().as_secs() >= 5
        {
            self.centro.bateria = sistema::energia::bateria();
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
        self.centro.asistente.recibir();
        let termico = self.vista_actual == modelos::Vista::Hardware
            || (self.vista_actual == modelos::Vista::Inicio
                && self.centro.asistente.herramienta == Some(6));
        if self.centro.asistente.tareas.actualizar(termico) {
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
            || tareas.consulta.is_some()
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
                self.centro.motor = dato;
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
                            | modelos::Vista::Centro
                            | modelos::Vista::Dashboard
                    ) || matches!(self.centro.asistente.herramienta, Some(0 | 1))
                        || self.centro.asistente.refrescar.is_some(),
                    tcp: matches!(
                        self.vista_actual,
                        modelos::Vista::Procesos | modelos::Vista::Dashboard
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

        let prev_limpio = self.centro.asistente.tareas.informe.clone();
        let prev_diag = self.centro.asistente.tareas.diagnostico.clone();
        let prev_impulso = self.centro.asistente.tareas.resultado_impulso.clone();
        let prev_velocidad = self.centro.asistente.tareas.resultado_velocidad.clone();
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
            if nueva_vista == modelos::Vista::Hardware {
                self.ultima_actualizacion_hardware =
                    Instant::now() - std::time::Duration::from_secs(11);
            }
            if nueva_vista != self.vista_actual {
                self.centro.utilidades = Default::default();
                self.actualizar_disco |= nueva_vista == modelos::Vista::Espacio;
            }
            self.vista_actual = nueva_vista;
            contexto.request_repaint();
        }
        let tareas = &self.centro.asistente.tareas;
        let informe = (!tareas.informe.is_empty() && tareas.informe != prev_limpio)
            .then(|| tareas.informe.clone());
        let diagnostico = (!tareas.diagnostico.is_empty() && tareas.diagnostico != prev_diag)
            .then(|| tareas.diagnostico.clone());
        let impulso = (!tareas.resultado_impulso.is_empty()
            && tareas.resultado_impulso != prev_impulso)
            .then(|| tareas.resultado_impulso.clone());
        let velocidad = (tareas.resultado_velocidad != prev_velocidad
            && !tareas.resultado_velocidad.detalle.is_empty())
        .then(|| tareas.resultado_velocidad.resumen());
        let duracion_limpio = tareas.duracion_limpieza_ms;
        let duracion_diag = tareas.duracion_red_ms;
        let duracion_impulso = tareas.duracion_impulso_ms;
        let duracion_velocidad = tareas.resultado_velocidad.duracion_ms;
        if let Some(resultado) = informe {
            self.centro.historial.registrar(
                "Limpieza de cachés y temporales",
                &resultado,
                "",
                "",
                duracion_limpio,
                false,
            );
        }
        if let Some(resultado) = diagnostico {
            self.centro.historial.registrar(
                if resultado.contains("vaciada") {
                    "Vaciar caché DNS y verificar"
                } else {
                    "Diagnóstico de red"
                },
                &resultado,
                "",
                "",
                duracion_diag,
                false,
            );
        }
        if let Some(resultado) = impulso {
            self.centro.historial.registrar(
                "Impulso de memoria de procesos",
                &resultado,
                "",
                "",
                duracion_impulso,
                false,
            );
        }
        if let Some(resultado) = velocidad {
            self.centro.historial.registrar(
                "Prueba de velocidad de red",
                &resultado,
                "",
                "",
                duracion_velocidad,
                false,
            );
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
