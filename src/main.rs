#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod aplicacion;
mod interfaz;
mod modelos;
mod sistema;

use aplicacion::AplicacionPulzeh;

fn main() -> eframe::Result {
    // El PNG cuadrado se usa como icono de la ventana, la barra de tareas y Alt+Tab.
    let icono_pulzeh =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/iconos/pulzeh_icono.png"))
            .expect("El icono de PULZEH debe ser un PNG válido.");
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(icono_pulzeh)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1080.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PULZEH — Monitor de rendimiento del sistema",
        options,
        Box::new(|contexto_creacion| {
            interfaz::estilos::cargar_fuente_sistema(&contexto_creacion.egui_ctx);
            Ok(Box::new(AplicacionPulzeh::nueva(
                &contexto_creacion.egui_ctx,
            )))
        }),
    )
}
