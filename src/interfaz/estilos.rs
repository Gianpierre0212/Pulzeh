/// Escala única de espaciado (4/8/12/16/24) para todas las pantallas.
pub const ESPACIO_1: f32 = 4.0;
pub const ESPACIO_2: f32 = 8.0;
pub const ESPACIO_3: f32 = 12.0;
pub const ESPACIO_4: f32 = 16.0;
pub const ESPACIO_6: f32 = 24.0;
/// Radios únicos de controles y superficies.
pub const RADIO_CONTROL: u8 = 8;
pub const RADIO_TARJETA: u8 = 14;
/// Transición breve solo para movimiento (nunca para interpolar cifras).
pub const DURACION_MOVIMIENTO: f32 = 0.15;

/// Aplica la paleta y los estados de interacción de la interfaz.
pub fn aplicar(contexto: &egui::Context, claro: bool) {
    CLARO.set(claro);
    let mut visuales = if claro {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuales.panel_fill = color_fondo();
    visuales.window_fill = color_superficie();
    visuales.faint_bg_color = color_superficie_suave();
    visuales.extreme_bg_color = color_fondo();
    visuales.code_bg_color = color_superficie_suave();
    visuales.override_text_color = Some(color_texto());
    visuales.hyperlink_color = color_acento();
    visuales.selection.bg_fill = color_seleccion();
    visuales.selection.stroke = egui::Stroke::new(1.0_f32, color_acento());
    visuales.window_stroke = egui::Stroke::new(1.0_f32, color_borde());
    visuales.window_corner_radius = egui::CornerRadius::same(RADIO_TARJETA);
    visuales.widgets.noninteractive.bg_fill = color_superficie();
    visuales.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.inactive.bg_fill = color_superficie_suave();
    visuales.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.hovered.bg_fill = color_seleccion();
    visuales.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.active.bg_fill = color_seleccion();
    visuales.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, color_acento());
    visuales.widgets.open.bg_fill = color_seleccion();
    visuales.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, color_texto());
    visuales.widgets.noninteractive.corner_radius = egui::CornerRadius::same(RADIO_CONTROL);
    visuales.widgets.inactive.corner_radius = egui::CornerRadius::same(RADIO_CONTROL);
    visuales.widgets.hovered.corner_radius = egui::CornerRadius::same(RADIO_CONTROL);
    visuales.widgets.active.corner_radius = egui::CornerRadius::same(RADIO_CONTROL);
    visuales.widgets.open.corner_radius = egui::CornerRadius::same(RADIO_CONTROL);
    visuales.widgets.inactive.weak_bg_fill = color_superficie_suave();
    visuales.widgets.hovered.weak_bg_fill = color_seleccion();
    visuales.widgets.active.weak_bg_fill = color_seleccion();
    visuales.widgets.noninteractive.bg_stroke = egui::Stroke::new(1_f32, color_borde());
    visuales.weak_text_color = Some(color_secundario());
    // Todos los controles heredan la paleta, incluidos desplegables y campos de búsqueda.
    visuales.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    visuales.widgets.hovered.bg_stroke =
        egui::Stroke::new(1.5_f32, color_acento().gamma_multiply(0.65));
    visuales.widgets.active.bg_stroke = egui::Stroke::new(1_f32, color_acento());
    visuales.widgets.open.bg_stroke = egui::Stroke::new(1_f32, color_borde());
    visuales.widgets.open.weak_bg_fill = color_seleccion();
    visuales.widgets.noninteractive.weak_bg_fill = color_superficie_suave();
    visuales.widgets.inactive.weak_bg_fill = color_superficie_suave();
    visuales.widgets.hovered.weak_bg_fill = color_seleccion();
    visuales.widgets.active.weak_bg_fill = color_seleccion();
    visuales.button_frame = true;
    visuales.collapsing_header_frame = false;

    contexto.set_visuals(visuales);
    contexto.style_mut(|estilo| {
        estilo
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.));
        estilo
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.));
        estilo
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.));
        estilo
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.));
        // Reserva el carril de la barra en vez de superponerla a los controles.
        estilo.spacing.scroll = egui::style::ScrollStyle::solid();
        estilo.spacing.scroll.bar_width = 7.;
        estilo.spacing.scroll.bar_inner_margin = 9.;
        estilo.spacing.item_spacing = egui::vec2(ESPACIO_3, ESPACIO_1 + 2.);
        estilo.spacing.button_padding = egui::vec2(12.0, 8.0);
        estilo.spacing.interact_size.y = 32.0;
        estilo.visuals.menu_corner_radius = egui::CornerRadius::same(RADIO_CONTROL);
        estilo.visuals.widgets.hovered.expansion = 0.0;
        estilo.visuals.widgets.inactive.expansion = 0.0;
        estilo.visuals.widgets.active.expansion = 0.0;
    });
}

/// Carga Segoe UI del propio Windows y mantiene las fuentes integradas como respaldo.
pub fn cargar_fuente_sistema(contexto: &egui::Context) {
    TITULAR.set(false);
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
        TITULAR.set(true);
        let mut lista = fuentes.families[&egui::FontFamily::Proportional].clone();
        lista.insert(0, "Negrita".into());
        fuentes
            .families
            .insert(egui::FontFamily::Name("Titular".into()), lista);
    }
    contexto.set_fonts(fuentes);
}

// La paleta solo se consulta en el hilo que dibuja la ventana.
thread_local! {static CLARO:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
thread_local! {static TITULAR:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub fn titular_disponible() -> bool {
    TITULAR.get()
}
pub fn es_claro() -> bool {
    CLARO.get()
}
pub fn tono(oscuro: [u8; 3], claro: [u8; 3]) -> egui::Color32 {
    let [r, g, b] = if es_claro() { claro } else { oscuro };
    egui::Color32::from_rgb(r, g, b)
}
pub fn color_fondo() -> egui::Color32 {
    tono([16, 17, 27], [244, 245, 251])
}
pub fn color_barra_lateral() -> egui::Color32 {
    tono([22, 24, 36], [255, 255, 255])
}
pub fn color_superficie() -> egui::Color32 {
    tono([26, 29, 44], [255, 255, 255])
}
pub fn color_superficie_suave() -> egui::Color32 {
    tono([36, 40, 64], [232, 234, 250])
}
pub fn color_pista() -> egui::Color32 {
    tono([51, 56, 80], [213, 216, 235])
}
pub fn color_borde() -> egui::Color32 {
    tono([42, 46, 67], [223, 226, 239])
}
pub fn color_seleccion() -> egui::Color32 {
    tono([42, 48, 85], [233, 237, 255])
}
pub fn color_texto() -> egui::Color32 {
    tono([244, 245, 255], [23, 26, 52])
}
pub fn color_acento() -> egui::Color32 {
    tono([164, 177, 255], [60, 78, 197])
}
pub fn color_memoria() -> egui::Color32 {
    tono([103, 220, 224], [0, 105, 108])
}
pub fn color_secundario() -> egui::Color32 {
    tono([169, 176, 204], [81, 89, 119])
}
pub fn color_coral() -> egui::Color32 {
    tono([255, 152, 139], [170, 48, 64])
}
pub fn color_ambar() -> egui::Color32 {
    tono([244, 200, 119], [138, 82, 8])
}
/// Fondo de botón principal: usa el acento con texto oscuro/claro según el tema.
pub fn color_sobre_acento() -> egui::Color32 {
    tono([18, 22, 52], [255, 255, 255])
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn luminancia(c: egui::Color32) -> f64 {
        let [r, g, b, _] = c.to_array().map(|v| {
            let x = f64::from(v) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    #[test]
    fn contraste_del_texto_en_ambos_temas() {
        for claro in [false, true] {
            CLARO.set(claro);
            for fondo in [color_fondo(), color_superficie(), color_barra_lateral()] {
                for texto in [
                    color_texto(),
                    color_secundario(),
                    color_acento(),
                    color_coral(),
                    color_memoria(),
                    color_ambar(),
                ] {
                    let a = luminancia(texto);
                    let b = luminancia(fondo);
                    assert!(
                        (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                        "{texto:?} sobre {fondo:?}"
                    );
                }
            }
        }
        CLARO.set(false);
    }
}
