use crate::modelos::Vista;
use crate::sistema::red::EstadisticasRed;
use eframe::egui;
use egui_plot::{Line, Plot, PlotPoints, Points};

const ESPACIADO_SECCION: f32 = 10.0;

#[derive(Clone, Copy)]
enum Icono {
    Caja,
    Disco,
    Termometro,
    Lista,
    Resumen,
    Brillo,
    Hardware,
    Procesos,
    Cpu,
    Memoria,
    Red,
    Descarga,
    Subida,
    Recibidos,
    Enviados,
}

/// Dibuja la estructura de navegación y la pantalla activa de PULZEH.
#[allow(clippy::too_many_arguments)]
pub fn mostrar(
    contexto: &egui::Context,
    logo_pulzeh: &egui::TextureHandle,
    cpu_sin_datos: bool,
    uso_cpu_actual: f32,
    promedio_cpu: f32,
    porcentaje_memoria: f32,
    memoria_usada_gb: f32,
    memoria_total_gb: f32,
    estado_cpu: &str,
    estado_memoria: &str,
    estado_general: &str,
    historial_cpu: &std::collections::VecDeque<f32>,
    historial_memoria: &std::collections::VecDeque<f32>,
    nombre_sistema: &str,
    version_sistema: &str,
    estadisticas_red: &EstadisticasRed,
    vista_actual: Vista,
    sistema: &crate::sistema::muestreo::Lectura,
    discos: &sysinfo::Disks,
    discos_fisicos: &[crate::sistema::hardware::DiscoFisico],
    filtro_procesos: &mut String,
    centro: &mut crate::modelos::Centro,
) -> Option<Vista> {
    let mut nueva_vista = None;
    // Atajos de teclado Alt+1..Alt+7 para cambiar de sección sin ratón.
    if centro.asistente.herramienta.is_none() {
        for (tecla, vista) in [
            (egui::Key::Num1, Vista::Inicio),
            (egui::Key::Num2, Vista::Dashboard),
            (egui::Key::Num3, Vista::Hardware),
            (egui::Key::Num4, Vista::Procesos),
            (egui::Key::Num5, Vista::Espacio),
            (egui::Key::Num6, Vista::Utilidades),
            (egui::Key::Num7, Vista::Centro),
            (egui::Key::Num8, Vista::Optimizar),
            (egui::Key::Num9, Vista::Internet),
        ] {
            if contexto.input_mut(|i| i.consume_key(egui::Modifiers::ALT, tecla)) {
                nueva_vista = Some(vista);
            }
        }
    }
    let ancho_logo = 96.0;
    let tamano_original_logo = logo_pulzeh.size_vec2();
    let alto_logo = ancho_logo * tamano_original_logo.y / tamano_original_logo.x;

    egui::SidePanel::left("navegacion_pulzeh")
        .resizable(false)
        .show_separator_line(!super::estilos::es_claro())
        .exact_width(197.0)
        .frame(
            egui::Frame::new()
                .fill(super::estilos::color_barra_lateral())
                .inner_margin(egui::Margin::same(16))
                .stroke(if super::estilos::es_claro() {
                    egui::Stroke::NONE
                } else {
                    egui::Stroke::new(1.0_f32, super::estilos::color_borde())
                }),
        )
        .show(contexto, |ui| {
            // Reservamos el pie antes de medir el menú, incluso en ventanas bajas.
            let alto = ui.available_height();
            let compacto = alto < 665.;
            let menu = (alto - 99.).max(1.);
            egui::ScrollArea::vertical()
                .id_salt("menu")
                .max_height(menu)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if !compacto {
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            // El PNG es transparente. El tinte conserva su alfa y da contraste al texto claro.
                            let tinta = super::estilos::tono([255, 255, 255], [18, 106, 125]);
                            ui.add_space(6.);
                            ui.add(
                                egui::Image::new(logo_pulzeh)
                                    .tint(tinta)
                                    .fit_to_exact_size(egui::vec2(ancho_logo, alto_logo)),
                            );
                            ui.add_space(3.);
                            ui.label(
                                egui::RichText::new("CONTROL DEL SISTEMA")
                                    .size(10.0)
                                    .strong()
                                    .color(super::estilos::color_secundario()),
                            );
                        });
                    } else {
                        ui.label(titular("PULZEH", 20.).color(super::estilos::color_acento()));
                    }
                    ui.add_space(10.);
                    // Navegación agrupada: principal, equipo y gestión.
                    type EntradaNav = (Vista, Icono, &'static str);
                    let grupos: [(&str, &[EntradaNav]); 3] = [
                        (
                            "Principal",
                            &[
                                (Vista::Inicio, Icono::Resumen, "Inicio"),
                                (Vista::Optimizar, Icono::Brillo, "Optimizar"),
                                (Vista::Dashboard, Icono::Procesos, "Rendimiento"),
                            ],
                        ),
                        (
                            "Equipo",
                            &[
                                (Vista::Hardware, Icono::Hardware, "Hardware"),
                                (Vista::Procesos, Icono::Lista, "Procesos"),
                                (Vista::Espacio, Icono::Disco, "Almacenamiento"),
                                (Vista::Internet, Icono::Red, "Internet"),
                            ],
                        ),
                        (
                            "Gestión",
                            &[
                                (Vista::Utilidades, Icono::Caja, "Herramientas"),
                                (Vista::Centro, Icono::Brillo, "Preferencias"),
                            ],
                        ),
                    ];
                    for (indice, (grupo, entradas)) in grupos.into_iter().enumerate() {
                        if indice > 0 {
                            ui.add_space(if compacto { 4. } else { 10. });
                        }
                        if !compacto {
                            ui.label(
                                egui::RichText::new(grupo.to_uppercase())
                                    .size(10.0)
                                    .strong()
                                    .color(super::estilos::color_secundario()),
                            );
                            ui.add_space(2.);
                        }
                        ui.spacing_mut().item_spacing.y = if compacto { 4. } else { 6. };
                        for &(vista, icono, titulo) in entradas {
                            let atajo = match vista {
                                Vista::Inicio => "Alt+1",
                                Vista::Dashboard => "Alt+2",
                                Vista::Hardware => "Alt+3",
                                Vista::Procesos => "Alt+4",
                                Vista::Espacio => "Alt+5",
                                Vista::Utilidades => "Alt+6",
                                Vista::Centro => "Alt+7",
                                Vista::Optimizar => "Alt+8",
                                Vista::Internet => "Alt+9",
                            };
                            if boton_navegacion(ui, icono, titulo, vista_actual == vista, atajo) {
                                nueva_vista = Some(vista);
                            }
                        }
                    }
                });
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                use super::estilos::*;
                let (r, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 82.),
                    egui::Sense::hover(),
                );
                let p = ui.painter();
                p.rect_filled(r, 13., color_superficie_suave());
                let color = if centro.perfil.intervalo_segundos(centro.ahorro) > 1 {
                    color_ambar()
                } else {
                    color_acento()
                };
                let punto = r.min + egui::vec2(16., 19.);
                p.circle_filled(punto, 7., color.gamma_multiply(0.15));
                p.circle_filled(punto, 3.5, color);
                p.text(
                    punto + egui::vec2(13., 0.),
                    egui::Align2::LEFT_CENTER,
                    if centro.perfil.intervalo_segundos(centro.ahorro) > 1 {
                        "Ahorro"
                    } else {
                        "En vivo"
                    },
                    egui::FontId::proportional(15.),
                    color,
                );
                p.text(
                    r.right_top() + egui::vec2(-12., 19.),
                    egui::Align2::RIGHT_CENTER,
                    if centro.perfil.intervalo_segundos(centro.ahorro) > 1 {
                        "Cada 3 s"
                    } else {
                        "Cada 1 s"
                    },
                    egui::FontId::proportional(12.),
                    color_secundario(),
                );
                p.text(
                    r.min + egui::vec2(12., 41.),
                    egui::Align2::LEFT_CENTER,
                    match (centro.alerta_cpu.activa, centro.alerta_ram.activa) {
                        (true, true) => "CPU y RAM altas",
                        (true, false) => "CPU alta",
                        (false, true) => "RAM alta",
                        _ => "Sin alertas",
                    },
                    egui::FontId::proportional(13.),
                    if centro.alerta_cpu.activa || centro.alerta_ram.activa {
                        color_coral()
                    } else {
                        color_secundario()
                    },
                );
                p.text(
                    r.min + egui::vec2(12., 63.),
                    egui::Align2::LEFT_CENTER,
                    concat!("PULZEH   /   v", env!("CARGO_PKG_VERSION")),
                    egui::FontId::proportional(12.),
                    color_secundario(),
                );
            });
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(super::estilos::color_fondo())
                .inner_margin(egui::Margin::symmetric(7, 0)),
        )
        .show(contexto, |ui| {
            // El carril tiene ancho fijo para que las tarjetas no salten al aparecer la barra.
            ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
            ui.spacing_mut().scroll.bar_width = 7.;
            ui.spacing_mut().scroll.floating_allocated_width = 0.;
            ui.spacing_mut().scroll.floating_width = 4.;
            egui::ScrollArea::vertical()
                .id_salt(("contenido_principal", vista_actual as u8))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(15, 22))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            match vista_actual {
                                Vista::Optimizar => {
                                    nueva_vista = nueva_vista
                                        .or_else(|| optimizacion::mostrar(ui, centro, sistema));
                                }
                                Vista::Internet => {
                                    mostrar_cabecera(
                                        ui,
                                        "Internet",
                                        "Diagnóstico de conexión y uso de la red",
                                        None,
                                    );
                                    ui.add_space(12.);
                                    tarjeta(ui, |ui| {
                                        inicio::contenido_herramienta(
                                            ui,
                                            centro,
                                            sistema,
                                            estadisticas_red,
                                            historial_cpu,
                                            historial_memoria,
                                            filtro_procesos,
                                            2,
                                            &mut nueva_vista,
                                        )
                                    });
                                    ui.add_space(12.);
                                    internet::local(ui, centro, estadisticas_red);
                                    mostrar_tarjeta_red(ui, estadisticas_red, centro);
                                }
                                Vista::Espacio => {
                                    utilidades::espacio(ui, &mut centro.utilidades, discos)
                                }
                                Vista::Utilidades => utilidades::caja(
                                    ui,
                                    &mut centro.utilidades,
                                    &centro.ultima,
                                    centro.bateria.as_ref(),
                                    &mut centro.historial,
                                ),
                                Vista::Inicio => {
                                    nueva_vista = nueva_vista.or_else(|| {
                                        inicio(
                                            ui,
                                            centro,
                                            sistema,
                                            estadisticas_red,
                                            historial_cpu,
                                            historial_memoria,
                                            filtro_procesos,
                                            discos,
                                        )
                                    });
                                }
                                Vista::Dashboard => {
                                    mostrar_dashboard(
                                        ui,
                                        cpu_sin_datos,
                                        uso_cpu_actual,
                                        promedio_cpu,
                                        porcentaje_memoria,
                                        memoria_usada_gb,
                                        memoria_total_gb,
                                        estado_cpu,
                                        estado_memoria,
                                        estado_general,
                                        historial_cpu,
                                        historial_memoria,
                                        nombre_sistema,
                                        version_sistema,
                                        estadisticas_red,
                                        centro,
                                    );
                                }
                                Vista::Centro => diagnostico(
                                    ui,
                                    centro,
                                    historial_cpu,
                                    historial_memoria,
                                    sistema,
                                ),
                                Vista::Hardware => {
                                    mostrar_hardware(
                                        ui,
                                        sistema,
                                        nombre_sistema,
                                        version_sistema,
                                        memoria_usada_gb,
                                        memoria_total_gb,
                                        discos,
                                        discos_fisicos,
                                        centro,
                                    );
                                }
                                Vista::Procesos => mostrar_pantalla_procesos(
                                    ui,
                                    sistema,
                                    filtro_procesos,
                                    centro,
                                    estadisticas_red,
                                ),
                            }
                        });
                });
        });

    nueva_vista
}

mod inicio;
mod internet;
mod optimizacion;
mod utilidades;
use inicio::{inicio, titular};
fn boton_navegacion(
    ui: &mut egui::Ui,
    icono: Icono,
    titulo: &str,
    seleccionado: bool,
    atajo: &str,
) -> bool {
    let (rectangulo, respuesta) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::click());
    respuesta.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, seleccionado, titulo)
    });
    let teclado = respuesta.has_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
    let enfocado = respuesta.has_focus();

    let acento = match icono {
        Icono::Hardware => super::estilos::color_memoria(),
        Icono::Disco => super::estilos::color_ambar(),
        Icono::Caja => super::estilos::color_rosa(),
        Icono::Lista => super::estilos::color_coral(),
        Icono::Brillo => super::estilos::color_violeta(),
        _ => super::estilos::color_acento(),
    };
    let pintor = ui.painter();
    let fondo = if seleccionado {
        acento.gamma_multiply(if super::estilos::es_claro() {
            0.10
        } else {
            0.15
        })
    } else if respuesta.hovered() {
        acento.gamma_multiply(0.07)
    } else {
        egui::Color32::TRANSPARENT
    };
    if fondo != egui::Color32::TRANSPARENT {
        pintor.rect_filled(rectangulo, egui::CornerRadius::same(11), fondo);
    }
    if seleccionado {
        pintor.rect_filled(
            egui::Rect::from_min_max(
                rectangulo.left_top() + egui::vec2(1.0, 9.0),
                rectangulo.left_bottom() + egui::vec2(4.0, -9.0),
            ),
            egui::CornerRadius::same(2),
            acento,
        );
    }

    let color_icono = if seleccionado || respuesta.hovered() {
        acento
    } else {
        super::estilos::color_secundario()
    };
    let rectangulo_icono = egui::Rect::from_center_size(
        egui::pos2(rectangulo.left() + 23.0, rectangulo.center().y),
        egui::vec2(23.0, 23.0),
    );
    pintar_icono(pintor, rectangulo_icono, icono, color_icono);
    pintor.text(
        egui::pos2(rectangulo.left() + 42.0, rectangulo.center().y),
        egui::Align2::LEFT_CENTER,
        titulo,
        egui::FontId::proportional(15.0),
        if seleccionado {
            acento
        } else {
            super::estilos::color_texto()
        },
    );
    if enfocado {
        pintor.rect_stroke(
            rectangulo,
            egui::CornerRadius::same(11),
            egui::Stroke::new(2.0_f32, acento),
            egui::StrokeKind::Inside,
        );
    }
    respuesta
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{titulo} ({atajo})"))
        .clicked()
        || teclado
}

fn mostrar_icono(ui: &mut egui::Ui, icono: Icono, tamano: f32, color: egui::Color32) {
    let (rectangulo, _) = ui.allocate_exact_size(egui::vec2(tamano, tamano), egui::Sense::hover());
    pintar_icono(ui.painter(), rectangulo, icono, color);
}

fn pintar_icono(pintor: &egui::Painter, rect: egui::Rect, icono: Icono, color: egui::Color32) {
    let ancho = rect.width().min(rect.height());
    let centro = rect.center();
    let trazo = egui::Stroke::new((ancho * 0.065).max(1.5), color);

    match icono {
        Icono::Caja => {
            for x in [-0.22, 0.22] {
                for y in [-0.22, 0.22] {
                    pintor.rect_stroke(
                        egui::Rect::from_center_size(
                            centro + egui::vec2(x, y) * ancho,
                            egui::Vec2::splat(ancho * 0.32),
                        ),
                        2.,
                        trazo,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        Icono::Lista => {
            for fila in [-0.29, 0., 0.29] {
                let c = centro + egui::vec2(0., fila * ancho);
                pintor.circle_filled(c - egui::vec2(ancho * 0.34, 0.), ancho * 0.06, color);
                pintor.line_segment(
                    [
                        c - egui::vec2(ancho * 0.16, 0.),
                        c + egui::vec2(ancho * 0.38, 0.),
                    ],
                    trazo,
                );
            }
        }
        Icono::Termometro => {
            let base = centro + egui::vec2(0., ancho * 0.23);
            pintor.circle_stroke(base, ancho * 0.18, trazo);
            pintor.circle_filled(base, ancho * 0.08, color);
            pintor.line_segment([base, centro - egui::vec2(0., ancho * 0.14)], trazo);
            let punto = |x: f32, y: f32| centro + egui::vec2(x, y) * ancho;
            pintor.add(egui::Shape::line(
                vec![
                    punto(-0.11, 0.10),
                    punto(-0.11, -0.32),
                    punto(-0.06, -0.4),
                    punto(0.06, -0.4),
                    punto(0.11, -0.32),
                    punto(0.11, 0.10),
                ],
                trazo,
            ));
            for y in [-0.29, -0.11] {
                pintor.line_segment([punto(0.21, y), punto(0.32, y)], trazo);
            }
        }
        Icono::Disco => {
            let punto = |x: f32, y: f32| centro + egui::vec2(x, y) * ancho;
            pintor.rect_stroke(
                egui::Rect::from_min_max(punto(-0.42, 0.), punto(0.42, 0.32)),
                3,
                trazo,
                egui::StrokeKind::Middle,
            );
            pintor.add(egui::Shape::line(
                vec![
                    punto(-0.42, 0.07),
                    punto(-0.27, -0.32),
                    punto(0.27, -0.32),
                    punto(0.42, 0.07),
                ],
                trazo,
            ));
            pintor.circle_filled(punto(0.23, 0.16), ancho * 0.065, color);
        }
        Icono::Brillo => {
            for i in 0..3 {
                let y = rect.top() + ancho * (0.2 + i as f32 * 0.3);
                pintor.line_segment(
                    [
                        egui::pos2(rect.left() + 2., y),
                        egui::pos2(rect.right() - 2., y),
                    ],
                    trazo,
                );
                pintor.circle_filled(
                    egui::pos2(rect.left() + ancho * if i == 1 { 0.7 } else { 0.32 }, y),
                    3.2,
                    color,
                );
            }
        }
        Icono::Resumen => {
            let techo = egui::pos2(centro.x, rect.top() + ancho * 0.12);
            let izquierda = egui::pos2(rect.left() + ancho * 0.12, centro.y - ancho * 0.05);
            let derecha = egui::pos2(rect.right() - ancho * 0.12, centro.y - ancho * 0.05);
            pintor.add(egui::Shape::convex_polygon(
                vec![techo, izquierda, derecha],
                color,
                egui::Stroke::NONE,
            ));
            let casa = egui::Rect::from_min_max(
                egui::pos2(rect.left() + ancho * 0.22, centro.y - ancho * 0.08),
                egui::pos2(rect.right() - ancho * 0.22, rect.bottom() - ancho * 0.12),
            );
            pintor.rect_filled(casa, egui::CornerRadius::same(3), color);
            let puerta = egui::Rect::from_min_max(
                egui::pos2(centro.x - ancho * 0.07, casa.bottom() - ancho * 0.22),
                egui::pos2(centro.x + ancho * 0.07, casa.bottom()),
            );
            pintor.rect_filled(
                puerta,
                egui::CornerRadius::same(2),
                super::estilos::color_seleccion(),
            );
        }
        Icono::Hardware | Icono::Cpu => {
            let chip = egui::Rect::from_center_size(centro, egui::vec2(ancho * 0.48, ancho * 0.48));
            pintor.rect_stroke(
                chip,
                egui::CornerRadius::same(4),
                trazo,
                egui::StrokeKind::Inside,
            );
            let n = 4;
            for indice in 0..n {
                let paso = (indice as f32 + 0.5) / n as f32;
                let px = egui::lerp(chip.left()..=chip.right(), paso);
                let py = egui::lerp(chip.top()..=chip.bottom(), paso);
                pintor.line_segment(
                    [
                        egui::pos2(px, chip.top() - ancho * 0.13),
                        egui::pos2(px, chip.top()),
                    ],
                    trazo,
                );
                pintor.line_segment(
                    [
                        egui::pos2(px, chip.bottom()),
                        egui::pos2(px, chip.bottom() + ancho * 0.13),
                    ],
                    trazo,
                );
                pintor.line_segment(
                    [
                        egui::pos2(chip.left() - ancho * 0.13, py),
                        egui::pos2(chip.left(), py),
                    ],
                    trazo,
                );
                pintor.line_segment(
                    [
                        egui::pos2(chip.right(), py),
                        egui::pos2(chip.right() + ancho * 0.13, py),
                    ],
                    trazo,
                );
            }
            let nucleo = chip.shrink(ancho * 0.14);
            pintor.rect_stroke(
                nucleo,
                egui::CornerRadius::same(2),
                egui::Stroke::new((ancho * 0.045).max(1.0), color.gamma_multiply(0.75)),
                egui::StrokeKind::Inside,
            );
        }
        Icono::Memoria => {
            let modulo =
                egui::Rect::from_center_size(centro, egui::vec2(ancho * 0.78, ancho * 0.48));
            pintor.rect_stroke(
                modulo,
                egui::CornerRadius::same(3),
                trazo,
                egui::StrokeKind::Inside,
            );
            for indice in 0..3 {
                let x = modulo.left() + ancho * (0.16 + indice as f32 * 0.23);
                let chip = egui::Rect::from_min_max(
                    egui::pos2(x, modulo.top() + ancho * 0.11),
                    egui::pos2(x + ancho * 0.15, modulo.bottom() - ancho * 0.12),
                );
                pintor.rect_filled(
                    chip,
                    egui::CornerRadius::same(2),
                    color.gamma_multiply(0.82),
                );
            }
            for indice in 0..5 {
                let x = modulo.left() + ancho * (0.12 + indice as f32 * 0.17);
                pintor.line_segment(
                    [
                        egui::pos2(x, modulo.bottom()),
                        egui::pos2(x, modulo.bottom() + ancho * 0.12),
                    ],
                    trazo,
                );
            }
        }
        Icono::Procesos => {
            let puntos = vec![
                egui::pos2(rect.left() + ancho * 0.06, centro.y),
                egui::pos2(rect.left() + ancho * 0.27, centro.y),
                egui::pos2(rect.left() + ancho * 0.40, rect.top() + ancho * 0.15),
                egui::pos2(rect.left() + ancho * 0.58, rect.bottom() - ancho * 0.12),
                egui::pos2(rect.left() + ancho * 0.73, rect.top() + ancho * 0.30),
                egui::pos2(rect.right() - ancho * 0.06, rect.top() + ancho * 0.30),
            ];
            pintor.add(egui::Shape::line(puntos, trazo));
        }
        Icono::Red => {
            let base = egui::pos2(centro.x, rect.bottom() - ancho * 0.20);
            for factor in [0.42_f32, 0.29, 0.16] {
                let radio = ancho * factor;
                let puntos: Vec<_> = (0..=16)
                    .map(|paso| {
                        let angulo = std::f32::consts::PI * (1.18 + paso as f32 * 0.64 / 16.0);
                        egui::pos2(base.x + radio * angulo.cos(), base.y + radio * angulo.sin())
                    })
                    .collect();
                pintor.add(egui::Shape::line(puntos, trazo));
            }
            pintor.circle_filled(base, (ancho * 0.055).max(1.5), color);
        }
        Icono::Descarga | Icono::Recibidos => pintar_flecha(pintor, rect, color, true),
        Icono::Subida | Icono::Enviados => pintar_flecha(pintor, rect, color, false),
    }
}

fn pintar_flecha(pintor: &egui::Painter, rect: egui::Rect, color: egui::Color32, abajo: bool) {
    let centro = rect.center();
    let trazo = egui::Stroke::new((rect.width() * 0.075).max(1.6), color);
    let (inicio_y, punta_y) = if abajo {
        (
            rect.top() + rect.height() * 0.18,
            rect.bottom() - rect.height() * 0.20,
        )
    } else {
        (
            rect.bottom() - rect.height() * 0.18,
            rect.top() + rect.height() * 0.20,
        )
    };
    pintor.line_segment(
        [
            egui::pos2(centro.x, inicio_y),
            egui::pos2(centro.x, punta_y),
        ],
        trazo,
    );
    let delta = rect.width() * 0.22;
    let direccion = if abajo { -1.0 } else { 1.0 };
    pintor.line_segment(
        [
            egui::pos2(centro.x - delta, punta_y + delta * direccion),
            egui::pos2(centro.x, punta_y),
        ],
        trazo,
    );
    pintor.line_segment(
        [
            egui::pos2(centro.x + delta, punta_y + delta * direccion),
            egui::pos2(centro.x, punta_y),
        ],
        trazo,
    );
}

#[allow(clippy::too_many_arguments)]
fn mostrar_dashboard(
    ui: &mut egui::Ui,
    cpu_sin_datos: bool,
    uso_cpu_actual: f32,
    promedio_cpu: f32,
    porcentaje_memoria: f32,
    memoria_usada_gb: f32,
    memoria_total_gb: f32,
    estado_cpu: &str,
    estado_memoria: &str,
    estado_general: &str,
    historial_cpu: &std::collections::VecDeque<f32>,
    historial_memoria: &std::collections::VecDeque<f32>,
    nombre_sistema: &str,
    version_sistema: &str,
    estadisticas_red: &EstadisticasRed,
    centro: &crate::modelos::Centro,
) {
    mostrar_cabecera_dashboard(
        ui,
        &format!("{nombre_sistema} {version_sistema}"),
        estado_general,
        centro,
    );
    ui.add_space(ESPACIADO_SECCION);

    ui.columns(2, |columnas| {
        tarjeta_recurso(
            &mut columnas[0],
            Icono::Cpu,
            "CPU",
            uso_cpu_actual,
            &format!("Promedio reciente: {promedio_cpu:.1}%"),
            estado_cpu,
            super::estilos::color_acento(),
            cpu_sin_datos,
        );
        tarjeta_recurso(
            &mut columnas[1],
            Icono::Memoria,
            "Memoria RAM",
            porcentaje_memoria,
            &format!("Usada: {memoria_usada_gb:.2} GB / {memoria_total_gb:.2} GB"),
            estado_memoria,
            super::estilos::color_memoria(),
            false,
        );
    });

    ui.add_space(ESPACIADO_SECCION);

    let puntos_cpu: PlotPoints = historial_cpu
        .iter()
        .enumerate()
        .map(|(indice, valor)| [indice as f64, *valor as f64])
        .collect();
    let puntos_memoria: PlotPoints = historial_memoria
        .iter()
        .enumerate()
        .map(|(indice, valor)| [indice as f64, *valor as f64])
        .collect();

    ui.columns(2, |columnas| {
        tarjeta_grafico(
            &mut columnas[0],
            "CPU",
            "historial_cpu",
            puntos_cpu,
            super::estilos::color_acento(),
            historial_cpu.back().copied().unwrap_or(uso_cpu_actual),
            historial_cpu.len().saturating_sub(1) as f64,
        );
        tarjeta_grafico(
            &mut columnas[1],
            "Memoria RAM",
            "historial_memoria",
            puntos_memoria,
            super::estilos::color_memoria(),
            historial_memoria
                .back()
                .copied()
                .unwrap_or(porcentaje_memoria),
            historial_memoria.len().saturating_sub(1) as f64,
        );
    });
    ui.add_space(ESPACIADO_SECCION);
    mostrar_tarjeta_red(ui, estadisticas_red, centro);
}

fn mostrar_cabecera_dashboard(
    ui: &mut egui::Ui,
    sistema: &str,
    estado: &str,
    centro: &crate::modelos::Centro,
) {
    let ritmo = format!("{} s", centro.perfil.intervalo_segundos(centro.ahorro));
    let gpu = centro
        .motor
        .map_or("GPU sin lectura".into(), |v| format!("GPU {v:.1}%"));
    mostrar_cabecera(
        ui,
        "Rendimiento",
        &format!("{sistema}    ·    {gpu}    ·    Actualización cada {ritmo}"),
        Some(estado),
    );
}

// Cabecera común con un acento distinto para cada sección.
fn mostrar_cabecera(ui: &mut egui::Ui, titulo: &str, subtitulo: &str, estado: Option<&str>) {
    use super::estilos::*;
    let (icono, color) = match titulo {
        "Almacenamiento" => (Icono::Disco, color_ambar()),
        "Herramientas" => (Icono::Caja, color_rosa()),
        "Internet" => (Icono::Red, color_memoria()),
        "Optimizar equipo" => (Icono::Brillo, color_violeta()),
        "Hardware" => (Icono::Hardware, color_memoria()),
        "Aplicaciones y procesos" => (Icono::Lista, super::estilos::color_coral()),
        "Preferencias y actividad" => (Icono::Brillo, super::estilos::color_violeta()),
        _ => (Icono::Procesos, color_acento()),
    };
    ui.horizontal(|ui| {
        egui::Frame::new()
            .corner_radius(17)
            .fill(color.gamma_multiply(0.12))
            .inner_margin(14)
            .show(ui, |ui| mostrar_icono(ui, icono, 31., color));
        ui.add_space(4.);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            ui.label(titular(titulo, 28.));
            ui.label(
                egui::RichText::new(subtitulo)
                    .size(14.)
                    .color(color_secundario()),
            );
        });
        if let Some(e) = estado {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                insignia_estado(ui, e)
            });
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn tarjeta_recurso(
    ui: &mut egui::Ui,
    icono: Icono,
    nombre: &str,
    porcentaje: f32,
    detalle: &str,
    estado: &str,
    color: egui::Color32,
    sin_datos: bool,
) {
    tarjeta(ui, |ui| {
        ui.horizontal(|ui| {
            mostrar_icono(ui, icono, 24., color);
            ui.label(titular(nombre, 18.));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                insignia_estado_con_color(
                    ui,
                    estado,
                    if estado == "Normal" {
                        color
                    } else {
                        super::componentes::color_nombre_estado(estado)
                    },
                );
            });
        });
        ui.horizontal(|ui| {
            let texto = if sin_datos {
                "Midiendo…".into()
            } else {
                format!("{porcentaje:.1}%")
            };
            ui.label(titular(texto, if sin_datos { 28. } else { 40. }));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(115., 43.), egui::Sense::hover());
                for i in 0..24 {
                    let activo = !sin_datos && (i as f32 + 0.5) * 100. / 24. <= porcentaje;
                    let rect = egui::Rect::from_min_size(
                        r.left_bottom() + egui::vec2(i as f32 * 4.8, -(12. + i as f32 * 1.3)),
                        egui::vec2(3., 12. + i as f32 * 1.3),
                    );
                    ui.painter().rect_filled(
                        rect,
                        2,
                        if activo {
                            color
                        } else {
                            super::estilos::color_pista()
                        },
                    );
                }
            });
        });
        ui.label(
            egui::RichText::new(detalle)
                .size(14.)
                .color(super::estilos::color_secundario()),
        );
    });
}

fn tarjeta_grafico(
    ui: &mut egui::Ui,
    titulo: &str,
    id: &'static str,
    puntos: PlotPoints,
    color: egui::Color32,
    valor_actual: f32,
    ultimo_x: f64,
) {
    tarjeta(ui, |ui| {
        ui.horizontal(|ui| {
            let icono = if titulo == "CPU" {
                Icono::Cpu
            } else {
                Icono::Memoria
            };
            mostrar_icono(ui, icono, 25.0, color);
            ui.label(
                egui::RichText::new(titulo)
                    .strong()
                    .color(super::estilos::color_texto()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::Frame::new()
                    .fill(color.gamma_multiply(0.13))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!("{valor_actual:.1}%"))
                                .small()
                                .strong()
                                .color(color),
                        );
                    });
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Historial reciente")
                        .small()
                        .color(super::estilos::color_secundario()),
                );
            });
        });
        ui.add_space(7.0);
        Plot::new(id)
            .height((ui.ctx().content_rect().height() * 0.20).clamp(120., 214.))
            .show_background(false)
            // El eje vertical siempre representa el rango real de 0 a 100 %.
            .default_y_bounds(0.0, 100.0)
            // El eje temporal crece con cada muestra hasta completar el minuto.
            .default_x_bounds(0.0, ultimo_x.max(1.0))
            .show_axes([false, true])
            .show_grid([true, true])
            .y_grid_spacer(|_| {
                (0..=4)
                    .map(|indice| egui_plot::GridMark {
                        value: indice as f64 * 25.0,
                        step_size: 25.0,
                    })
                    .collect()
            })
            .y_axis_formatter(|marca, _| format!("{:.0}%", marca.value))
            // La rueda desplaza el panel; no altera el zoom ni los valores del gráfico.
            .allow_scroll(false)
            .allow_zoom(false)
            .allow_drag(false)
            .allow_double_click_reset(false)
            // No mostramos la lectura flotante x/y que tapaba el título y la curva.
            .show_x(false)
            .show_y(false)
            .cursor_color(egui::Color32::TRANSPARENT)
            .show(ui, |plot| {
                plot.line(
                    Line::new(titulo, puntos)
                        .color(color)
                        .width(2.3_f32)
                        .fill(0.0_f32)
                        .fill_alpha(0.18_f32),
                );
                plot.points(
                    Points::new("Medición actual", vec![[ultimo_x, valor_actual as f64]])
                        .color(color)
                        .radius(4.2_f32),
                );
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn mostrar_hardware(
    ui: &mut egui::Ui,
    sistema: &crate::sistema::muestreo::Lectura,
    nombre_sistema: &str,
    version_sistema: &str,
    memoria_usada_gb: f32,
    memoria_total_gb: f32,
    discos: &sysinfo::Disks,
    discos_fisicos: &[crate::sistema::hardware::DiscoFisico],
    centro: &mut crate::modelos::Centro,
) {
    mostrar_cabecera(ui, "Hardware", "Información detectada del equipo", None);
    ui.add_space(ESPACIADO_SECCION);

    let modelo_cpu = if sistema.marca.is_empty() {
        "No disponible"
    } else {
        &sistema.marca
    };
    if !centro.firmware.is_empty() {
        detalle_plegable(
            ui,
            "Placa, BIOS y módulos de memoria · SMBIOS",
            "firmware",
            |ui| {
                egui::Grid::new("modulos").striped(true).show(ui, |ui| {
                    for (titulo, dato) in &centro.firmware {
                        ui.strong(titulo);
                        ui.label(dato);
                        ui.end_row();
                    }
                });
            },
        );
        ui.add_space(10.);
    }
    let nucleos_logicos = sistema.nucleos.len();
    static FISICOS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let nucleos_fisicos = FISICOS.get_or_init(|| {
        sysinfo::System::physical_core_count().map_or_else(|| "—".into(), |v| v.to_string())
    });

    ui.columns(2, |columnas| {
        tarjeta_detalle(
            &mut columnas[0],
            "PROCESADOR",
            modelo_cpu,
            &format!("{nucleos_fisicos} núcleos físicos · {nucleos_logicos} lógicos"),
            super::estilos::color_acento(),
        );
        tarjeta_detalle(
            &mut columnas[1],
            "MEMORIA RAM",
            &format!("{memoria_total_gb:.2} GB detectados"),
            &format!("En uso: {memoria_usada_gb:.2} GB"),
            super::estilos::color_memoria(),
        );
    });

    ui.add_space(ESPACIADO_SECCION);
    ui.columns(2, |cols| {
        tarjeta_detalle(
            &mut cols[0],
            "SISTEMA OPERATIVO",
            &format!("{nombre_sistema} {version_sistema}"),
            &centro.ultima,
            super::estilos::color_acento(),
        );
        tarjeta_detalle(
            &mut cols[1],
            "GRÁFICOS",
            if centro.gpu.is_empty() {
                "Consultando adaptadores…"
            } else {
                &centro.gpu
            },
            &centro.motor.map_or_else(
                || "Actividad no disponible".into(),
                |v| format!("Motor más ocupado · {v:.1}%"),
            ),
            super::estilos::color_violeta(),
        );
    });
    ui.add_space(ESPACIADO_SECCION);
    tarjeta(ui, |ui| {
        use super::estilos::*;
        ui.horizontal(|ui| {
            ui.label(titular("Uso por núcleo lógico", 19.));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    titular(format!("CPU total   {:.1}%", sistema.cpu), 16.).color(color_acento()),
                );
            });
        });
        ui.colored_label(
            color_secundario(),
            "Lecturas instantáneas · Las alertas se calculan con la CPU total y la RAM.",
        );
        ui.add_space(8.);
        if sistema.nucleos.is_empty() {
            ui.label("Esperando datos del procesador…");
            return;
        }
        // Mantenemos cada procesador en la misma celda aunque varíen sus cifras.
        let n = ((ui.available_width() + 10.) / 185.).floor().clamp(1., 4.) as usize;
        ui.spacing_mut().item_spacing = egui::vec2(10., 10.);
        for (fila, grupo) in sistema.nucleos.chunks(n).enumerate() {
            ui.columns(n, |columnas| {
                for (i, cpu) in grupo.iter().enumerate() {
                    let ui = &mut columnas[i];
                    let (r, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 77.),
                        egui::Sense::hover(),
                    );
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let p = ui.painter();
                    p.rect_filled(r, 11., color_superficie_suave());
                    let inicio = r.min + egui::vec2(12., 18.);
                    p.text(
                        inicio,
                        egui::Align2::LEFT_CENTER,
                        format!("CPU {:02}", fila * n + i + 1),
                        egui::FontId::proportional(15.),
                        color_texto(),
                    );
                    p.text(
                        r.right_top() + egui::vec2(-12., 18.),
                        egui::Align2::RIGHT_CENTER,
                        format!("{:.1}%", cpu.uso),
                        egui::FontId::proportional(15.),
                        color_acento(),
                    );
                    let pista = egui::Rect::from_min_size(
                        inicio + egui::vec2(0., 16.),
                        egui::vec2(r.width() - 24., 7.),
                    );
                    p.rect_filled(pista, 4., color_pista());
                    let ancho = pista.width() * (cpu.uso / 100.).clamp(0., 1.);
                    if ancho > 0. {
                        p.rect_filled(
                            egui::Rect::from_min_size(pista.min, egui::vec2(ancho, 7.)),
                            4.,
                            color_acento(),
                        );
                    }
                    let frecuencia = if cpu.frecuencia > 0 {
                        format!("{} MHz", cpu.frecuencia)
                    } else {
                        "Sin frecuencia".into()
                    };
                    p.text(
                        inicio + egui::vec2(0., 40.),
                        egui::Align2::LEFT_CENTER,
                        frecuencia,
                        egui::FontId::proportional(13.),
                        color_secundario(),
                    );
                }
            });
        }
    });
    ui.add_space(ESPACIADO_SECCION);
    ui.label(
        egui::RichText::new("Volúmenes de almacenamiento")
            .size(19.0)
            .strong(),
    );
    ui.add_space(9.0);

    if discos.list().is_empty() {
        tarjeta(ui, |ui| {
            ui.label("Windows no informó volúmenes de almacenamiento.");
        });
    } else {
        for disco in discos.list() {
            tarjeta(ui, |ui| {
                ui.strong(format!(
                    "{}  {} · {}",
                    disco.mount_point().display(),
                    disco.name().to_string_lossy(),
                    disco.file_system().to_string_lossy()
                ));
                let total = disco.total_space();
                if total == 0 {
                    ui.label("Capacidad no disponible");
                    return;
                }
                let libre = disco.available_space();
                let uso = total.saturating_sub(libre) as f32 / total as f32;
                ui.label(format!(
                    "{:.1}% utilizado · {} libres de {}",
                    uso * 100.,
                    formatear_bytes(libre),
                    formatear_bytes(total)
                ));
                super::componentes::barra_progreso(
                    ui,
                    uso,
                    if uso >= 0.9 {
                        super::componentes::color_nombre_estado("Atención")
                    } else {
                        super::estilos::color_coral()
                    },
                );
            });
            ui.add_space(8.);
        }
    }
    ui.add_space(ESPACIADO_SECCION);
    if let Some(bateria) = centro.bateria.as_ref() {
        ui.add_space(ESPACIADO_SECCION);
        tarjeta(ui, |ui| {
            ui.label(titular("BATERÍA Y ENERGÍA", 13.).color(super::estilos::color_ambar()));
            ui.label(titular(bateria.resumen(), 20.));
            ui.label(bateria.detalle_capacidad());
            ui.weak("Datos nativos de Windows · refresco cada 5 s solo en equipos portátiles.");
        });
    }
    ui.add_space(ESPACIADO_SECCION);
    ui.label(egui::RichText::new("Discos físicos").size(19.0).strong());
    ui.add_space(9.0);
    if discos_fisicos.is_empty() {
        tarjeta(ui, |ui| {
            estado_vacio(
                ui,
                "No disponible: Windows no expuso detalles de discos físicos.",
            );
        });
    } else {
        for disco in discos_fisicos {
            tarjeta(ui, |ui| {
                ui.strong(disco.nombre());
                let mut detalles = vec![format!("Interfaz {}", disco.interfaz), disco.tipo.clone()];
                detalles.push(match disco.bytes {
                    Some(bytes) => formatear_bytes(bytes),
                    None => "Capacidad no disponible".into(),
                });
                ui.label(detalles.join(" · "));
                ui.horizontal_wrapped(|ui| {
                    match disco.temperatura_c {
                        Some(t) => {
                            ui.colored_label(
                                super::estilos::color_rosa(),
                                format!("Temperatura {t:.1} °C"),
                            );
                        }
                        None => {
                            ui.label("Temperatura no disponible");
                        }
                    }
                    ui.label("·");
                    ui.label(format!(
                        "Salud: {}",
                        disco.salud.as_deref().unwrap_or("No disponible")
                    ));
                });
            });
            ui.add_space(8.);
        }
    }
    ui.add_space(ESPACIADO_SECCION);
    tarjeta(ui, |ui| {
        inicio::sensores(ui, &centro.asistente.tareas);
        inicio::leer_externos(ui, &mut centro.asistente.tareas);
    });
}

fn tarjeta_detalle(
    ui: &mut egui::Ui,
    categoria: &str,
    valor: &str,
    detalle: &str,
    color: egui::Color32,
) {
    tarjeta(ui, |ui| {
        ui.set_min_height(108.);
        let icono = match categoria {
            "PROCESADOR" | "MAYOR USO DE CPU" | "CPU" => Icono::Cpu,
            "MEMORIA RAM" | "MAYOR USO DE RAM" | "RAM" => Icono::Memoria,
            "CONEXIONES TCP" => Icono::Red,
            "GRÁFICOS" => Icono::Hardware,
            _ => Icono::Resumen,
        };
        ui.horizontal(|ui| {
            egui::Frame::new()
                .fill(color.gamma_multiply(0.13))
                .corner_radius(9)
                .inner_margin(6)
                .show(ui, |ui| mostrar_icono(ui, icono, 19., color));
            ui.label(titular(categoria, 12.).color(color));
        });
        ui.add(
            egui::Label::new(
                titular(valor, if valor.chars().count() < 16 { 23. } else { 17. })
                    .color(super::estilos::color_texto()),
            )
            .truncate(),
        )
        .on_hover_text(valor);
        ui.add_space(3.0);
        ui.label(
            egui::RichText::new(detalle)
                .small()
                .color(super::estilos::color_secundario()),
        );
    });
}

fn mostrar_pantalla_procesos(
    ui: &mut egui::Ui,
    sistema: &crate::sistema::muestreo::Lectura,
    filtro: &mut String,
    centro: &mut crate::modelos::Centro,
    red: &EstadisticasRed,
) {
    mostrar_cabecera(
        ui,
        "Aplicaciones y procesos",
        "Ordena por columna o selecciona una fila para ver sus conexiones y prioridad.",
        None,
    );
    ui.add_space(ESPACIADO_SECCION);

    if sistema.procesos.is_empty() {
        ui.spinner();
        ui.label("Consultando los procesos de Windows…");
        return;
    }
    ui.columns(3, |cols| {
        let n = sistema.nucleos.len().max(1) as f32;
        let procesos = &sistema.procesos;
        let a = procesos.values().max_by(|a, b| a.cpu.total_cmp(&b.cpu));
        let b = procesos.values().max_by_key(|p| p.bytes);
        for (col, p, etiqueta, color) in [
            (0, a, "MAYOR USO DE CPU", super::estilos::color_acento()),
            (1, b, "MAYOR USO DE RAM", super::estilos::color_memoria()),
        ] {
            if let Some(p) = p {
                tarjeta_detalle(
                    &mut cols[col],
                    etiqueta,
                    &if col == 0 {
                        format!("{:.1}%", p.cpu / n)
                    } else {
                        formatear_bytes(p.bytes)
                    },
                    &p.nombre.to_string_lossy(),
                    color,
                );
            }
        }
        tarjeta_detalle(
            &mut cols[2],
            "CONEXIONES TCP",
            &red.conexiones_tcp.len().to_string(),
            &format!("{} procesos en el equipo", procesos.len()),
            super::estilos::color_coral(),
        );
    });
    ui.add_space(10.);
    detalle_plegable(
        ui,
        "Aplicaciones agrupadas · CPU, memoria y E/S",
        "por_ejecutable",
        |ui| {
            use std::collections::BTreeMap;
            let mut grupos = BTreeMap::new();
            for p in sistema.procesos.values().filter(|p| p.pid.as_u32() > 4) {
                let grupo = grupos
                    .entry(p.nombre.to_string_lossy().to_lowercase())
                    .or_insert((0, 0f32, 0u64, 0u64, 0u64));
                grupo.0 += 1;
                grupo.1 += p.cpu;
                grupo.2 += p.bytes;
                grupo.3 += p.lectura;
                grupo.4 += p.escritura;
            }
            ui.weak("Por nombre de ejecutable · E/S del último intervalo, incluida la que no corresponde a disco. La primera lectura puede ser acumulada.");
            egui::ScrollArea::vertical()
                .id_salt("grupos")
                .max_height(260.)
                .show(ui, |ui| {
                    for (nombre, (n, cpu, ram, lectura, escritura)) in grupos {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(format!("{nombre}  ×{n}")).clicked() {
                                *filtro = nombre;
                                centro.pagina = 0;
                                centro.solo_red = false;
                            }
                            ui.label(format!(
                                "CPU {:.1}%   ·   RAM {}   ·   Lectura {}   ·   Escritura {}",
                                cpu / sistema.nucleos.len().max(1) as f32,
                                formatear_bytes(ram),
                                formatear_bytes(lectura),
                                formatear_bytes(escritura)
                            ));
                        });
                    }
                });
        },
    );
    ui.add_space(10.);
    let tabla = &mut centro.tabla;
    if tabla.muestra != Some(sistema.instante) {
        tabla.tcp.clear();
        for conexion in &red.conexiones_tcp {
            *tabla.tcp.entry(conexion.pid).or_default() += 1;
        }
    }
    let tcp = &tabla.tcp;
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_sized(
                    [203., 32.],
                    egui::TextEdit::singleline(filtro).hint_text("Buscar nombre o PID"),
                )
                .changed()
            {
                centro.pagina = 0;
            }
            if ui.checkbox(&mut centro.solo_red, "Solo TCP").changed() {
                centro.pagina = 0;
            }
            ui.checkbox(&mut tabla.fija, "Fijar orden")
                .on_hover_text("Mantén las posiciones mientras cambian los valores");
            if ui.button("Reordenar").clicked() {
                tabla.ultimo_orden = None;
            }
            if ui.button("Restablecer").clicked() {
                tabla.fija = false;
                tabla.ultimo_orden = None;
                filtro.clear();
                centro.solo_red = false;
                centro.pagina = 0;
                centro.orden = 0;
                centro.inverso = false;
            }
        });
    });
    let cantidad_cpu_logica = sistema.nucleos.len().max(1) as f32;
    let criterio = (centro.orden, centro.inverso, centro.solo_red);
    let reordenar = tabla.criterio != criterio
        || tabla.busqueda != *filtro
        || tabla.ultimo_orden.is_none()
        || (!tabla.fija
            && !tabla.sobre_filas
            && tabla
                .ultimo_orden
                .is_some_and(|t| t.elapsed().as_secs() >= 5));
    if reordenar || tabla.muestra != Some(sistema.instante) {
        let filtro_normalizado = filtro.trim().to_lowercase();
        let mut procesos: Vec<_> = sistema
            .procesos
            .iter()
            .filter(|(pid, proceso)| {
                if centro.solo_red && !tcp.contains_key(&pid.as_u32()) {
                    return false;
                }
                filtro_normalizado.is_empty()
                    || pid.to_string() == filtro_normalizado
                    || proceso
                        .nombre
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&filtro_normalizado)
            })
            .collect();
        if reordenar {
            procesos.sort_unstable_by(|(pa, a), (pb, b)| {
                match centro.orden {
                    1 => b.bytes.cmp(&a.bytes),
                    2 => a.nombre.cmp(&b.nombre),
                    3 => pa.cmp(pb),
                    4 => tcp.get(&pb.as_u32()).cmp(&tcp.get(&pa.as_u32())),
                    _ => (b.cpu / cantidad_cpu_logica)
                        .total_cmp(&(a.cpu / cantidad_cpu_logica))
                        .then_with(|| a.nombre.cmp(&b.nombre)),
                }
                .then_with(|| pa.cmp(pb))
            });
            if centro.inverso {
                procesos.reverse();
            }
        }
        let claves = procesos
            .into_iter()
            .map(|(pid, p)| (*pid, p.inicio))
            .collect();
        if reordenar {
            tabla.ultimo_orden = Some(std::time::Instant::now());
        }
        tabla.filas = crate::modelos::orden_estable(&tabla.filas, claves, reordenar);
        tabla.criterio = criterio;
        tabla.busqueda.clone_from(filtro);
        tabla.muestra = Some(sistema.instante);
    }
    tabla.sobre_filas = false;
    let cantidad_procesos = tabla.filas.len();
    let procesos = &tabla.filas;

    if let Some(activa) = &centro.prioridad {
        let mut restaurada = false;
        let mut duracion = 0u64;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                super::estilos::color_acento(),
                format!(
                    "Prioridad reducida · {} · PID {}",
                    activa.nombre, activa.pid
                ),
            );
            if ui.button("Restaurar prioridad").clicked() {
                let inicio = std::time::Instant::now();
                restaurada = activa.restaurar();
                duracion = inicio.elapsed().as_millis() as u64;
                centro.ajuste = if restaurada {
                    "Ajuste finalizado"
                } else {
                    "Windows no permitió restaurar la prioridad"
                }
                .into();
            }
        });
        if restaurada {
            centro.historial.registrar(
                "Prioridad restaurada",
                &format!("PID {}", centro.prioridad.as_ref().map_or(0, |p| p.pid)),
                "Por debajo de lo normal",
                "Normal",
                duracion,
                false,
            );
            centro.prioridad = None;
        }
    }
    if let Some(activa) = &centro.eficiencia {
        let mut restaurada = false;
        let mut duracion = 0u64;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                super::estilos::color_memoria(),
                format!(
                    "Modo eficiencia activo · {} · PID {}",
                    activa.nombre, activa.pid
                ),
            );
            if ui.button("Restaurar modo eficiencia").clicked() {
                let inicio = std::time::Instant::now();
                restaurada = activa.restaurar();
                duracion = inicio.elapsed().as_millis() as u64;
                centro.ajuste = if restaurada {
                    "Modo eficiencia restaurado"
                } else {
                    "Windows no permitió restaurar el modo eficiencia"
                }
                .into();
            }
        });
        if restaurada {
            centro.historial.registrar(
                "Modo eficiencia restaurado",
                &format!("PID {}", centro.eficiencia.as_ref().map_or(0, |p| p.pid)),
                "EcoQoS activo",
                "Estado anterior",
                duracion,
                false,
            );
            centro.eficiencia = None;
        }
    }
    if !centro.ajuste.is_empty() {
        ui.label(&centro.ajuste);
    }
    if let Some((pid, inicio)) = centro.seleccionado {
        if std::mem::take(&mut centro.enfocar_detalle) {
            ui.scroll_to_cursor(Some(egui::Align::Min));
        }
        tarjeta(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(format!("Detalle · PID {pid}"));
                if ui.button("Cerrar detalle").clicked() {
                    centro.seleccionado = None;
                }
            });
            if let Some(p) = sistema
                .procesos
                .get(&sysinfo::Pid::from_u32(pid))
                .filter(|p| p.inicio == inicio)
            {
                ui.heading(p.nombre.to_string_lossy());
                ui.label(format!(
                    "CPU {:.1}%   ·   RAM {}   ·   Activo {} min   ·   PID padre {}",
                    p.cpu / cantidad_cpu_logica,
                    formatear_bytes(p.bytes),
                    p.duracion / 60,
                    p.padre.map_or_else(|| "—".into(), |v| v.to_string())
                ));
                if let Some(rx) = &centro.detalle_rx {
                    match rx.try_recv() {
                        Ok((id, fecha, d)) => {
                            centro.detalle_rx = None;
                            if (id, fecha) == (pid, inicio) {
                                centro.ruta_seleccionada = Some((pid, inicio, d.ruta.clone()));
                                centro.detalle_seleccionado = Some((pid, inicio, d));
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            centro.detalle_rx = None;
                        }
                        Err(_) => {}
                    }
                }
                if !matches!(centro.detalle_seleccionado,Some((id,fecha,_)) if (id,fecha)==(pid,inicio))
                {
                    centro.ruta_seleccionada = None;
                    centro.detalle_seleccionado = None;
                    if centro.detalle_rx.is_none() {
                        centro.detalle_rx = Some(crate::sistema::trabajos::ejecutar(move || {
                            (pid, inicio, crate::sistema::procesos::detalle(pid))
                        }));
                    }
                    ui.weak("Consultando firma y recursos…");
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(120));
                }
                match &centro.ruta_seleccionada {
                    Some((_, _, Some(ruta))) => {
                        ui.horizontal_wrapped(|ui| {
                            ui.weak("Ejecutable:");
                            ui.add(
                                egui::Label::new(egui::RichText::new(ruta).monospace()).truncate(),
                            )
                            .on_hover_text(ruta);
                        });
                    }
                    _ => {
                        ui.weak(
                            "Ruta del ejecutable no disponible (proceso protegido o ya cerrado).",
                        );
                    }
                }
                if let Some((_, _, d)) = &centro.detalle_seleccionado {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(format!(
                            "Firma: {} · Prioridad: {} · Hilos: {} · Handles: {}",
                            d.firma,
                            d.prioridad,
                            d.hilos
                                .map_or_else(|| "No disponible".into(), |v| v.to_string()),
                            d.handles
                                .map_or_else(|| "No disponible".into(), |v| v.to_string())
                        ));
                    });
                    ui.label(format!(
                        "Memoria privada: {} · Memoria de trabajo: {} · Tiempo de CPU: {}",
                        d.memoria_privada_bytes
                            .map_or_else(|| "No disponible".into(), formatear_bytes),
                        d.memoria_trabajo_bytes
                            .map_or_else(|| "No disponible".into(), formatear_bytes),
                        d.tiempo_cpu_ms.map_or_else(
                            || "No disponible".into(),
                            |ms| format!("{:.1} s", ms as f64 / 1000.)
                        )
                    ));
                }
                ui.collapsing(
                    format!("Conexiones TCP ({})", tcp.get(&pid).copied().unwrap_or(0)),
                    |ui| {
                        for c in red.conexiones_tcp.iter().filter(|c| c.pid == pid) {
                            ui.monospace(format!(
                                "{} · puerto {}",
                                c.direccion_remota, c.puerto_remoto
                            ));
                        }
                    },
                );
                if let Some(uso) = centro.gpu_pid.get(&pid) {
                    ui.label(format!("GPU · motor más ocupado del PID {uso:.1}%"));
                }
                ui.label(format!(
                    "E/S desde la muestra anterior · Lectura {}   ·   Escritura {}",
                    formatear_bytes(p.lectura),
                    formatear_bytes(p.escritura)
                ));
                if crate::sistema::inicio::permitida(
                    &p.nombre.to_string_lossy(),
                    &p.nombre.to_string_lossy(),
                ) && crate::sistema::mantenimiento::misma_sesion(pid)
                {
                    if centro.cerrar == Some((pid, inicio)) {
                        ui.weak("Guarda tus cambios. Se solicitará cerrar una ventana visible del programa sin forzar su salida.");
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Confirmar solicitud de cierre").clicked() {
                                centro.cerrar = None;
                                centro.ajuste =
                                    crate::sistema::rendimiento::solicitar_cierre(pid, inicio)
                                        .unwrap_or_else(|e| e);
                                centro.historial.registrar(
                                    "Solicitud de cierre",
                                    &centro.ajuste,
                                    "",
                                    "",
                                    0,
                                    false,
                                );
                            }
                            if ui.button("Cancelar").clicked() {
                                centro.cerrar = None;
                            }
                        });
                    } else if ui.button("Solicitar cierre normal…").clicked() {
                        centro.cerrar = Some((pid, inicio));
                    }
                }
                inicio::memoria(ui, &mut centro.asistente.tareas, p);
                ui.label(&centro.asistente.tareas.memoria);
                if centro.prioridad.is_none() {
                    ui.label("Reducir la prioridad cede CPU a otras tareas y puede ralentizar esta aplicación. Se revierte al salir de PULZEH.");
                    if ui.button("Reducir prioridad de este proceso").clicked() {
                        let reloj = std::time::Instant::now();
                        match crate::sistema::rendimiento::Prioridad::reducir(
                            pid,
                            inicio,
                            p.nombre.to_string_lossy().into_owned(),
                        ) {
                            Ok(v) => {
                                centro.historial.registrar(
                                    "Prioridad reducida",
                                    &format!("PID {pid} · {}", p.nombre.to_string_lossy()),
                                    "Normal",
                                    "Por debajo de lo normal",
                                    reloj.elapsed().as_millis() as u64,
                                    true,
                                );
                                centro.prioridad = Some(v);
                                centro.ajuste.clear();
                            }
                            Err(e) => centro.ajuste = e,
                        }
                    }
                }
                if centro.eficiencia.is_none() {
                    ui.label("Modo eficiencia (EcoQoS): Windows reduce la velocidad de ejecución de esta aplicación para ahorrar energía, sin cambiar su prioridad. Se restaura al salir de PULZEH.");
                    if ui
                        .add_enabled(
                            centro.prioridad.is_none(),
                            egui::Button::new("Activar modo eficiencia en este proceso"),
                        )
                        .on_disabled_hover_text("Restaura primero la prioridad reducida")
                        .clicked()
                    {
                        let reloj = std::time::Instant::now();
                        match crate::sistema::rendimiento::Eficiencia::activar(
                            pid,
                            inicio,
                            p.nombre.to_string_lossy().into_owned(),
                        ) {
                            Ok(v) => {
                                centro.historial.registrar(
                                    "Modo eficiencia activado",
                                    &format!("PID {pid} · {}", p.nombre.to_string_lossy()),
                                    "Desactivado",
                                    "EcoQoS activo",
                                    reloj.elapsed().as_millis() as u64,
                                    true,
                                );
                                centro.eficiencia = Some(v);
                                centro.ajuste.clear();
                            }
                            Err(e) => centro.ajuste = e,
                        }
                    }
                }
            } else {
                ui.label("El proceso ya terminó.");
            }
        });
    }
    let paginas = cantidad_procesos.div_ceil(20).max(1);
    centro.pagina = centro.pagina.min(paginas - 1);
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!("{cantidad_procesos} procesos"));
        ui.weak(if tabla.fija {
            "Orden fijo"
        } else {
            "Orden cada 5 s · se fija al apuntar"
        });
        if ui
            .add_enabled(centro.pagina > 0, egui::Button::new("Anterior"))
            .clicked()
        {
            centro.pagina -= 1;
        }
        ui.label(format!("{} / {paginas}", centro.pagina + 1));
        if ui
            .add_enabled(centro.pagina + 1 < paginas, egui::Button::new("Siguiente"))
            .clicked()
        {
            centro.pagina += 1;
        }
    });
    tarjeta(ui, |ui| {
        if procesos.is_empty() {
            estado_vacio(
                ui,
                "Sin coincidencias. Prueba otro nombre o quita el filtro TCP.",
            );
            return;
        }
        use super::estilos::*;
        let ancho = ui.available_width();
        let x = [0.025, 0.39, 0.53, 0.71, 0.92];
        let (h, _) = ui.allocate_exact_size(egui::vec2(ancho, 30.), egui::Sense::hover());
        for (i, (nombre, orden)) in [
            ("Aplicación", 2),
            ("PID", 3),
            ("CPU", 0),
            ("RAM", 1),
            ("TCP", 4),
        ]
        .into_iter()
        .enumerate()
        {
            let texto = if orden == centro.orden {
                format!(
                    "{nombre}  {}",
                    if centro.inverso != matches!(orden, 2 | 3) {
                        "↑"
                    } else {
                        "↓"
                    }
                )
            } else {
                nombre.to_owned()
            };
            let inicio = h.min + egui::vec2(ancho * x[i], 0.);
            let col = egui::Rect::from_min_max(
                inicio,
                egui::pos2(
                    h.left() + ancho * x.get(i + 1).copied().unwrap_or(1.),
                    h.bottom(),
                ),
            );
            let res = ui.interact(col, ui.id().with(("orden", i)), egui::Sense::click());
            ui.painter().text(
                col.left_center(),
                egui::Align2::LEFT_CENTER,
                texto,
                egui::FontId::proportional(14.),
                if res.hovered() || orden == centro.orden {
                    color_coral()
                } else {
                    color_secundario()
                },
            );
            if res
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                centro.inverso = orden == centro.orden && !centro.inverso;
                centro.orden = orden;
                centro.pagina = 0;
            }
        }
        let total = sistema.total.max(1) as f32;
        ui.spacing_mut().item_spacing.y = 3.;
        for (i, (pid, inicio)) in procesos
            .iter()
            .skip(centro.pagina * 20)
            .take(20)
            .enumerate()
        {
            let Some(p) = sistema.procesos.get(pid).filter(|p| p.inicio == *inicio) else {
                continue;
            };
            let clave = (pid.as_u32(), p.inicio);
            let (r, _) = ui.allocate_exact_size(egui::vec2(ancho, 38.), egui::Sense::hover());
            let res = ui.interact(r, ui.id().with(clave), egui::Sense::click());
            res.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Button,
                    true,
                    centro.seleccionado == Some(clave),
                    p.nombre.to_string_lossy().into_owned(),
                )
            });
            tabla.sobre_filas |= res.hovered() || res.is_pointer_button_down_on();
            let activo = centro.seleccionado == Some(clave);
            let enfocado = res.has_focus();
            let teclado = enfocado
                && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
            let pintor = ui.painter_at(r);
            let fondo = if activo {
                color_coral().gamma_multiply(0.12)
            } else if res.hovered() {
                color_superficie_suave()
            } else if i % 2 == 0 {
                color_barra_lateral()
            } else {
                color_superficie()
            };
            pintor.rect_filled(r, 8, fondo);
            if enfocado {
                pintor.rect_stroke(
                    r,
                    8,
                    egui::Stroke::new(2.0_f32, color_acento()),
                    egui::StrokeKind::Inside,
                );
            }
            let cpu = p.cpu / cantidad_cpu_logica;
            let nombre = p.nombre.to_string_lossy();
            for (j, (texto, color)) in [
                (nombre.to_string(), color_texto()),
                (pid.to_string(), color_secundario()),
                (format!("{cpu:.1}%"), color_acento()),
                (formatear_bytes(p.bytes), color_memoria()),
                (
                    tcp.get(&clave.0).copied().unwrap_or(0).to_string(),
                    if tcp.contains_key(&clave.0) {
                        color_coral()
                    } else {
                        color_secundario()
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let inicio = r.left_center() + egui::vec2(ancho * x[j], 0.);
                let ancho_col = ancho * (x.get(j + 1).copied().unwrap_or(1.) - x[j]) - 14.;
                let celda = egui::Rect::from_center_size(
                    inicio + egui::vec2(ancho_col / 2., 0.),
                    egui::vec2(ancho_col, 38.),
                );
                let medidor = match j {
                    2 => Some(cpu / 100.),
                    3 => Some(p.bytes as f32 / total),
                    _ => None,
                };
                if let Some(v) = medidor {
                    let pista = egui::Rect::from_min_size(
                        inicio + egui::vec2(0., 12.),
                        egui::vec2(ancho_col * 0.85, 3.),
                    );
                    pintor.rect_filled(pista, 2, color_pista());
                    pintor.rect_filled(
                        egui::Rect::from_min_size(
                            pista.min,
                            egui::vec2(pista.width() * v.clamp(0., 1.), 3.),
                        ),
                        2,
                        color,
                    );
                }
                pintor.with_clip_rect(celda).text(
                    inicio - egui::vec2(0., if medidor.is_some() { 3. } else { 0. }),
                    egui::Align2::LEFT_CENTER,
                    texto,
                    egui::FontId::proportional(14.),
                    color,
                );
            }
            if res
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("{nombre} · Ver detalles del proceso"))
                .clicked()
                || teclado
            {
                centro.seleccionado = Some(clave);
                centro.enfocar_detalle = true;
                ui.ctx().request_repaint();
            }
        }
    });
}

/// Presenta el resumen de red y mantiene los detalles técnicos plegados.
fn mostrar_tarjeta_red(
    ui: &mut egui::Ui,
    estadisticas: &EstadisticasRed,
    centro: &crate::modelos::Centro,
) {
    tarjeta(ui, |ui| {
        ui.horizontal(|ui| {
            mostrar_icono(ui, Icono::Red, 27.0, super::estilos::color_acento());
            ui.label(
                egui::RichText::new("Conectividad")
                    .size(19.0)
                    .strong()
                    .color(super::estilos::color_texto()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let etiqueta = if estadisticas.interfaces == 0 {
                    "Sin adaptadores".to_string()
                } else if estadisticas.resumen_fisico_confirmado {
                    format!(
                        "En uso para el cálculo: {} de {} adaptadores",
                        estadisticas.interfaces_fisicas_activas, estadisticas.interfaces
                    )
                } else {
                    "Tráfico agregado · tipo físico sin confirmar".to_string()
                };

                ui.label(
                    egui::RichText::new(etiqueta)
                        .small()
                        .color(super::estilos::color_secundario()),
                );
            });
        });

        ui.add_space(10.0);
        ui.columns(4, |columnas| {
            metrica_red(
                &mut columnas[0],
                Icono::Descarga,
                "Descarga",
                &formatear_velocidad_red(estadisticas.descarga_bytes_segundo),
                super::estilos::color_acento(),
            );
            metrica_red(
                &mut columnas[1],
                Icono::Subida,
                "Subida",
                &formatear_velocidad_red(estadisticas.subida_bytes_segundo),
                super::estilos::color_coral(),
            );
            metrica_red(
                &mut columnas[2],
                Icono::Recibidos,
                "Datos recibidos",
                &formatear_bytes(estadisticas.recibidos),
                super::estilos::color_acento(),
            );
            metrica_red(
                &mut columnas[3],
                Icono::Enviados,
                "Datos enviados",
                &formatear_bytes(estadisticas.enviados),
                super::estilos::color_coral(),
            );
        });
        // Ambas curvas comparten escala para comparar descarga y subida.
        let maximo = centro.red.iter().map(|(a, b)| a.max(*b)).fold(1., f64::max);
        let (area, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.), egui::Sense::hover());
        let pintor = ui.painter_at(area);
        pintor.hline(
            area.x_range(),
            area.bottom() - 1.,
            egui::Stroke::new(1_f32, super::estilos::color_borde()),
        );
        for (bajada, color) in [
            (true, super::estilos::color_acento()),
            (false, super::estilos::color_coral()),
        ] {
            let puntos: Vec<_> = centro
                .red
                .iter()
                .rev()
                .enumerate()
                .map(|(i, (a, b))| {
                    let valor = if bajada { a } else { b };
                    egui::pos2(
                        area.right() - area.width() * i as f32 / 59.,
                        area.bottom() - 2. - 34. * (*valor / maximo) as f32,
                    )
                })
                .collect();
            if puntos.len() > 1 {
                pintor.add(egui::Shape::line(puntos, egui::Stroke::new(1.8_f32, color)));
            }
        }
        ui.columns(2, |cols| {
            detalle_plegable(
                &mut cols[0],
                "Adaptadores de red",
                "adaptadores_red",
                |ui| mostrar_detalle_adaptadores(ui, estadisticas),
            );
            detalle_plegable(
                &mut cols[1],
                "Conexiones TCP por aplicación",
                "conexiones_tcp",
                |ui| mostrar_detalle_conexiones(ui, estadisticas),
            );
        });
    });
}

fn metrica_red(ui: &mut egui::Ui, icono: Icono, titulo: &str, valor: &str, color: egui::Color32) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            mostrar_icono(ui, icono, 18.0, color);
            ui.label(
                egui::RichText::new(titulo)
                    .size(13.0)
                    .color(super::estilos::color_secundario()),
            );
        });
        ui.add_space(6.0);
        ui.label(titular(valor, 20.).color(color));
    });
}

fn detalle_plegable(
    ui: &mut egui::Ui,
    titulo: &str,
    id: &'static str,
    contenido: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::new()
        .fill(super::estilos::color_superficie_suave())
        .stroke(egui::Stroke::new(1.0_f32, super::estilos::color_borde()))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            egui::CollapsingHeader::new(titulo)
                .id_salt(id)
                .show(ui, contenido);
        });
}

fn mostrar_detalle_adaptadores(ui: &mut egui::Ui, estadisticas: &EstadisticasRed) {
    if estadisticas.detalles_interfaces.is_empty() {
        estado_vacio(ui, "No se detectaron adaptadores de red.");
    }
    for interfaz in &estadisticas.detalles_interfaces {
        ui.push_id(&interfaz.nombre, |ui| {
            ui.collapsing(format!("{} · {}", interfaz.nombre, interfaz.tipo), |ui| {
                ui.label(format!("Estado: {}", interfaz.estado));
                ui.label(if interfaz.activa {
                    "Actividad reciente detectada"
                } else {
                    "Sin actividad reciente"
                });
                ui.label(format!(
                    "Velocidad de enlace: ↓ {} / ↑ {}",
                    formatear_bits_por_segundo(interfaz.velocidad_bajada_bps),
                    formatear_bits_por_segundo(interfaz.velocidad_subida_bps)
                ));
                ui.label(format!(
                    "Recibidos: {} · Enviados: {}",
                    formatear_bytes(interfaz.recibidos),
                    formatear_bytes(interfaz.enviados)
                ));
                ui.label(format!(
                    "Errores: ↓ {} · ↑ {}",
                    interfaz.errores_recibidos, interfaz.errores_enviados
                ));
            });
        });
    }
}

fn mostrar_detalle_conexiones(ui: &mut egui::Ui, estadisticas: &EstadisticasRed) {
    ui.label(
        egui::RichText::new(
            "Conexiones activas por proceso; no indica cuántos datos transfirió cada aplicación.",
        )
        .small()
        .color(super::estilos::color_secundario()),
    );
    if estadisticas.conexiones_tcp.is_empty() {
        estado_vacio(ui, "No se detectaron conexiones TCP activas.");
        return;
    }

    let mut conexiones_por_proceso = std::collections::BTreeMap::new();
    for conexion in &estadisticas.conexiones_tcp {
        conexiones_por_proceso
            .entry((conexion.pid, conexion.nombre_proceso.as_str()))
            .or_insert_with(Vec::new)
            .push(conexion);
    }
    let mut ordenadas: Vec<_> = conexiones_por_proceso.into_iter().collect();
    ordenadas.sort_unstable_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.1.cmp(b.0.1)));

    egui::ScrollArea::vertical()
        .id_salt("lista_conexiones_tcp")
        .max_height(220.0)
        .show(ui, |ui| {
            for ((pid, nombre), conexiones) in ordenadas {
                ui.push_id(pid, |ui| {
                    ui.collapsing(
                        format!("{nombre} · PID {pid} · {} conexiones", conexiones.len()),
                        |ui| {
                            for (indice, conexion) in conexiones.iter().enumerate() {
                                ui.push_id(indice, |ui| {
                                    ui.label(format!(
                                        "{} · {}:{}",
                                        conexion.estado,
                                        conexion.direccion_remota,
                                        conexion.puerto_remoto
                                    ));
                                });
                            }
                        },
                    );
                });
            }
        });
}

fn insignia_estado(ui: &mut egui::Ui, estado: &str) {
    insignia_estado_con_color(ui, estado, super::componentes::color_nombre_estado(estado));
}

fn insignia_estado_con_color(ui: &mut egui::Ui, estado: &str, color: egui::Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.14))
        .corner_radius(egui::CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!("●  {estado}"))
                    .small()
                    .strong()
                    .color(color),
            );
        });
}

/// Mensaje uniforme para estados vacíos, sin datos o listas sin resultados.
fn estado_vacio(ui: &mut egui::Ui, texto: &str) {
    ui.add_space(4.);
    ui.label(
        egui::RichText::new(texto)
            .size(14.)
            .color(super::estilos::color_secundario()),
    );
    ui.add_space(4.);
}

fn tarjeta(ui: &mut egui::Ui, contenido: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(super::estilos::color_superficie())
        .stroke(egui::Stroke::new(1.0_f32, super::estilos::color_borde()))
        .corner_radius(egui::CornerRadius::same(16))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 15,
            spread: 0,
            color: egui::Color32::from_black_alpha(if super::estilos::es_claro() {
                14
            } else {
                52
            }),
        })
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            contenido(ui);
        });
}

fn formatear_bytes(bytes: u64) -> String {
    const BYTES_POR_MEGABYTE: f64 = 1_000_000.0;
    if (1..5000).contains(&bytes) {
        return "< 0.01 MB".into();
    }
    if bytes >= 1_000_000_000 {
        format!("{:.2} GB", bytes as f64 / 1_000_000_000.0)
    } else {
        format!("{:.2} MB", bytes as f64 / BYTES_POR_MEGABYTE)
    }
}

fn formatear_velocidad_red(bytes_por_segundo: f64) -> String {
    let bits_por_segundo = bytes_por_segundo * 8.0;
    if bits_por_segundo >= 1_000_000.0 {
        format!("{:.1} Mbps", bits_por_segundo / 1_000_000.0)
    } else if bits_por_segundo >= 1_000.0 {
        format!("{:.1} Kbps", bits_por_segundo / 1_000.0)
    } else {
        format!("{bits_por_segundo:.0} bps")
    }
}

fn formatear_bits_por_segundo(bits_por_segundo: u64) -> String {
    const BITS_POR_MEGABIT: f64 = 1_000_000.0;
    if bits_por_segundo >= 1_000_000 {
        format!("{:.1} Mbps", bits_por_segundo as f64 / BITS_POR_MEGABIT)
    } else if bits_por_segundo > 0 {
        format!("{:.0} Kbps", bits_por_segundo as f64 / 1_000.0)
    } else {
        "No disponible".to_string()
    }
}

fn diagnostico(
    ui: &mut egui::Ui,
    c: &mut crate::modelos::Centro,
    cpu: &std::collections::VecDeque<f32>,
    ram: &std::collections::VecDeque<f32>,
    sistema: &crate::sistema::muestreo::Lectura,
) {
    mostrar_cabecera(
        ui,
        "Preferencias y actividad",
        "Ajusta la frecuencia, las alertas y los informes de esta sesión.",
        None,
    );
    ui.add_space(12.);
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Apariencia", 17.));
            for (claro, nombre) in [(false, "Oscuro"), (true, "Claro")] {
                ui.selectable_value(&mut c.claro, claro, nombre);
            }
            ui.add_space(12.);
            ui.checkbox(&mut c.reducir_movimiento, "Reducir movimiento")
                .on_hover_text("Pausa las ondas y el pulso de Inicio");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for color in [
                    super::estilos::color_coral(),
                    super::estilos::color_violeta(),
                    super::estilos::color_memoria(),
                    super::estilos::color_acento(),
                ] {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(15., 15.), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 7., color);
                }
            });
        });
    });
    ui.add_space(10.);
    tarjeta(ui, |ui| {
        ui.label(titular("Perfil de uso", 17.));
        ui.horizontal_wrapped(|ui| {
            for perfil in crate::sistema::perfiles::Perfil::TODOS {
                ui.selectable_value(&mut c.perfil, perfil, perfil.nombre());
            }
        });
        ui.label(c.perfil.descripcion());
        if ui.button("Preparar recomendaciones del perfil").clicked() {
            c.plan = Some(c.perfil.acciones());
            c.asistente.empezar();
            c.mensaje = "Plan actualizado. Abre Optimizar para revisarlo.".into();
        }
    });
    ui.add_space(10.);
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Inicio de PULZEH y evolución de batería", 17.));
            ui.weak(match c.arranque_ms {
                Some(ms) => format!("Primer fotograma a los {ms} ms del inicio del proceso"),
                None => "Tiempo de arranque aún sin medir".into(),
            });
        });
        if let Some(b) = &c.bateria {
            ui.label(format!("Estado actual: {}", b.resumen()));
            if c.historial_bateria.len() >= 2 {
                let min = c.historial_bateria.iter().map(|v| v.0).min().unwrap_or(0);
                let max = c.historial_bateria.iter().map(|v| v.0).max().unwrap_or(0);
                ui.weak(format!(
                    "{} cambios registrados en esta sesión · mínimo {min}% · máximo {max}%",
                    c.historial_bateria.len()
                ));
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width().max(120.), 36.),
                    egui::Sense::hover(),
                );
                let n = c.historial_bateria.len();
                let ancho = rect.width() / n as f32;
                for (i, (porcentaje, conectado)) in c.historial_bateria.iter().enumerate() {
                    let alto = rect.height() * (f32::from(*porcentaje) / 100.).clamp(0.02, 1.);
                    let barra = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + i as f32 * ancho, rect.bottom() - alto),
                        egui::pos2(rect.left() + (i as f32 + 0.85) * ancho, rect.bottom()),
                    );
                    ui.painter().rect_filled(
                        barra,
                        1.,
                        if *conectado {
                            super::estilos::color_acento()
                        } else {
                            super::estilos::color_memoria()
                        },
                    );
                }
            } else {
                ui.weak("La serie de batería se llena con el uso; se muestran cambios reales.");
            }
        } else {
            ui.weak("Equipo de escritorio: no se consulta batería.");
        }
    });
    ui.add_space(12.);
    ui.columns(2, |cols| {
        for (col, datos, nombre, color) in [
            (&cpu, "CPU", super::estilos::color_acento()),
            (&ram, "RAM", super::estilos::color_memoria()),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (a, b, d))| (i, a, b, d))
        {
            let resumen = if datos.is_empty() {
                "Esperando datos".into()
            } else {
                format!(
                    "Media {:.1}% · Pico {:.1}%",
                    datos.iter().sum::<f32>() / datos.len() as f32,
                    datos.iter().copied().fold(0f32, f32::max)
                )
            };
            tarjeta_detalle(
                &mut cols[col],
                nombre,
                &resumen,
                &format!("Últimas {} muestras", datos.len()),
                color,
            );
        }
    });
    ui.add_space(15.);
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            mostrar_icono(ui, Icono::Procesos, 23., super::estilos::color_violeta());
            ui.label(titular("Consumo y alertas", 19.));
            if let Some(p) = sistema
                .procesos
                .get(&sysinfo::Pid::from_u32(std::process::id()))
            {
                ui.colored_label(
                    super::estilos::color_memoria(),
                    format!(
                        "PULZEH   {} de RAM  ·  {:.1}% CPU",
                        formatear_bytes(p.bytes),
                        p.cpu / sistema.nucleos.len().max(1) as f32
                    ),
                );
            }
        });
        let media = |v: &std::collections::VecDeque<f32>| {
            v.iter().rev().take(10).sum::<f32>() / v.len().clamp(1, 10) as f32
        };
        let consejo = if cpu.len() < 3 {
            "Recopilando muestras para el diagnóstico…"
        } else if media(ram) >= c.limite as f32 {
            "Presión de memoria sostenida. Ordena Procesos por RAM y cierra las aplicaciones que ya no uses."
        } else if media(cpu) >= c.limite as f32 {
            "CPU elevada. Ordena Procesos por CPU y revisa la prioridad de las tareas secundarias."
        } else {
            "CPU y memoria por debajo de tu umbral en el promedio reciente."
        };
        ui.label(consejo);
        ui.separator();
        ui.columns(2, |cols| {
            for (i, col) in cols.iter_mut().enumerate() {
                egui::Frame::new()
                    .fill(super::estilos::color_barra_lateral())
                    .inner_margin(14)
                    .corner_radius(11)
                    .show(col, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(68.);
                        if i == 0 {
                            ui.label(titular("Frecuencia de lectura", 16.));
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut c.ahorro, false, "En vivo · 1 s");
                                ui.selectable_value(&mut c.ahorro, true, "Ahorro · 3 s");
                            });
                        } else {
                            ui.label(titular("Alerta de CPU o RAM", 16.)).on_hover_text("El aviso lateral requiere tres lecturas seguidas en el límite o por encima. Se retira tras tres lecturas al menos cinco puntos por debajo.");
                            ui.spacing_mut().slider_width = ui.available_width() - 86.;
                            ui.add(egui::Slider::new(&mut c.limite, 50..=100).suffix("%"));
                        }
                    });
            }
        });
        ui.add_space(5.);
        ui.horizontal_wrapped(|ui| {
            if inicio::accion_color(ui, "Guardar preferencias", super::estilos::color_violeta()) {
                c.guardar();
            }
            ui.label(&c.mensaje);
        });
        ui.separator();
        if let Some(p) = sistema.procesos.values().max_by_key(|p| p.bytes) {
            ui.label(format!(
                "Mayor uso de RAM · {} · {}",
                p.nombre.to_string_lossy(),
                formatear_bytes(p.bytes)
            ));
        }
        if let Some(p) = sistema
            .procesos
            .values()
            .max_by(|a, b| a.cpu.total_cmp(&b.cpu))
        {
            ui.label(format!(
                "Mayor uso de CPU · {} · {:.1}%",
                p.nombre.to_string_lossy(),
                p.cpu / sistema.nucleos.len().max(1) as f32
            ));
        }
    });
    ui.add_space(15.);
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Historial de la sesión", 19.));
            if ui.button("Copiar informe").clicked() {
                use std::fmt::Write;
                let mut informe =
                    String::from("Muestra;CPU (%);RAM (%);Descarga (B/s);Subida (B/s)\n");
                for (i, ((a, b), (d, u))) in cpu.iter().zip(ram).zip(&c.red).enumerate() {
                    let _ = writeln!(informe, "{};{a:.1};{b:.1};{d:.0};{u:.0}", i + 1);
                }
                ui.ctx().copy_text(informe);
                c.mensaje = "Informe copiado al portapapeles".into();
            }
        });
        if c.avisos.is_empty() {
            estado_vacio(ui, "Sin cambios de alerta registrados.");
        } else {
            if ui.button("Vaciar historial de alertas").clicked() {
                c.avisos.clear();
            }
            for aviso in &c.avisos {
                ui.label(aviso);
            }
        }
    });
    ui.add_space(15.);
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Seguridad del equipo (solo lectura)", 19.));
            ui.weak("PULZEH no desactiva Defender, firewall, UAC ni servicios");
        });
        ui.add_enabled_ui(c.asistente.tareas.seguridad_rx.is_none(), |ui| {
            if ui.button("Consultar protecciones").clicked() {
                c.asistente.tareas.cargar_seguridad();
            }
        });
        if c.asistente.tareas.seguridad_rx.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Leyendo estado de servicios y registro…");
            });
        }
        for estado in &c.asistente.tareas.estados_seguridad {
            ui.horizontal_wrapped(|ui| {
                ui.strong(estado.etiqueta);
                ui.label(&estado.estado);
                ui.weak(format!("· {}", estado.origen));
            });
        }
    });
    ui.add_space(15.);
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Historial de acciones", 19.));
            if let Some(e) = &c.historial.error {
                ui.colored_label(
                    super::estilos::color_coral(),
                    format!("No se guardó el historial. {e}"),
                );
            }
            ui.weak("Se guarda en %LOCALAPPDATA%\\Pulzeh-historial.tsv · máximo 100 entradas");
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Exportar CSV").clicked() {
                c.mensaje = match c.historial.exportar(false) {
                    Ok(ruta) => format!("Historial CSV exportado en {}", ruta.display()),
                    Err(e) => format!("No se pudo exportar: {e}"),
                };
            }
            if ui.button("Exportar JSON").clicked() {
                c.mensaje = match c.historial.exportar(true) {
                    Ok(ruta) => format!("Historial JSON exportado en {}", ruta.display()),
                    Err(e) => format!("No se pudo exportar: {e}"),
                };
            }
            if ui.button("Vaciar historial").clicked() {
                c.historial.limpiar();
                c.mensaje = "Historial vaciado".into();
            }
            ui.label(&c.mensaje);
        });
        if c.historial.entradas.is_empty() {
            estado_vacio(ui, "Sin acciones registradas en esta instalación.");
        } else {
            egui::ScrollArea::vertical()
                .id_salt("historial_acciones")
                .max_height(240.)
                .show(ui, |ui| {
                    for e in &c.historial.entradas {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(&e.accion);
                            ui.weak(&e.fecha_utc);
                            if e.reversible {
                                ui.colored_label(super::estilos::color_memoria(), "Reversible");
                            }
                            ui.label(&e.resultado);
                        });
                        if !e.antes.is_empty() || !e.despues.is_empty() {
                            ui.weak(format!("Antes: {} · Después: {}", e.antes, e.despues));
                        }
                        ui.add_space(3.);
                    }
                });
        }
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn formatea_unidades_decimales_de_red_y_almacenamiento() {
        assert_eq!(formatear_bytes(0), "0.00 MB");
        assert_eq!(formatear_bytes(100), "< 0.01 MB");
        assert_eq!(formatear_bytes(2_000_000), "2.00 MB");
        assert_eq!(formatear_bytes(1_500_000_000), "1.50 GB");
        assert_eq!(formatear_velocidad_red(125_000.0), "1.0 Mbps");
        assert_eq!(formatear_velocidad_red(1_000.0), "8.0 Kbps");
        assert_eq!(formatear_velocidad_red(10.0), "80 bps");
        assert_eq!(formatear_bits_por_segundo(0), "No disponible");
        assert_eq!(formatear_bits_por_segundo(500_000), "500 Kbps");
        assert_eq!(formatear_bits_por_segundo(1_500_000), "1.5 Mbps");
    }
}
