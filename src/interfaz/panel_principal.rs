use crate::modelos::Vista;
use crate::sistema::red::EstadisticasRed;
use eframe::egui;
use egui_plot::{Line, Plot, PlotPoints, Points};

const ESPACIADO_SECCION: f32 = 15.0;

#[derive(Clone, Copy)]
enum Icono {
    Marca,
    Resumen,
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
    cpu_sin_datos: bool,
    uso_cpu_actual: f32,
    promedio_cpu: f32,
    porcentaje_memoria: f32,
    memoria_usada_gb: f32,
    memoria_total_gb: f32,
    estado_cpu: &str,
    estado_memoria: &str,
    estado_general: &str,
    historial_cpu: &[f32],
    historial_memoria: &[f32],
    nombre_sistema: &str,
    version_sistema: &str,
    estadisticas_red: &EstadisticasRed,
    vista_actual: Vista,
    sistema: &sysinfo::System,
    filtro_procesos: &mut String,
) -> Option<Vista> {
    let mut nueva_vista = None;

    egui::SidePanel::left("navegacion_pulzeh")
        .resizable(false)
        .exact_width(224.0)
        .frame(
            egui::Frame::new()
                .fill(super::estilos::color_barra_lateral())
                .inner_margin(egui::Margin::same(16))
                .stroke(egui::Stroke::new(1.0_f32, super::estilos::color_borde())),
        )
        .show(contexto, |ui| {
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    mostrar_icono(ui, Icono::Marca, 72.0, super::estilos::color_acento());
                    ui.add_space(1.0);
                    ui.label(
                        egui::RichText::new("PULZEH")
                            .size(25.0)
                            .strong()
                            .color(super::estilos::color_texto()),
                    );
                    ui.label(
                        egui::RichText::new("MONITOR DE RENDIMIENTO")
                            .size(10.0)
                            .strong()
                            .color(super::estilos::color_secundario()),
                    );
                });

                ui.add_space(34.0);
                ui.label(
                    egui::RichText::new("MENÚ PRINCIPAL")
                        .small()
                        .strong()
                        .color(super::estilos::color_secundario()),
                );
                ui.add_space(12.0);

                if boton_navegacion(
                    ui,
                    Icono::Resumen,
                    "Resumen",
                    vista_actual == Vista::Dashboard,
                ) {
                    nueva_vista = Some(Vista::Dashboard);
                }
                ui.add_space(7.0);
                if boton_navegacion(
                    ui,
                    Icono::Hardware,
                    "Hardware",
                    vista_actual == Vista::Hardware,
                ) {
                    nueva_vista = Some(Vista::Hardware);
                }
                ui.add_space(7.0);
                if boton_navegacion(
                    ui,
                    Icono::Procesos,
                    "Procesos",
                    vista_actual == Vista::Procesos,
                ) {
                    nueva_vista = Some(Vista::Procesos);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.separator();
                    ui.add_space(9.0);
                    ui.label(
                        egui::RichText::new("Versión 0.2.0")
                            .small()
                            .color(super::estilos::color_secundario()),
                    );
                    ui.horizontal(|ui| {
                        ui.painter().circle_filled(
                            ui.cursor().min + egui::vec2(4.0, 9.0),
                            3.0,
                            super::componentes::color_nombre_estado("Normal"),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("MEDICIÓN LOCAL")
                                .small()
                                .color(super::estilos::color_secundario()),
                        );
                    });
                });
            });
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(super::estilos::color_fondo())
                .inner_margin(egui::Margin::same(28)),
        )
        .show(contexto, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("contenido_principal")
                .auto_shrink([false, false])
                .show(ui, |ui| match vista_actual {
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
                        );
                    }
                    Vista::Hardware => mostrar_hardware(
                        ui,
                        sistema,
                        nombre_sistema,
                        version_sistema,
                        memoria_usada_gb,
                        memoria_total_gb,
                    ),
                    Vista::Procesos => mostrar_pantalla_procesos(ui, sistema, filtro_procesos),
                });
        });

    nueva_vista
}

fn boton_navegacion(ui: &mut egui::Ui, icono: Icono, titulo: &str, seleccionado: bool) -> bool {
    let (rectangulo, respuesta) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 48.0), egui::Sense::click());
    respuesta.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, seleccionado, titulo)
    });

    let pintor = ui.painter();
    let fondo = if seleccionado {
        super::estilos::color_seleccion()
    } else if respuesta.hovered() {
        super::estilos::color_superficie_suave()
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
            super::estilos::color_acento(),
        );
    }

    let color_icono = if seleccionado {
        super::estilos::color_acento()
    } else {
        super::estilos::color_secundario()
    };
    let rectangulo_icono = egui::Rect::from_center_size(
        egui::pos2(rectangulo.left() + 30.0, rectangulo.center().y),
        egui::vec2(23.0, 23.0),
    );
    pintar_icono(pintor, rectangulo_icono, icono, color_icono);
    pintor.text(
        egui::pos2(rectangulo.left() + 54.0, rectangulo.center().y),
        egui::Align2::LEFT_CENTER,
        titulo,
        egui::FontId::proportional(15.0),
        super::estilos::color_texto(),
    );
    respuesta.clicked()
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
        Icono::Marca => {
            let x = rect.left() + ancho * 0.19;
            let y = rect.top() + ancho * 0.10;
            let radio = egui::CornerRadius::same((ancho * 0.08) as u8);
            pintor.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(x, y),
                    egui::pos2(x + ancho * 0.16, y + ancho * 0.80),
                ),
                radio,
                color,
            );
            pintor.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(x + ancho * 0.08, y),
                    egui::pos2(x + ancho * 0.67, y + ancho * 0.16),
                ),
                radio,
                color,
            );
            pintor.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(x + ancho * 0.08, y + ancho * 0.35),
                    egui::pos2(x + ancho * 0.59, y + ancho * 0.51),
                ),
                radio,
                color,
            );
            pintor.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(x + ancho * 0.59, y + ancho * 0.10),
                    egui::pos2(x + ancho * 0.75, y + ancho * 0.43),
                ),
                radio,
                color,
            );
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
    historial_cpu: &[f32],
    historial_memoria: &[f32],
    nombre_sistema: &str,
    version_sistema: &str,
    estadisticas_red: &EstadisticasRed,
) {
    mostrar_cabecera_dashboard(
        ui,
        &format!("{nombre_sistema} {version_sistema}"),
        estado_general,
    );
    ui.add_space(ESPACIADO_SECCION);

    ui.columns(2, |columnas| {
        tarjeta_recurso(
            &mut columnas[0],
            Icono::Cpu,
            "CPU",
            uso_cpu_actual,
            &format!("Promedio (1 min): {promedio_cpu:.1}%"),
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
    mostrar_tarjeta_red(ui, estadisticas_red);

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
            historial_cpu.last().copied().unwrap_or(uso_cpu_actual),
            historial_cpu.len().saturating_sub(1) as f64,
        );
        tarjeta_grafico(
            &mut columnas[1],
            "Memoria RAM",
            "historial_memoria",
            puntos_memoria,
            super::estilos::color_memoria(),
            historial_memoria
                .last()
                .copied()
                .unwrap_or(porcentaje_memoria),
            historial_memoria.len().saturating_sub(1) as f64,
        );
    });
}

fn mostrar_cabecera_dashboard(ui: &mut egui::Ui, sistema: &str, estado: &str) {
    ui.horizontal(|ui| {
        ui.heading(
            egui::RichText::new("Resumen del sistema")
                .size(31.0)
                .strong()
                .color(super::estilos::color_texto()),
        );
        ui.add_space(10.0);
        insignia_estado(ui, estado);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new("↻  Actualización cada segundo")
                    .color(super::estilos::color_secundario()),
            );
        });
    });
    ui.add_space(2.0);
    ui.label(egui::RichText::new(sistema).color(super::estilos::color_secundario()));
}

fn mostrar_cabecera(ui: &mut egui::Ui, titulo: &str, subtitulo: &str, estado: Option<&str>) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.heading(
                egui::RichText::new(titulo)
                    .size(29.0)
                    .strong()
                    .color(super::estilos::color_texto()),
            );
            ui.label(egui::RichText::new(subtitulo).color(super::estilos::color_secundario()));
        });

        if let Some(estado) = estado {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                insignia_estado(ui, estado);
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
            egui::Frame::new()
                .fill(color.gamma_multiply(0.13))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| mostrar_icono(ui, icono, 42.0, color));
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(nombre)
                            .size(19.0)
                            .strong()
                            .color(super::estilos::color_texto()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let color_estado = if estado == "Normal" {
                            color
                        } else {
                            super::componentes::color_nombre_estado(estado)
                        };
                        insignia_estado_con_color(ui, estado, color_estado);
                    });
                });
                ui.add_space(2.0);
                if sin_datos {
                    ui.label(
                        egui::RichText::new("Midiendo…")
                            .size(46.0)
                            .strong()
                            .color(super::estilos::color_secundario()),
                    );
                } else {
                    ui.label(
                        egui::RichText::new(format!("{porcentaje:.1}%"))
                            .size(47.0)
                            .strong()
                            .color(super::estilos::color_texto()),
                    );
                }
            });
        });
        ui.add_space(9.0);
        super::componentes::barra_progreso(ui, porcentaje / 100.0, color);
        ui.add_space(7.0);
        ui.label(
            egui::RichText::new(detalle)
                .small()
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
                    egui::RichText::new("Último minuto")
                        .small()
                        .color(super::estilos::color_secundario()),
                );
            });
        });
        ui.add_space(7.0);
        Plot::new(id)
            .height(214.0)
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

fn mostrar_hardware(
    ui: &mut egui::Ui,
    sistema: &sysinfo::System,
    nombre_sistema: &str,
    version_sistema: &str,
    memoria_usada_gb: f32,
    memoria_total_gb: f32,
) {
    mostrar_cabecera(ui, "Hardware", "Información detectada del equipo", None);
    ui.add_space(ESPACIADO_SECCION);

    let modelo_cpu = sistema
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim())
        .filter(|marca| !marca.is_empty())
        .unwrap_or("No disponible");
    let nucleos_logicos = sistema.cpus().len();
    let nucleos_fisicos = sysinfo::System::physical_core_count()
        .map(|cantidad| cantidad.to_string())
        .unwrap_or_else(|| "No disponible".to_string());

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
    tarjeta(ui, |ui| {
        ui.label(
            egui::RichText::new("SISTEMA OPERATIVO")
                .small()
                .strong()
                .color(super::estilos::color_acento()),
        );
        ui.add_space(8.0);
        ui.label(egui::RichText::new(nombre_sistema).size(18.0).strong());
        ui.label(
            egui::RichText::new(format!("Versión {version_sistema}"))
                .color(super::estilos::color_secundario()),
        );
    });

    ui.add_space(ESPACIADO_SECCION);
    ui.label(egui::RichText::new("Más componentes").size(19.0).strong());
    ui.add_space(9.0);
    ui.columns(2, |columnas| {
        tarjeta_pendiente(
            &mut columnas[0],
            "Gráficos",
            "La detección de GPU se añadirá en una etapa posterior.",
        );
        tarjeta_pendiente(
            &mut columnas[1],
            "Almacenamiento",
            "La lectura de unidades y espacio libre está pendiente.",
        );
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
        ui.label(egui::RichText::new(categoria).small().strong().color(color));
        ui.add_space(9.0);
        ui.label(egui::RichText::new(valor).size(18.0).strong());
        ui.add_space(3.0);
        ui.label(
            egui::RichText::new(detalle)
                .small()
                .color(super::estilos::color_secundario()),
        );
    });
}

fn tarjeta_pendiente(ui: &mut egui::Ui, titulo: &str, detalle: &str) {
    tarjeta(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(titulo).strong());
            ui.label(
                egui::RichText::new("EN PREPARACIÓN")
                    .small()
                    .color(super::estilos::color_secundario()),
            );
        });
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(detalle)
                .small()
                .color(super::estilos::color_secundario()),
        );
    });
}

fn mostrar_pantalla_procesos(ui: &mut egui::Ui, sistema: &sysinfo::System, filtro: &mut String) {
    mostrar_cabecera(
        ui,
        "Procesos activos",
        "Consumo medido por el sistema · actualización cada segundo",
        None,
    );
    ui.add_space(ESPACIADO_SECCION);

    let filtro_normalizado = filtro.to_lowercase();
    let mut procesos: Vec<_> = sistema
        .processes()
        .iter()
        .filter(|(_, proceso)| {
            proceso
                .name()
                .to_string_lossy()
                .to_lowercase()
                .contains(&filtro_normalizado)
        })
        .collect();
    procesos.sort_by(|(_, a), (_, b)| {
        b.cpu_usage()
            .total_cmp(&a.cpu_usage())
            .then_with(|| a.name().cmp(b.name()))
    });
    let cantidad_procesos = procesos.len();

    tarjeta(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Buscar proceso").strong());
            ui.add_space(10.0);
            ui.add_sized(
                [ui.available_width().min(360.0), 32.0],
                egui::TextEdit::singleline(filtro).hint_text("Nombre del proceso..."),
            );
        });
    });
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("{cantidad_procesos} procesos encontrados")).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Ordenados por uso de CPU")
                    .small()
                    .color(super::estilos::color_secundario()),
            );
        });
    });
    ui.add_space(8.0);

    tarjeta(ui, |ui| {
        egui::Grid::new("tabla_procesos")
            .striped(true)
            .num_columns(4)
            .min_col_width(60.0)
            .show(ui, |ui| {
                ui.strong("Proceso");
                ui.strong("PID");
                ui.strong("CPU");
                ui.strong("Memoria");
                ui.end_row();

                for (pid, proceso) in procesos {
                    ui.label(proceso.name().to_string_lossy());
                    ui.label(pid.to_string());
                    ui.label(format!("{:.1}%", proceso.cpu_usage()));
                    ui.label(formatear_bytes(proceso.memory()));
                    ui.end_row();
                }
            });
    });
}

/// Presenta el resumen de red y mantiene los detalles técnicos plegados.
fn mostrar_tarjeta_red(ui: &mut egui::Ui, estadisticas: &EstadisticasRed) {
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
                ui.label(
                    egui::RichText::new(format!(
                        "{} adaptadores detectados",
                        estadisticas.interfaces
                    ))
                    .small()
                    .color(super::estilos::color_secundario()),
                );
            });
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let ancho_total = ui.available_width();
            let ancho_detalles = (ancho_total * 0.25).clamp(204.0, 274.0);
            let ancho_metricas = (ancho_total - ancho_detalles - 14.0).max(430.0);

            ui.allocate_ui_with_layout(
                egui::vec2(ancho_metricas, 82.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let area_metricas = ui.available_rect_before_wrap();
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
                            super::estilos::color_memoria(),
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
                            super::estilos::color_memoria(),
                        );
                    });
                    let paso = area_metricas.width() / 4.0;
                    for indice in 1..4 {
                        let x = area_metricas.left() + paso * indice as f32;
                        ui.painter().line_segment(
                            [
                                egui::pos2(x, area_metricas.top() + 11.0),
                                egui::pos2(x, area_metricas.bottom() - 11.0),
                            ],
                            egui::Stroke::new(1.0_f32, super::estilos::color_borde()),
                        );
                    }
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                egui::vec2(ancho_detalles, 82.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    detalle_plegable(ui, "Adaptadores de red", "adaptadores_red", |ui| {
                        mostrar_detalle_adaptadores(ui, estadisticas);
                    });
                    ui.add_space(5.0);
                    detalle_plegable(
                        ui,
                        "Conexiones TCP por aplicación",
                        "conexiones_tcp",
                        |ui| mostrar_detalle_conexiones(ui, estadisticas),
                    );
                },
            );
        });
    });
}

fn metrica_red(ui: &mut egui::Ui, icono: Icono, titulo: &str, valor: &str, color: egui::Color32) {
    ui.vertical_centered(|ui| {
        ui.horizontal(|ui| {
            mostrar_icono(ui, icono, 18.0, color);
            ui.label(
                egui::RichText::new(titulo)
                    .size(13.0)
                    .color(super::estilos::color_secundario()),
            );
        });
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(valor)
                .size(20.0)
                .strong()
                .color(super::estilos::color_texto()),
        );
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
        ui.label("No se detectaron adaptadores de red.");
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
        ui.label("No se detectaron conexiones TCP activas.");
        return;
    }

    let mut conexiones_por_proceso = std::collections::BTreeMap::new();
    for conexion in &estadisticas.conexiones_tcp {
        conexiones_por_proceso
            .entry((conexion.pid, conexion.nombre_proceso.as_str()))
            .or_insert_with(Vec::new)
            .push(conexion);
    }

    egui::ScrollArea::vertical()
        .id_salt("lista_conexiones_tcp")
        .max_height(220.0)
        .show(ui, |ui| {
            for ((pid, nombre), conexiones) in conexiones_por_proceso {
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

fn tarjeta(ui: &mut egui::Ui, contenido: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(super::estilos::color_superficie())
        .stroke(egui::Stroke::new(1.0_f32, super::estilos::color_borde()))
        .corner_radius(egui::CornerRadius::same(12))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 15,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 52),
        })
        .inner_margin(egui::Margin::same(17))
        .show(ui, contenido);
}

fn formatear_bytes(bytes: u64) -> String {
    const BYTES_POR_MEGABYTE: f64 = 1_048_576.0;
    if bytes >= 1_073_741_824 {
        format!("{:.2} GB", bytes as f64 / 1_073_741_824.0)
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
