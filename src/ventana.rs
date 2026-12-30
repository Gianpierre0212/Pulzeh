//! Ventana única de Windows. Los avisos del monitor despiertan el bucle de eventos.
use crate::{aplicacion::AplicacionPulzeh, lienzo::Lienzo};
use egui_winit::{
    State, accesskit_winit,
    winit::{
        application::ApplicationHandler,
        dpi::LogicalSize,
        event::WindowEvent,
        event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
        platform::windows::WindowAttributesExtWindows,
        raw_window_handle::{HasWindowHandle, RawWindowHandle},
        window::{Icon, Window, WindowId},
    },
};
use std::time::Instant;

enum Aviso {
    Dibujar(Instant),
    Acceso(accesskit_winit::Event),
}
impl From<accesskit_winit::Event> for Aviso {
    fn from(e: accesskit_winit::Event) -> Self {
        Self::Acceso(e)
    }
}
struct Sesion {
    entrada: State,
    ventana: Window,
    app: AplicacionPulzeh,
    lienzo: Lienzo,
    primera: bool,
    suspendida: bool,
    medicion: Option<Vec<u128>>,
    interaccion: Option<Instant>,
}
struct Entorno {
    proxy: EventLoopProxy<Aviso>,
    sesion: Option<Sesion>,
    siguiente: Option<Instant>,
    error: Option<String>,
}

impl Sesion {
    fn abrir(
        eventos: &ActiveEventLoop,
        proxy: EventLoopProxy<Aviso>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let im = image::load_from_memory(include_bytes!("../assets/iconos/pulzeh_icono.png"))?
            .into_rgba8();
        let icono = Icon::from_rgba(im.to_vec(), im.width(), im.height())?;
        let mut ancho = 1260f64;
        let mut alto = 760f64;
        if let Some(m) = eventos.primary_monitor() {
            let tam = m.size().to_logical::<f64>(m.scale_factor());
            ancho = ancho.min(tam.width - 28.);
            alto = alto.min(tam.height - 90.);
        }
        let ventana = eventos.create_window(
            Window::default_attributes()
                .with_title(concat!(env!("MARCA"), "   ·   ", env!("DESCRIPCION")))
                .with_drag_and_drop(false)
                .with_visible(false)
                .with_window_icon(Some(icono))
                .with_inner_size(LogicalSize::new(ancho.max(960.), alto.max(480.)))
                .with_min_inner_size(LogicalSize::new(960., 480.)),
        )?;
        let ctx = egui::Context::default();
        let mut entrada = State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            &ventana,
            Some(ventana.scale_factor() as f32),
            ventana.theme(),
            Some(2048),
        );
        entrada.init_accesskit(eventos, &ventana, proxy.clone());
        ctx.set_request_repaint_callback(move |peticion| {
            if let Some(t) = Instant::now().checked_add(peticion.delay) {
                let _ = proxy.send_event(Aviso::Dibujar(t));
            }
        });
        crate::interfaz::estilos::cargar_fuente_sistema(&ctx);
        let app = AplicacionPulzeh::nueva(&ctx);
        Ok(Self {
            ventana,
            entrada,
            app,
            lienzo: Lienzo::default(),
            primera: true,
            suspendida: false,
            interaccion: std::env::args_os()
                .any(|a| a == "--medir-interaccion")
                .then(Instant::now),
            medicion: std::env::args_os()
                .any(|a| a == "--medir-dibujo" || a == "--medir-interaccion")
                .then(Vec::new),
        })
    }

    fn cuadro(&mut self, eventos: &ActiveEventLoop) -> Result<(), String> {
        let inicio = Instant::now();
        let ctx = self.entrada.egui_ctx().clone();
        let w = &self.ventana;
        let mut datos = self.entrada.take_egui_input(w);
        let raiz = egui::ViewportId::ROOT;
        let info = datos.viewports.entry(raiz).or_default();
        egui_winit::update_viewport_info(info, &ctx, w, self.primera);
        let minimizada = w.is_minimized().unwrap_or(false);
        info.minimized = Some(minimizada);
        // Los widgets y el historial siguen en memoria. Solo se descarga la tipografía
        // añadida al abrir la ventana y se reconstruye su atlas cuando se vuelve a usar.
        if self.suspendida != minimizada {
            self.suspendida = minimizada;
            if minimizada {
                ctx.set_fonts(egui::FontDefinitions::default());
            } else {
                crate::interfaz::estilos::cargar_fuente_sistema(&ctx);
            }
        }
        if self.interaccion.is_some()
            && let Some(m) = &self.medicion
        {
            // Solo en el contexto local de egui, sin enviar eventos al escritorio.
            let fase = m.len() % 120;
            let pos = egui::pos2(510. + (fase as f32 * 0.05236).sin() * 170., 430.);
            datos.events.push(egui::Event::PointerMoved(pos));
            datos.events.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0., if fase < 60 { -6. } else { 6. }),
                modifiers: egui::Modifiers::NONE,
            });
        }
        let salida = ctx.run(datos, |ctx| self.app.actualizar(ctx));
        self.entrada
            .handle_platform_output(w, salida.platform_output);
        self.lienzo.actualizar(&salida.textures_delta);
        let tam = w.inner_size();
        if minimizada || tam.width == 0 || tam.height == 0 {
            self.lienzo.suspender();
        } else {
            let formas = ctx.tessellate(salida.shapes, salida.pixels_per_point);
            self.lienzo.dibujar(
                tam.width as usize,
                tam.height as usize,
                salida.pixels_per_point,
                formas,
            );
            let RawWindowHandle::Win32(h) = w.window_handle().map_err(|e| e.to_string())?.as_raw()
            else {
                return Err("Se necesita una ventana de Windows".into());
            };
            if !self.lienzo.presentar(h.hwnd.get() as _) {
                return Err("Windows no pudo dibujar la ventana".into());
            }
        }
        self.lienzo.liberar(salida.textures_delta);
        if let Some(m) = self.medicion.as_mut() {
            m.push(inicio.elapsed().as_micros());
            let total = if self.interaccion.is_some() { 600 } else { 180 };
            if m.len() == 20
                && let Some(inicio) = self.interaccion.as_mut()
            {
                *inicio = Instant::now();
            }
            if m.len() == total + 20 {
                let fps = self
                    .interaccion
                    .map(|t| total as f64 / t.elapsed().as_secs_f64());
                let datos = &mut m[20..];
                datos.sort_unstable();
                let media = datos.iter().sum::<u128>() as f64 / (total as f64 * 1000.);
                let lentos = datos.iter().filter(|&&n| n > 16667).count();
                println!(
                    "{}x{} · {total} cuadros · media {media:.3} ms · mediana {} µs · p95 {} µs · máximo {} µs · {lentos} por encima de 16,67 ms",
                    tam.width,
                    tam.height,
                    datos[total / 2 - 1],
                    datos[total * 95 / 100 - 1],
                    datos[total - 1]
                );
                if let Some(fps) = fps {
                    println!("Interacción local · {fps:.2} cuadros/s en el bucle de ventana");
                }
                eventos.exit();
            } else {
                w.request_redraw();
            }
        }
        if self.primera {
            self.primera = false;
            w.set_visible(true);
            w.request_redraw();
        }
        for orden in salida
            .viewport_output
            .into_values()
            .flat_map(|v| v.commands)
        {
            match orden {
                egui::ViewportCommand::Close => eventos.exit(),
                egui::ViewportCommand::Minimized(m) => w.set_minimized(m),
                #[cfg(debug_assertions)]
                egui::ViewportCommand::InnerSize(tam) => {
                    // La galería pide tamaños físicos independientes del zoom de egui.
                    let _ = w.request_inner_size(egui_winit::winit::dpi::PhysicalSize::new(
                        tam.x.round() as u32,
                        tam.y.round() as u32,
                    ));
                }
                #[cfg(debug_assertions)]
                egui::ViewportCommand::Screenshot(user_data) => {
                    self.entrada
                        .egui_input_mut()
                        .events
                        .push(egui::Event::Screenshot {
                            viewport_id: raiz,
                            user_data,
                            image: self.lienzo.captura(),
                        });
                    w.request_redraw();
                }
                _ => {}
            }
        }
        Ok(())
    }
}

impl Entorno {
    fn pintar(&mut self, el: &ActiveEventLoop) {
        if let Some(s) = self.sesion.as_mut()
            && let Err(e) = s.cuadro(el)
        {
            self.error = Some(e);
            el.exit();
        }
    }
}
impl ApplicationHandler<Aviso> for Entorno {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.sesion.is_none() {
            match Sesion::abrir(el, self.proxy.clone()) {
                Ok(s) => {
                    self.sesion = Some(s);
                    self.pintar(el);
                }
                Err(e) => {
                    self.error = Some(e.to_string());
                    el.exit();
                }
            }
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, aviso: Aviso) {
        match aviso {
            Aviso::Dibujar(t) => self.siguiente = Some(self.siguiente.map_or(t, |a| a.min(t))),
            Aviso::Acceso(e) => {
                if let Some(s) = &mut self.sesion {
                    use accesskit_winit::WindowEvent::*;
                    match e.window_event {
                        InitialTreeRequested => s.entrada.egui_ctx().enable_accesskit(),
                        ActionRequested(req) => s.entrada.on_accesskit_action_request(req),
                        AccessibilityDeactivated => s.entrada.egui_ctx().disable_accesskit(),
                    }
                    s.ventana.request_redraw();
                }
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(s) = self.sesion.as_mut() else {
            return;
        };
        let respuesta = s.entrada.on_window_event(&s.ventana, &e);
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.pintar(el),
            WindowEvent::Resized(_) if s.ventana.is_minimized() == Some(true) => self.pintar(el),
            _ if respuesta.repaint => s.ventana.request_redraw(),
            _ => {}
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        el.set_control_flow(ControlFlow::Wait);
        if let Some(t) = self.siguiente {
            if t > Instant::now() {
                el.set_control_flow(ControlFlow::WaitUntil(t));
            } else {
                self.siguiente = None;
                if let Some(s) = &self.sesion {
                    if s.ventana.is_minimized() == Some(true) {
                        self.pintar(el);
                    } else {
                        s.ventana.request_redraw();
                    }
                }
            }
        }
    }
}
pub fn ejecutar() -> Result<(), Box<dyn std::error::Error>> {
    let eventos = EventLoop::<Aviso>::with_user_event().build()?;
    let mut entorno = Entorno {
        proxy: eventos.create_proxy(),
        sesion: None,
        siguiente: None,
        error: None,
    };
    eventos.run_app(&mut entorno)?;
    if let Some(e) = entorno.error {
        return Err(e.into());
    }
    Ok(())
}
