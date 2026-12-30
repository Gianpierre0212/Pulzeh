//! Dibujo vectorial de Inicio. El medidor solo refleja la última lectura.
use super::{Icono, formatear_velocidad_red, pintar_icono, titular};
use crate::interfaz::estilos::*;
use egui::*;

fn punto(m: &mut Mesh, pos: Pos2, color: Color32) -> u32 {
    let i = m.vertices.len() as u32;
    m.colored_vertex(pos, color);
    i
}

// El arco traduce el porcentaje real de memoria física utilizada.
pub(super) fn medidor(ui: &Ui, r: Rect, ram: Option<f32>, disponible: u64) {
    let p = ui.painter_at(r);
    let fondo = Color32::from_rgb(31, 40, 86);
    p.rect_filled(r, 16, fondo);
    let mut m = Mesh::default();
    let mut ant = None;
    for k in 0..=64 {
        let t = (1. - (std::f32::consts::PI * k as f32 / 64.).cos()) * 0.5;
        let x = r.left() + r.width() * t;
        let d = (16. - (x - r.left()).min(r.right() - x)).max(0.);
        let margen = 16. - (256. - d * d).max(0.).sqrt();
        let a = punto(
            &mut m,
            pos2(x, r.top() + margen),
            fondo.lerp_to_gamma(Color32::from_rgb(61, 74, 167), t),
        );
        let b = punto(
            &mut m,
            pos2(x, r.bottom() - margen),
            Color32::from_rgb(36, 48, 103).lerp_to_gamma(Color32::from_rgb(36, 63, 138), t),
        );
        if let Some((u, v)) = ant {
            m.add_triangle(u, v, a);
            m.add_triangle(a, v, b);
        }
        ant = Some((a, b));
    }
    p.add(Shape::mesh(m));
    let centro = r.right_center() - vec2(105., 0.);
    let anillo =
        |a: f32, radio: f32| centro + Vec2::angled((0.75 + 1.5 * a) * std::f32::consts::PI) * radio;
    for n in 0..=48 {
        let a = n as f32 / 48.;
        p.line_segment(
            [
                anillo(a, 66.),
                anillo(a, if n % 4 == 0 { 74. } else { 69. }),
            ],
            Stroke::new(1.3_f32, Color32::from_white_alpha(125)),
        );
    }
    for (fraccion, color) in [
        (1., Color32::from_white_alpha(38)),
        (
            ram.unwrap_or_default().clamp(0., 100.) / 100.,
            Color32::from_rgb(114, 235, 236),
        ),
    ] {
        if fraccion > 0. {
            p.add(Shape::line(
                (0..=90)
                    .map(|n| anillo(n as f32 * fraccion / 90., 57.))
                    .collect(),
                Stroke::new(9_f32, color),
            ));
        }
    }
    p.text(
        centro - vec2(0., 6.),
        Align2::CENTER_CENTER,
        ram.map_or("—".into(), |v| format!("{v:.0}%")),
        FontId::proportional(30.),
        Color32::WHITE,
    );
    p.text(
        centro + vec2(0., 18.),
        Align2::CENTER_CENTER,
        "RAM en uso",
        FontId::proportional(12.),
        Color32::from_rgb(214, 227, 255),
    );
    p.text(
        centro + vec2(0., 66.),
        Align2::CENTER_CENTER,
        format!("{:.1} GB libres", disponible as f64 / 1e9),
        FontId::proportional(13.),
        Color32::WHITE,
    );
}

pub(super) fn fila(
    ui: &mut Ui,
    icono: Icono,
    titulo: &str,
    valor: &str,
    tono: Color32,
    activo: bool,
) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 49.5), Sense::click());
    res.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::Button,
            true,
            activo,
            format!("{titulo} {valor}"),
        )
    });
    let p = ui.painter_at(r);
    if activo || res.hovered() {
        p.rect_filled(
            r,
            10,
            if activo {
                tono.gamma_multiply(0.13)
            } else {
                color_superficie_suave()
            },
        );
    }
    if res.has_focus() {
        p.rect_stroke(r, 10, Stroke::new(1.5_f32, tono), StrokeKind::Inside);
    }
    pintar_icono(
        &p,
        Rect::from_center_size(r.left_center() + vec2(20., 0.), Vec2::splat(19.)),
        icono,
        tono,
    );
    p.text(
        r.left_center() + vec2(39., 0.),
        Align2::LEFT_CENTER,
        titulo,
        FontId::proportional(14.),
        color_texto(),
    );
    p.text(
        r.right_center() - vec2(12., 0.),
        Align2::RIGHT_CENTER,
        valor,
        FontId::proportional(15.),
        if activo { tono } else { color_texto() },
    );
    res.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// El eje horizontal utiliza los instantes de lectura, incluso si se cambia de perfil.
pub(super) fn curva(ui: &mut Ui, datos: &[(f32, f32)], nombre: &str, red: bool, color: Color32) {
    let formato = |v: f32| {
        if red {
            formatear_velocidad_red(v as f64)
        } else {
            format!("{v:.1}%")
        }
    };
    ui.horizontal(|ui| {
        ui.label(titular(nombre, 18.));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                titular(
                    datos.last().map_or("Sin lectura".into(), |v| formato(v.1)),
                    22.,
                )
                .color(color),
            );
        });
    });
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 178.), Sense::hover());
    if datos.is_empty() {
        ui.painter_at(r).text(
            r.center(),
            Align2::CENTER_CENTER,
            "Esperando mediciones",
            FontId::proportional(14.),
            color_secundario(),
        );
        return;
    }
    let p = ui.painter_at(r);
    let g = Rect::from_min_max(
        r.min + vec2(3., 13.),
        r.max - vec2(if red { 94. } else { 47. }, 29.),
    );
    let max = if red {
        datos.iter().map(|v| v.1).fold(1., f32::max)
    } else {
        100.
    };
    let tiempo = datos[0].0.max(1.);
    for k in 0..=4 {
        let t = k as f32 / 4.;
        let y = g.bottom() - g.height() * t;
        p.line_segment(
            [pos2(g.left(), y), pos2(g.right(), y)],
            Stroke::new(1_f32, color_borde()),
        );
        p.text(
            pos2(r.right(), y),
            Align2::RIGHT_CENTER,
            if red {
                formato(max * t)
            } else {
                format!("{:.0}%", max * t)
            },
            FontId::proportional(11.5),
            color_secundario(),
        );
    }
    for k in 0..=3 {
        let t = k as f32 / 3.;
        let x = g.left() + g.width() * t;
        let ancla = match k {
            0 => Align2::LEFT_BOTTOM,
            3 => Align2::RIGHT_BOTTOM,
            _ => Align2::CENTER_BOTTOM,
        };
        if k == 3 || tiempo >= 3. {
            p.text(
                pos2(x, r.bottom()),
                ancla,
                if k == 3 {
                    "Ahora".into()
                } else {
                    format!("−{:.0} s", tiempo * (1. - t))
                },
                FontId::proportional(11.5),
                color_secundario(),
            );
        }
    }
    let puntos: Vec<_> = datos
        .iter()
        .map(|(seg, v)| {
            pos2(
                g.right() - seg / tiempo * g.width(),
                g.bottom() - (v / max).clamp(0., 1.) * g.height(),
            )
        })
        .collect();
    let mut m = Mesh::default();
    for (j, v) in puntos.iter().enumerate() {
        let i = punto(&mut m, *v, color.gamma_multiply(0.32));
        punto(&mut m, pos2(v.x, g.bottom()), color.gamma_multiply(0.015));
        if j > 0 {
            m.add_triangle(i - 2, i - 1, i);
            m.add_triangle(i, i - 1, i + 1);
        }
    }
    let mut idx = puntos.len() - 1;
    if let Some(pos) = res.hover_pos().filter(|pos| g.contains(*pos)) {
        idx = (0..puntos.len())
            .min_by(|a, b| {
                (puntos[*a].x - pos.x)
                    .abs()
                    .total_cmp(&(puntos[*b].x - pos.x).abs())
            })
            .unwrap_or(idx);
        let x = puntos[idx].x;
        p.line_segment(
            [pos2(x, g.top()), pos2(x, g.bottom())],
            Stroke::new(1_f32, color_secundario()),
        );
        res.on_hover_text(format!(
            "Hace {:.1} s   ·   {}",
            datos[idx].0,
            formato(datos[idx].1)
        ));
    }
    let foco = puntos[idx];
    if puntos.len() > 1 {
        p.add(Shape::mesh(m));
        p.add(Shape::line(puntos, Stroke::new(2.3_f32, color)));
    }
    p.circle_filled(foco, 7., color.gamma_multiply(0.22));
    p.circle_filled(foco, 3.6, color);
}
