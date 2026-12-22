use eframe::egui;
use std::time::Instant;
use sysinfo::{Components, Disks, Networks, ProcessesToUpdate, System};

use crate::{interfaz, modelos, sistema};

pub struct AplicacionPulzeh {
    logo_pulzeh: egui::TextureHandle,
    sistema: System,
    redes: Networks,
    estadisticas_red: sistema::red::EstadisticasRed,
    centro: modelos::Centro,
    motor: std::sync::mpsc::Receiver<Option<f32>>,
    gpu: Option<std::sync::mpsc::Receiver<String>>,
    discos: Disks,
    componentes: Components,
    ultima_actualizacion_hardware: Instant,
    // Indica la pantalla que está actualmente activa.
    vista_actual: modelos::Vista,
    filtro_procesos: String,

    // Guarda las últimas mediciones de CPU para calcular un promedio.
    historial_cpu: Vec<f32>,

    // Guarda los últimos porcentajes de memoria RAM.
    historial_memoria: Vec<f32>,

    // Guarda el último porcentaje de memoria calculado.
    porcentaje_memoria_actual: f32,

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

        interfaz::estilos::aplicar(contexto);
        let mut sistema = System::new();
        sistema.refresh_cpu_all();
        sistema.refresh_memory();
        sistema.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            sysinfo::ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory(),
        );
        let redes = Networks::new_with_refreshed_list();
        let mut estadisticas_red = sistema::red::leer(&redes);
        sistema::red::enriquecer_desde_windows(&mut estadisticas_red);
        sistema::red::aplicar_resumen_fisico(&mut estadisticas_red);
        estadisticas_red.conexiones_tcp = sistema::red::leer_conexiones_por_aplicacion(&sistema);
        let discos = Disks::new_with_refreshed_list();
        let componentes = Components::new();

        Self {
            centro: modelos::Centro::cargar(),
            motor: sistema::rendimiento::vigilar_gpu(),
            gpu: None,
            logo_pulzeh,
            sistema,

            redes,
            estadisticas_red,
            // Indica la pantalla que está actualmente activa.
            vista_actual: modelos::Vista::Inicio,
            discos,
            componentes,
            ultima_actualizacion_hardware: Instant::now(),
            filtro_procesos: String::new(),
            historial_cpu: Vec::new(),
            historial_memoria: Vec::new(),
            porcentaje_memoria_actual: 0.0,
            uso_cpu_actual: 0.0,
            ultima_actualizacion: Instant::now(),
        }
    }
}

impl eframe::App for AplicacionPulzeh {
    fn update(&mut self, contexto: &egui::Context, _marco: &mut eframe::Frame) {
        if self.vista_actual == modelos::Vista::Hardware && self.gpu.is_none() {
            let (emisor, gpu) = std::sync::mpsc::channel();
            // Consultamos el controlador una sola vez, fuera del hilo de la interfaz.
            std::thread::spawn(move || {
                use std::os::windows::process::CommandExt;
                let datos=std::process::Command::new("powershell.exe")
                .creation_flags(0x08000000)
                .args(["-NoProfile","-NonInteractive","-Command","[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name + ' · Controlador ' + $_.DriverVersion }"])
                .output().ok().filter(|r|r.status.success()).map(|r|String::from_utf8_lossy(&r.stdout).trim().to_owned()).filter(|v|!v.is_empty()).unwrap_or_else(||"Información gráfica no disponible".into());
                let _ = emisor.send(datos);
            });
            self.gpu = Some(gpu);
        }
        if let Some(nombre) = self.gpu.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.centro.gpu = nombre;
        }
        let intervalo = if self.centro.ahorro { 3 } else { 1 };
        self.centro.asistente.recibir();
        let termico = self.vista_actual == modelos::Vista::Hardware
            || (self.vista_actual == modelos::Vista::Inicio
                && self.centro.asistente.herramienta == Some(6));
        if self.centro.asistente.tareas.actualizar(termico) {
            self.discos.refresh(true);
            self.centro.asistente.temporales = None;
            self.centro.asistente.analizar();
        }
        let tareas = &self.centro.asistente.tareas;
        if tareas.borrando.is_some() || tareas.red.is_some() || tareas.consulta.is_some() {
            contexto.request_repaint_after(std::time::Duration::from_millis(250));
        }
        if self.centro.asistente.pendiente.is_some() || self.centro.asistente.escaneo.is_some() {
            contexto.request_repaint_after(std::time::Duration::from_millis(150));
        }
        if termico && self.ultima_actualizacion_hardware.elapsed().as_secs() >= intervalo {
            self.sistema.refresh_cpu_frequency();
            self.discos.refresh(true);
            self.componentes.refresh(true);
            self.ultima_actualizacion_hardware = Instant::now();
        }

        // El reloj de medición es independiente de los movimientos del puntero.
        if self.ultima_actualizacion.elapsed().as_secs() >= intervalo {
            if self.vista_actual != modelos::Vista::Hardware {
                self.sistema.refresh_processes_specifics(
                    ProcessesToUpdate::All,
                    true,
                    sysinfo::ProcessRefreshKind::nothing()
                        .with_cpu()
                        .with_memory(),
                );
            }
            let uso_cpu = sistema::cpu::actualizar(&mut self.sistema);
            sistema::memoria::actualizar(&mut self.sistema);
            sistema::red::actualizar(&mut self.redes);
            let mut lectura_red = sistema::red::leer(&self.redes);
            sistema::red::enriquecer_desde_windows(&mut lectura_red);
            sistema::red::aplicar_resumen_fisico(&mut lectura_red);
            if matches!(
                self.vista_actual,
                modelos::Vista::Dashboard | modelos::Vista::Procesos
            ) {
                lectura_red.conexiones_tcp =
                    sistema::red::leer_conexiones_por_aplicacion(&self.sistema);
            }
            let ahora = Instant::now();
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
                    serie.remove(0);
                }
                serie.push(valor);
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

            let (_, _, porcentaje_memoria) = sistema::memoria::leer(&self.sistema);
            self.porcentaje_memoria_actual = porcentaje_memoria;

            // Guardamos el porcentaje de memoria en el historial.
            self.historial_memoria.push(porcentaje_memoria);

            // Conservamos las últimas 60 mediciones.
            if self.historial_memoria.len() > 60 {
                self.historial_memoria.remove(0);
            }

            self.uso_cpu_actual = uso_cpu;
            self.centro.registrar(uso_cpu, porcentaje_memoria);
            if self
                .centro
                .asistente
                .actual
                .is_some_and(|r| r.cantidad == 4)
            {
                self.discos.refresh(true);
            }
            self.centro
                .asistente
                .medir(uso_cpu, porcentaje_memoria, &self.discos);

            // Guardamos la medición actual en el historial.
            self.historial_cpu.push(uso_cpu);

            // Conservamos un minuto de mediciones para que el gráfico muestre contexto.
            if self.historial_cpu.len() > 60 {
                self.historial_cpu.remove(0);
            }

            // Reiniciamos el reloj para la siguiente actualización.
            self.ultima_actualizacion = ahora;
        }

        // Calculamos el promedio usando las mediciones guardadas.
        let suma_cpu: f32 = self.historial_cpu.iter().sum();
        let promedio_cpu = if self.historial_cpu.is_empty() {
            0.0
        } else {
            suma_cpu / self.historial_cpu.len() as f32
        };

        let (memoria_usada, memoria_total, porcentaje_memoria) =
            sistema::memoria::leer(&self.sistema);

        // sysinfo entrega la memoria en bytes.
        // Convertimos los valores a gigabytes para mostrarlos correctamente.
        let memoria_total_gb = memoria_total as f32 / 1_000_000_000.0;
        let memoria_usada_gb = memoria_usada as f32 / 1_000_000_000.0;

        let nombre_sistema = System::name().unwrap_or_else(|| "No disponible".to_string());
        let version_sistema = System::os_version().unwrap_or_else(|| "No disponible".to_string());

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
            &nombre_sistema,
            &version_sistema,
            &self.estadisticas_red,
            self.vista_actual,
            &self.sistema,
            &self.discos,
            &self.componentes,
            &mut self.filtro_procesos,
            &mut self.centro,
        ) {
            if self.vista_actual != nueva_vista
                && matches!(
                    nueva_vista,
                    modelos::Vista::Procesos | modelos::Vista::Dashboard
                )
            {
                self.estadisticas_red.conexiones_tcp =
                    sistema::red::leer_conexiones_por_aplicacion(&self.sistema);
            }
            if nueva_vista == modelos::Vista::Hardware {
                self.ultima_actualizacion_hardware =
                    Instant::now() - std::time::Duration::from_secs(4);
            }
            self.vista_actual = nueva_vista;
            contexto.request_repaint();
        }

        contexto.request_repaint_after(
            std::time::Duration::from_secs(intervalo)
                .saturating_sub(self.ultima_actualizacion.elapsed()),
        );
    }
}
