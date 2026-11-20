mod aplicacion;
mod interfaz;
mod modelos;
mod sistema;

use aplicacion::AplicacionPulzeh;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1080.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PULZEH — Monitor de rendimiento del sistema",
        options,
        Box::new(|contexto_creacion| {
            interfaz::estilos::cargar_fuente_sistema(&contexto_creacion.egui_ctx);
            Ok(Box::new(AplicacionPulzeh::nueva()))
        }),
    )
}
