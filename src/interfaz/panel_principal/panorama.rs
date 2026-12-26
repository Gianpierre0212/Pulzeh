//! Dibujo vectorial de Inicio. El paisaje es decorativo y queda separado de las mediciones.
use super::{Icono, formatear_velocidad_red, pintar_icono, titular};
use crate::interfaz::estilos::*;
use eframe::egui::*;

fn punto(m: &mut Mesh, pos: Pos2, color: Color32) -> u32 {
    let i = m.vertices.len() as u32;
    m.colored_vertex(pos, color);
    i
}

// Un cielo en degradado y cordilleras de curvas de nivel, sin texturas ni repintado continuo.
pub(super) fn paisaje(ui: &Ui, r: Rect) {
    let p = ui.painter_at(r);
    let mut m = Mesh::default();
    let colores = [
        Color32::from_rgb(22, 36, 64),
        Color32::from_rgb(38, 47, 96),
        Color32::from_rgb(58, 42, 103),
        Color32::from_rgb(15, 91, 100),
    ];
    p.rect_filled(r, 20, colores[0]);
    let area = r.shrink(0.5);
    // La malla sigue los bordes redondeados del panel.
    let mut anterior = None;
    for i in 0..=64 {
        let t = (1. - (i as f32 * std::f32::consts::PI / 64.).cos()) * 0.5;
        let x = area.left() + t * area.width();
        let d = (20. - (x - area.left()).min(area.right() - x)).max(0.);
        let margen = 20. - (400. - d * d).max(0.).sqrt();
        let a = punto(
            &mut m,
            pos2(x, area.top() + margen),
            colores[0].lerp_to_gamma(colores[2], t),
        );
        let b = punto(
            &mut m,
            pos2(x, area.bottom() - margen),
            colores[1].lerp_to_gamma(colores[3], t),
        );
        if let Some((u, v)) = anterior {
            m.add_triangle(u, v, a);
            m.add_triangle(a, v, b);
        }
        anterior = Some((a, b));
    }
    p.add(Shape::mesh(m));
    let centro = r.min + vec2(r.width() * 0.806, r.height() * 0.48);
    let sol = Color32::from_rgb(144, 251, 222);
    for i in (1..=15).rev() {
        p.circle_filled(centro, 33. + i as f32 * 4.6, sol.gamma_multiply(0.014));
    }
    for radio in [54_f32, 68., 78.] {
        p.circle_stroke(
            centro,
            radio.min(r.height() * 0.49),
            Stroke::new(0.8_f32, sol.gamma_multiply(0.20)),
        );
    }
    p.circle_filled(centro, 35., sol);
    for i in 0..32 {
        let t = i as f32 / 31.;
        let mut linea = Vec::with_capacity(101);
        for j in 0..=100 {
            let u = j as f32 / 100.;
            let x = r.left() + r.width() * (0.405 + 0.588 * u);
            let amplitud = (u * 3.).min(1.);
            let y = 0.69
                + 0.21 * t
                + amplitud
                    * (0.13 * (u * 9. + t * 3.1).sin() + 0.057 * (u * 15. - t * 1.7).cos()
                        - 0.22 * u);
            linea.push(pos2(
                x,
                r.top()
                    + (0.65 + (y - 0.65) * ((u * 6.).min(1.) * ((1. - u) * 7.).min(1.))).min(0.95)
                        * r.height(),
            ));
        }
        let color = sol.lerp_to_gamma(Color32::from_rgb(171, 149, 255), t);
        if i == 0 {
            let mut suelo = Mesh::default();
            for (j, v) in linea.iter().enumerate() {
                let a = punto(
                    &mut suelo,
                    *v,
                    Color32::from_rgb(29, 49, 78)
                        .gamma_multiply((j.min(100 - j) as f32 / 16.).min(1.)),
                );
                punto(&mut suelo, pos2(v.x, r.bottom() - 4.), Color32::TRANSPARENT);
                if j > 0 {
                    suelo.add_triangle(a - 2, a - 1, a);
                    suelo.add_triangle(a, a - 1, a + 1);
                }
            }
            p.add(Shape::mesh(suelo));
        }
        p.add(Shape::line(
            linea,
            Stroke::new(
                if i == 0 { 1.8_f32 } else { 1. },
                color.gamma_multiply(0.82 - 0.54 * t),
            ),
        ));
    }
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
