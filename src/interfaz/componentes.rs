use eframe::egui;

/// Dibuja una barra de progreso con el valor y color recibidos.
pub fn barra_progreso(ui: &mut egui::Ui, valor: f32, color: egui::Color32) {
    let altura = 11.0;
    let (rectangulo, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), altura),
        egui::Sense::hover(),
    );
    let radio = egui::CornerRadius::same(6);
    let pintor = ui.painter();
    pintor.rect_filled(rectangulo, radio, super::estilos::color_pista());

    let fraccion = valor.clamp(0.0, 1.0);
    if fraccion > 0.0 {
        let ancho_relleno = rectangulo.width() * fraccion;
        let rectangulo_relleno = egui::Rect::from_min_max(
            rectangulo.min,
            egui::pos2(rectangulo.left() + ancho_relleno, rectangulo.bottom()),
        );
        pintor.rect_filled(rectangulo_relleno, radio, color);
    }
}
pub fn estado_recurso(porcentaje: f32, limite: u8) -> &'static str {
    if porcentaje < limite.saturating_sub(5) as f32 {
        "Normal"
    } else if porcentaje < limite as f32 {
        "Atención"
    } else {
        "Alto"
    }
}
/// Combina los estados de CPU y memoria en un estado general.
pub fn estado_general(estado_cpu: &str, estado_memoria: &str) -> &'static str {
    if estado_cpu == "Esperando" {
        "Esperando"
    } else if estado_cpu == "Alto" || estado_memoria == "Alto" {
        "Alto"
    } else if estado_cpu == "Atención" || estado_memoria == "Atención" {
        "Atención"
    } else {
        "Normal"
    }
}

/// Devuelve el color correspondiente a un estado general.
pub fn color_nombre_estado(estado: &str) -> egui::Color32 {
    match estado {
        "Alto" => super::estilos::tono([255, 123, 130], [167, 26, 50]),
        "Atención" => super::estilos::color_ambar(),
        "Normal" => super::estilos::tono([55, 211, 120], [0, 103, 62]),
        _ => super::estilos::color_secundario(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn respeta_el_umbral_del_usuario() {
        assert_eq!(estado_recurso(68., 85), "Normal");
        assert_eq!(estado_recurso(80., 85), "Atención");
        assert_eq!(estado_recurso(85., 85), "Alto");
        assert_eq!(estado_recurso(60., 60), "Alto");
        assert_eq!(estado_recurso(100., 100), "Alto");
    }
}
