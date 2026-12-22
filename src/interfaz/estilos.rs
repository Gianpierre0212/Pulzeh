use eframe::egui;

/// Aplica la paleta y los estados de interacción de la interfaz.
pub fn aplicar(contexto: &egui::Context) {
    let mut visuales = egui::Visuals::dark();
    visuales.panel_fill = color_fondo();
    visuales.window_fill = color_superficie();
    visuales.faint_bg_color = color_superficie_suave();
    visuales.extreme_bg_color = egui::Color32::from_rgb(9, 19, 30);
    visuales.code_bg_color = color_superficie_suave();
    visuales.override_text_color = Some(color_texto());
    visuales.hyperlink_color = color_acento();
    visuales.selection.bg_fill = color_seleccion();
    visuales.selection.stroke = egui::Stroke::new(1.0_f32, color_acento());
    visuales.window_stroke = egui::Stroke::new(1.0_f32, color_borde());
    visuales.window_corner_radius = egui::CornerRadius::same(12);
    visuales.widgets.noninteractive.bg_fill = color_superficie();
    visuales.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.inactive.bg_fill = color_superficie_suave();
    visuales.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.hovered.bg_fill = egui::Color32::from_rgb(47, 60, 69);
    visuales.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.active.bg_fill = color_seleccion();
    visuales.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, color_acento());
    visuales.widgets.open.bg_fill = color_seleccion();
    visuales.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.noninteractive.corner_radius = egui::CornerRadius::same(9);
    visuales.widgets.inactive.corner_radius = egui::CornerRadius::same(9);
    visuales.widgets.hovered.corner_radius = egui::CornerRadius::same(9);
    visuales.widgets.active.corner_radius = egui::CornerRadius::same(9);
    visuales.widgets.open.corner_radius = egui::CornerRadius::same(9);
    visuales.widgets.inactive.weak_bg_fill = color_superficie_suave();
    visuales.widgets.hovered.weak_bg_fill = color_seleccion();
    visuales.widgets.active.weak_bg_fill = color_seleccion();
    visuales.widgets.noninteractive.bg_stroke = egui::Stroke::new(1_f32, color_borde());
    visuales.weak_text_color = Some(color_secundario());
    visuales.button_frame = true;
    visuales.collapsing_header_frame = false;

    contexto.set_visuals(visuales);
    contexto.style_mut(|estilo| {
        estilo
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.));
        estilo
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(13.));
        estilo
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.));
        estilo.spacing.item_spacing = egui::vec2(10.0, 7.0);
        estilo.spacing.button_padding = egui::vec2(11.0, 8.0);
        estilo.visuals.menu_corner_radius = egui::CornerRadius::same(10);
    });
}

/// Carga Segoe UI del propio Windows y mantiene las fuentes integradas como respaldo.
pub fn cargar_fuente_sistema(contexto: &egui::Context) {
    let Some(directorio_windows) = std::env::var_os("WINDIR") else {
        return;
    };
    let ruta_fuente = std::path::PathBuf::from(directorio_windows)
        .join("Fonts")
        .join("segoeui.ttf");
    let Ok(datos_fuente) = std::fs::read(&ruta_fuente) else {
        return;
    };

    let nombre_fuente = "Segoe UI PULZEH".to_string();
    let mut fuentes = egui::FontDefinitions::default();
    fuentes.font_data.insert(
        nombre_fuente.clone(),
        std::sync::Arc::new(egui::FontData::from_owned(datos_fuente)),
    );
    if let Some(familia) = fuentes.families.get_mut(&egui::FontFamily::Proportional) {
        familia.insert(0, nombre_fuente);
    }
    if let Ok(datos) = std::fs::read(ruta_fuente.with_file_name("segoeuib.ttf")) {
        fuentes.font_data.insert(
            "Negrita".into(),
            std::sync::Arc::new(egui::FontData::from_owned(datos)),
        );
        let mut lista = fuentes.families[&egui::FontFamily::Proportional].clone();
        lista.insert(0, "Negrita".into());
        fuentes
            .families
            .insert(egui::FontFamily::Name("Titular".into()), lista);
    }
    contexto.set_fonts(fuentes);
}

pub fn color_fondo() -> egui::Color32 {
    egui::Color32::from_rgb(8, 15, 24)
}

pub fn color_barra_lateral() -> egui::Color32 {
    egui::Color32::from_rgb(12, 22, 34)
}

pub fn color_superficie() -> egui::Color32 {
    egui::Color32::from_rgb(17, 30, 44)
}

pub fn color_superficie_suave() -> egui::Color32 {
    egui::Color32::from_rgb(28, 45, 64)
}

pub fn color_pista() -> egui::Color32 {
    egui::Color32::from_rgb(42, 55, 72)
}

pub fn color_borde() -> egui::Color32 {
    egui::Color32::from_rgb(39, 59, 78)
}

pub fn color_seleccion() -> egui::Color32 {
    egui::Color32::from_rgb(24, 72, 80)
}

pub fn color_texto() -> egui::Color32 {
    egui::Color32::from_rgb(241, 245, 249)
}

/// Color de acento principal para selección y actividad del procesador.
pub fn color_acento() -> egui::Color32 {
    egui::Color32::from_rgb(76, 235, 207)
}

/// Azul diferenciador para representar la memoria RAM.
pub fn color_memoria() -> egui::Color32 {
    egui::Color32::from_rgb(124, 179, 255)
}

/// Color secundario de etiquetas y texto de apoyo.
pub fn color_secundario() -> egui::Color32 {
    egui::Color32::from_rgb(169, 185, 203)
}
