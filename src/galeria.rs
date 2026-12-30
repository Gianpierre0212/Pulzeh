//! Capturas locales de desarrollo. Solo guarda el contenido de la propia ventana.
use crate::modelos::{Centro, Vista};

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
        if i >= n * 2 + 6 {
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
        *v = vista;
        let claro = i % 2 == 1;
        c.tema_windows = false;
        c.claro = claro;
        if !self.pedido {
            let tam = if i >= 2 * n {
                let (w, h, escala) = [
                    (1024., 600., 1.),
                    (1280., 720., 1.25),
                    (1366., 768., 1.),
                    (1600., 900., 1.5),
                    (1920., 1080., 1.5),
                    (2560., 1440., 2.),
                ][i - 2 * n];
                ctx.set_pixels_per_point(escala);
                egui::vec2(w, h)
            } else {
                egui::vec2(1260., 760.) * ctx.native_pixels_per_point().unwrap_or(1.)
            };
            if (ctx.content_rect().size() * ctx.pixels_per_point() - tam).length() > 1. {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(tam));
            }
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
                let pixeles: Vec<u8> = im.pixels.iter().flat_map(|v| v.to_array()).collect();
                let dir = std::path::Path::new("target/galeria-nativa");
                std::fs::create_dir_all(dir).unwrap();
                image::save_buffer(
                    dir.join(format!("vista-{i:02}.png")),
                    &pixeles,
                    im.width() as u32,
                    im.height() as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                self.paso += 1;
                self.desde = Instant::now();
                self.pedido = false;
            }
        } else if self.desde.elapsed()
            >= Duration::from_millis(if matches!(i, 0 | 9 | 3 | 12 | 11 | 1 | 10) {
                6500
            } else {
                1500
            })
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            self.pedido = true;
        }
        ctx.request_repaint_after(Duration::from_millis(75));
    }
}
