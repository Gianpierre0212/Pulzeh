//! Capturas locales de desarrollo. Solo guarda el contenido de la propia ventana.
use crate::modelos::{Centro, Vista};
use eframe::{egui, icon_data::IconDataExt};
use std::time::{Duration, Instant};
pub struct Galeria {
    paso: usize,
    desde: Instant,
    pedido: bool,
}
impl Galeria {
    pub fn nueva() -> Option<Self> {
        std::env::args()
            .any(|s| s == "--galeria-local")
            .then(|| Self {
                paso: 0,
                desde: Instant::now(),
                pedido: false,
            })
    }
    pub fn actualizar(&mut self, ctx: &egui::Context, c: &mut Centro, v: &mut Vista) {
        use Vista::{
            Dashboard, Espacio, Hardware, Inicio, Internet, Optimizar, Procesos, Utilidades,
        };
        let vistas = [
            Inicio,
            Dashboard,
            Hardware,
            Procesos,
            Espacio,
            Internet,
            Utilidades,
            Vista::Centro,
            Optimizar,
        ];
        let i = self.paso;
        let n = vistas.len();
        if i >= n * 2 + 2 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let vista = if i >= n * 2 { Inicio } else { vistas[i % n] };
        // La galería solo recorre pantallas de lectura y evita cualquier acción del plan.
        if i >= n * 2 {
            c.asistente.actual = None;
            c.asistente.anterior = None;
        }
        c.seccion_hardware = if i == 11 { 1 } else { 0 };
        c.seccion_internet = if i == 14 { 1 } else { 0 };
        if *v != vista && vista == Optimizar {
            c.asistente.empezar();
        }
        *v = vista;
        let claro = i % 2 == 1;
        c.claro = claro;
        if !self.pedido && self.desde.elapsed().as_millis() < 180 {
            let tam = if i >= 2 * n {
                egui::vec2(1024., 620.)
            } else {
                egui::vec2(1260., 760.)
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(tam));
        }
        if self.pedido {
            let captura = ctx.input(|e| {
                e.events.iter().find_map(|ev| {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(im) = captura {
                let icono = egui::IconData {
                    width: im.width() as u32,
                    height: im.height() as u32,
                    rgba: im.pixels.iter().flat_map(|v| v.to_array()).collect(),
                };
                let dir = std::path::Path::new("target/galeria");
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(
                    dir.join(format!("vista-{i:02}.png")),
                    icono.to_png_bytes().unwrap(),
                )
                .unwrap();
                self.paso += 1;
                self.desde = Instant::now();
                self.pedido = false;
            }
        } else if self.desde.elapsed()
            >= Duration::from_millis(if vista == Inicio || vista == Optimizar {
                5500
            } else {
                1600
            })
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            self.pedido = true;
        }
        ctx.request_repaint_after(Duration::from_millis(75));
    }
}
