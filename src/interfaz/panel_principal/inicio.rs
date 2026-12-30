use super::panorama;
use super::{Icono, formatear_bytes, formatear_velocidad_red, mostrar_icono, tarjeta};
use crate::{
    interfaz::estilos::*,
    modelos::{Centro, Vista},
    sistema::red::EstadisticasRed,
};
use egui::{self, Color32, RichText, Stroke, Ui, vec2};

pub(super) fn titular(t: impl Into<String>, tam: f32) -> RichText {
    let texto = RichText::new(t).size(tam);
    if titular_disponible() {
        texto.family(egui::FontFamily::Name("Titular".into()))
    } else {
        texto.strong()
    }
}

pub(super) fn accion(ui: &mut Ui, t: &str) -> bool {
    accion_color(ui, t, color_acento())
}
pub(super) fn accion_color(ui: &mut Ui, t: &str, color: Color32) -> bool {
    ui.add(
        egui::Button::new(titular(t, 14.).color(color_sobre_acento()))
            .fill(color)
            .min_size(vec2(136., 38.))
            .corner_radius(10),
    )
    .clicked()
}

fn abrir(ui: &mut Ui, t: &str, opcion: &str, mensaje: &mut String) {
    if ui.button(t).clicked() {
        let Some(windows) = std::env::var_os("SystemRoot") else {
            *mensaje = "Windows no disponible".into();
            return;
        };
        *mensaje = match std::process::Command::new(
            std::path::PathBuf::from(windows).join("explorer.exe"),
        )
        .arg(format!("ms-settings:{opcion}"))
        .spawn()
        {
            Ok(_) => "Se solicitó abrir Configuración de Windows".into(),
            Err(_) => "No se pudo abrir Configuración".into(),
        };
    }
}

// La misma herramienta comparte acento en Inicio, el asistente y su diálogo.
fn color_herramienta(tema: usize) -> Color32 {
    if tema == 1 {
        color_memoria()
    } else {
        color_acento()
    }
}
pub(super) fn muestras(
    serie: &[f32],
    tiempos: &std::collections::VecDeque<std::time::Instant>,
) -> Vec<(f32, f32)> {
    let Some(fin) = tiempos.back() else {
        return Vec::new();
    };
    let mut datos: Vec<_> = tiempos
        .iter()
        .rev()
        .zip(serie.iter().rev())
        .filter(|(_, v)| v.is_finite())
        .map(|(t, v)| (fin.saturating_duration_since(*t).as_secs_f32(), *v))
        .collect();
    datos.reverse();
    datos
}

fn portada(
    ui: &mut Ui,
    c: &mut Centro,
    cpu: &std::collections::VecDeque<f32>,
    ram: &std::collections::VecDeque<f32>,
    red: &EstadisticasRed,
    s: &crate::sistema::muestreo::Lectura,
    discos: &sysinfo::Disks,
) -> Option<Vista> {
    let mut destino = None;
    let n = c.asistente.actual.map_or(0, |r| r.cantidad);
    let revisando = c.asistente.actual.is_some() && n < 5;
    let revision = c.asistente.actual.filter(|r| r.cantidad == 5);
    let alerta = c.alerta_cpu.activa || c.alerta_ram.activa;
    let libre = crate::sistema::asistente::espacio_libre(discos);
    let ocupado = super::optimizacion::ocupado(&c.asistente.tareas);
    ui.horizontal(|ui| {
        ui.label(titular("Mi equipo", 29.));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                titular(
                    format!(
                        "●   En vivo   ·   {} s",
                        c.perfil.intervalo_segundos(c.ahorro)
                    ),
                    13.,
                )
                .color(color_memoria()),
            );
            ui.weak(&c.ultima);
        });
    });
    ui.add_space(9.);
    let titulo = if ocupado {
        "Mantenimiento en curso".into()
    } else if revisando {
        format!("Analizando el equipo   {n}/5")
    } else if cpu.is_empty() {
        "Iniciando el monitor".into()
    } else if alerta {
        "Uso elevado de recursos".into()
    } else if s.porcentaje >= c.limite as f32 || s.cpu >= c.limite as f32 {
        "Comprobando la carga".into()
    } else if libre.is_some_and(|v| v < 5_000_000_000) {
        "Poco espacio en disco".into()
    } else {
        if c.diagnostico.aviso.is_some() {
            "Revisión sugerida"
        } else {
            "Sin alertas activas"
        }
        .into()
    };
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 184.), egui::Sense::hover());
    if ui.is_rect_visible(r) {
        panorama::medidor(ui, r, ram.back().copied(), s.disponible);
        let zona = egui::Rect::from_min_max(r.min + vec2(ESPACIO_6, 16.), r.max - vec2(209., 8.));
        let mut zona = ui.new_child(egui::UiBuilder::new().id_salt("impulso").max_rect(zona));
        let ui = &mut zona;
        ui.spacing_mut().item_spacing.y = 3.;
        ui.label(
            titular("ESTADO DEL SISTEMA", 11.5)
                .extra_letter_spacing(1.4)
                .color(Color32::from_rgb(171, 196, 255)),
        );
        ui.label(titular(titulo, if r.width() < 720. { 22. } else { 28. }).color(Color32::WHITE));
        ui.label(
            RichText::new("Revisa CPU, memoria, disco y red local.")
                .size(14.)
                .color(Color32::from_rgb(221, 228, 255)),
        );
        ui.add_space(10.);
        if ui
            .add_enabled(
                !ocupado && !revisando && c.revision_procesos.guardando.is_none(),
                egui::Button::new(
                    titular(
                        if revisando {
                            "Analizando…"
                        } else {
                            "Analizar ahora   →"
                        },
                        15.,
                    )
                    .color(Color32::from_rgb(23, 34, 85)),
                )
                .min_size(vec2(180., 40.))
                .fill(Color32::from_rgb(229, 236, 255))
                .corner_radius(10),
            )
            .on_hover_text("Cinco muestras locales. No se modifican procesos.")
            .clicked()
        {
            c.asistente.empezar();
            let t = &mut c.asistente.tareas;
            t.vigilancia.solicitada = true;
            t.vigilancia.resumen.clear();
            t.resultado_impulso.clear();
        }
    }
    if let Some((texto, vista)) = &c.diagnostico.aviso {
        ui.horizontal_wrapped(|ui| {
            if ui
                .small_button(match vista {
                    Vista::Espacio => "Ver almacenamiento",
                    Vista::Internet => "Examinar red",
                    _ => "Ver procesos",
                })
                .clicked()
            {
                destino = Some(*vista);
            }
            ui.label(texto);
        });
    }
    if !c.asistente.tareas.vigilancia.resumen.is_empty() {
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            ui.label(titular(&c.asistente.tareas.vigilancia.resumen, 14.).color(color_acento()));
            if c.revision_procesos.guardando.is_none() && ui.small_button("Descartar").clicked() {
                c.asistente.tareas.vigilancia.resumen.clear();
            }
        });
    }
    if let Some(r) = revision.filter(|_| !c.asistente.tareas.vigilancia.resumen.is_empty()) {
        tarjeta(ui, |ui| {
            c.revision_procesos.recibir(ui);
            for texto in c
                .revision_procesos
                .informe
                .iter()
                .filter(|s| s.starts_with("CPU media"))
            {
                ui.weak(texto);
            }
            ui.collapsing("Memoria, arranque y Windows", |ui| {
                for texto in c
                    .revision_procesos
                    .informe
                    .iter()
                    .filter(|s| !s.starts_with("CPU media"))
                {
                    ui.weak(texto);
                }
            });
            ui.horizontal_wrapped(|ui| {
                for &(texto, vista) in &c.revision_procesos.consejos {
                    if ui.link(texto).clicked() {
                        destino = Some(vista);
                    }
                }
            });
            c.revision_procesos.exportar(ui);
            ui.collapsing("Procesos destacados en la revisión",|ui|{
            if c.revision_procesos.destacados.is_empty() {
                ui.weak("Sin datos comparables de procesos durante las cinco lecturas.");
            } else {
                ui.weak("Hasta cinco procesos por recurso en cuatro intervalos. La E/S incluye operaciones ajenas al disco.");
                for h in &c.revision_procesos.destacados {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(&h.detalle);
                        if ui
                            .push_id(&h.detalle, |ui| {
                                ui.link(format!("{} · PID {}", h.nombre, h.proceso.0))
                            })
                            .inner
                            .clicked()
                        {
                            c.seleccionado = Some(h.proceso);
                            c.enfocar_detalle = true;
                            destino = Some(Vista::Procesos);
                        }
                    });
                }
            }
            });
            let enlace = if red.interfaces == 0 {
                "Sin datos de interfaces".to_string()
            } else if red.resumen_fisico_confirmado {
                format!(
                    "{} interfaces físicas activas",
                    red.interfaces_fisicas_activas
                )
            } else {
                format!("{} interfaces visibles", red.interfaces)
            };
            ui.weak(format!(
                "Red local actual · {enlace} · ↓ {}   ↑ {}",
                formatear_velocidad_red(red.descarga_bytes_segundo),
                formatear_velocidad_red(red.subida_bytes_segundo)
            ));
            ui.horizontal_wrapped(|ui| {
                if c.revision_procesos.candidatas > 0
                    && ui.button("Revisar eficiencia de CPU").clicked()
                {
                    destino = Some(Vista::Optimizar);
                }
                if r.libre.is_some_and(|libre| libre < 5_000_000_000)
                    && ui.button("Revisar archivos").clicked()
                {
                    c.asistente.herramienta = Some(3);
                }
                if ui.button("Diagnóstico de red").clicked() {
                    c.seccion_internet = 1;
                    destino = Some(Vista::Internet);
                }
            });
        });
    }
    if ocupado
        || !c.asistente.tareas.resultado_impulso.is_empty()
        || !c.asistente.tareas.diagnostico.is_empty()
        || !c.asistente.tareas.informe.is_empty()
    {
        ui.add_space(8.);
        super::optimizacion::resultado(ui, &mut c.asistente.tareas);
    }
    ui.add_space(ESPACIO_3);
    let colores = [
        color_acento(),
        color_memoria(),
        tono([113, 195, 255], [14, 87, 158]),
        tono([244, 155, 215], [150, 39, 119]),
    ];
    let series = [
        ("CPU", Icono::Cpu, cpu.back().copied()),
        ("RAM", Icono::Memoria, ram.back().copied()),
        ("GPU", Icono::Hardware, c.motor),
        ("Red", Icono::Red, c.red.back().map(|v| v.0 as f32)),
    ];
    c.recurso_grafico = c.recurso_grafico.min(3);
    let ancho = ui.available_width();
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2((ancho * 0.27).clamp(232., 340.), 0.),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                tarjeta(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.;
                    for (i, (nombre, icono, dato)) in series.into_iter().enumerate() {
                        let valor = dato.map_or_else(
                            || {
                                if i == 2 && c.recurso_grafico != 2 {
                                    "Consultar".into()
                                } else {
                                    "Sin lectura".into()
                                }
                            },
                            |v| {
                                if i == 3 {
                                    formatear_velocidad_red(v as f64)
                                } else {
                                    format!("{v:.1}%")
                                }
                            },
                        );
                        if panorama::fila(
                            ui,
                            icono,
                            nombre,
                            &valor,
                            colores[i],
                            c.recurso_grafico == i,
                        ) {
                            c.recurso_grafico = i;
                        }
                    }
                });
            },
        );
        ui.vertical(|ui| {
            tarjeta(ui, |ui| {
                let i = c.recurso_grafico;
                let serie: Vec<f32> = match i {
                    0 => cpu.iter().copied().collect(),
                    1 => ram.iter().copied().collect(),
                    2 => c.historial_gpu.iter().copied().collect(),
                    _ => c.red.iter().map(|v| v.0 as f32).collect(),
                };
                let datos = muestras(&serie, &c.instantes);
                panorama::curva(
                    ui,
                    &datos,
                    ["Procesador", "Memoria en uso", "Motor gráfico", "Descarga"][i],
                    i == 3,
                    colores[i],
                );
            });
        });
    });
    ui.add_space(ESPACIO_4);
    // Hasta tres hallazgos ordenados por impacto observado, sin puntuación inventada.
    let mut hallazgos: Vec<(u8, &str, String, &'static str)> = Vec::new();
    let limite = f32::from(c.limite);
    if let Some(r) = revision {
        if r.ram >= limite {
            hallazgos.push((
                3,
                "Memoria alta",
                format!(
                    "Media {:.1}% en 5 muestras (umbral {}%). Revisa las aplicaciones que más RAM usan; el recorte puede recargar páginas.",
                    r.ram, c.limite
                ),
                "Revisar en Optimizar",
            ));
        }
        if r.cpu >= limite {
            hallazgos.push((
                3,
                "Procesador ocupado",
                format!(
                    "Media {:.1}% en 5 muestras (umbral {}%). Comprueba qué procesos consumen CPU antes de cambiar prioridades.",
                    r.cpu, c.limite
                ),
                "Ver procesos",
            ));
        }
        if r.libre.is_some_and(|b| b < 5_000_000_000) {
            hallazgos.push((
                2,
                "Poco espacio libre",
                format!(
                    "Quedan {} en la unidad del sistema. Revisa temporales y archivos grandes.",
                    r.libre.map_or("—".into(), formatear_bytes)
                ),
                "Abrir Almacenamiento",
            ));
        }
    }
    if red.interfaces == 0 && !cpu.is_empty() {
        hallazgos.push((
            2,
            "Red sin interfaces",
            "Windows no informa de interfaces de red. Revisa el diagnóstico de Internet.".into(),
            "Abrir Internet",
        ));
    }
    hallazgos.sort_by_key(|a| std::cmp::Reverse(a.0));
    hallazgos.truncate(3);
    if !hallazgos.is_empty() {
        tarjeta(ui, |ui| {
            ui.label(titular("Resultados de la revisión", 17.));
            for (_, titulo, detalle, accion_txt) in &hallazgos {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label(titular(*titulo, 15.).color(color_texto()));
                    if ui.link(*accion_txt).clicked() {
                        destino = Some(match *accion_txt {
                            "Abrir Almacenamiento" => Vista::Espacio,
                            "Abrir Internet" => Vista::Internet,
                            "Ver procesos" => Vista::Procesos,
                            _ => Vista::Optimizar,
                        });
                    }
                });
                ui.weak(detalle);
            }
        });
    } else if let Some(r) = revision {
        ui.label(format!(
            "Última revisión   ·   CPU {:.1}%   /   RAM {:.1}%   /   Disco libre {}",
            r.cpu,
            r.ram,
            r.libre.map_or("Sin lectura".into(), formatear_bytes)
        ));
    }
    if let Some(r) = revision
        && let Some(prev) = c.asistente.anterior
    {
        ui.add_space(ESPACIO_2);
        ui.label(
            RichText::new(format!(
                "Cambio frente a la revisión anterior · CPU {:+.1} puntos · RAM {:+.1} puntos",
                r.cpu - prev.cpu,
                r.ram - prev.ram
            ))
            .size(12.5)
            .color(color_secundario()),
        );
    }
    destino
}

#[allow(clippy::too_many_arguments)]
pub(super) fn inicio(
    ui: &mut Ui,
    c: &mut Centro,
    s: &crate::sistema::muestreo::Lectura,
    red: &EstadisticasRed,
    cpu: &std::collections::VecDeque<f32>,
    ram: &std::collections::VecDeque<f32>,
    filtro: &mut String,
    discos: &sysinfo::Disks,
) -> Option<Vista> {
    let mut destino = portada(ui, c, cpu, ram, red, s, discos);
    ui.label(titular("Accesos rápidos", 18.));
    let a = &mut c.asistente;
    let mut abrir_panel = None;
    let herramientas = [
        (
            1,
            "Liberar RAM",
            if a.tareas.vigilancia.en_pausa() {
                "En pausa · 5 min"
            } else {
                "Si hay presión"
            },
            Icono::Memoria,
            color_herramienta(1),
        ),
        (
            3,
            "Limpiar disco",
            "Temporales y cachés",
            Icono::Disco,
            color_herramienta(3),
        ),
        (
            2,
            "Probar red",
            "Prueba externa",
            Icono::Red,
            color_herramienta(2),
        ),
        (
            6,
            "Temperaturas",
            "Sensores en vivo",
            Icono::Termometro,
            color_herramienta(6),
        ),
    ];
    ui.columns(4, |cols| {
        for (ui, (id, nombre, nota, icono, color)) in cols.iter_mut().zip(herramientas) {
            let (r, res) =
                ui.allocate_exact_size(vec2(ui.available_width(), 66.), egui::Sense::click());
            res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nombre));
            let enfocado = res.has_focus();
            let teclado = enfocado
                && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
            let activo = res.hovered() || enfocado;
            let sin_movimiento =
                c.reducir_movimiento || c.ahorro || c.perfil.pausa_animacion(c.ahorro);
            let avance = if sin_movimiento {
                f32::from(activo)
            } else {
                ui.ctx()
                    .animate_bool_with_time(res.id, activo, DURACION_MOVIMIENTO)
            };
            let p = ui.painter_at(r);
            p.rect_filled(
                r,
                14,
                if activo {
                    color_superficie_suave()
                } else {
                    color_superficie()
                },
            );
            if enfocado {
                p.rect_stroke(r, 14, Stroke::new(1.5_f32, color), egui::StrokeKind::Inside);
            }
            let centro = r.left_center() + vec2(28., 0.);
            p.circle_filled(centro, 17. + avance * 2., color.gamma_multiply(0.13));
            super::pintar_icono(
                &p,
                egui::Rect::from_center_size(centro, vec2(21., 21.)),
                icono,
                color,
            );
            p.text(
                r.left_center() + vec2(55., -9.),
                egui::Align2::LEFT_CENTER,
                nombre,
                egui::FontId::proportional(15.),
                color_texto(),
            );
            p.text(
                r.left_center() + vec2(55., 11.),
                egui::Align2::LEFT_CENTER,
                nota,
                egui::FontId::proportional(12.),
                color_secundario(),
            );
            if res
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(match id {
                    1 => super::optimizacion::RAM,
                    2 => "Consulta www.microsoft.com y 1.1.1.1. No cambia la configuración.",
                    _ => nota,
                })
                .clicked()
                || teclado
            {
                match id {
                    1 if !a.tareas.vigilancia.en_pausa() => a.tareas.liberar_inactivas(),
                    1 => {
                        a.tareas.resultado_impulso =
                            "Espera cinco minutos entre intentos para evitar recargas repetidas."
                                .into()
                    }
                    2 => abrir_panel = Some(2),
                    _ => abrir_panel = Some(id),
                }
            }
        }
    });
    ui.add_space(10.);

    let temas = [
        "Velocidad",
        "Memoria",
        "Red",
        "Disco",
        "Energía",
        "Resumen",
        "Temperatura",
    ];
    if let Some(tema) = egui::CollapsingHeader::new(titular("Consultar al asistente local", 15.))
        .show(ui, |ui| {
            asistente(ui, a, cpu, ram, c.limite, red, s, c.bateria.as_ref())
        })
        .body_returned
        .flatten()
    {
        abrir_panel = Some(tema);
    }
    if let Some(id) = abrir_panel {
        a.herramienta = Some(id);
        c.mensaje.clear();
        if id == 3 && a.temporales.is_none() {
            a.analizar();
        }
        if id == 1 {
            a.tareas.objetivo = None;
        }
    }
    let Some(tema) = a.herramienta else {
        return destino;
    };
    if tema == 3 && a.temporales.is_none() && a.escaneo.is_none() && a.tareas.borrando.is_none() {
        a.analizar();
    }
    let (titulo, icono, color) = herramientas
        .iter()
        .find(|v| v.0 == tema)
        .map(|v| (v.1, v.3, v.4))
        .unwrap_or((temas[tema], Icono::Procesos, color_herramienta(tema)));
    let mut cerrar = false;
    let contexto = ui.ctx().clone();
    let pantalla = contexto.content_rect();
    let modal = egui::Modal::new(egui::Id::new(("herramienta", tema)))
        .backdrop_color(
            tono([5, 12, 23], [20, 35, 59]).gamma_multiply(if es_claro() { 0.32 } else { 0.72 }),
        )
        .frame(
            egui::Frame::new()
                .inner_margin(20)
                .corner_radius(12)
                .fill(color_superficie())
                .stroke(Stroke::new(1.0_f32, color_borde())),
        )
        .show(&contexto, |ui| {
            ui.set_max_height(pantalla.height() - 84.);
            ui.set_width((pantalla.width() - 100.).min(if tema == 3 { 790. } else { 610. }));
            ui.horizontal(|ui| {
                mostrar_icono(ui, icono, 27., color);
                ui.label(titular(titulo, 23.));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    cerrar = ui.button("Cerrar").clicked();
                });
            });
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt(tema)
                .auto_shrink([false, true])
                .max_height(pantalla.height() - 162.)
                .show(ui, |ui| {
                    contenido_herramienta(ui, c, s, red, cpu, ram, filtro, tema, &mut destino);
                });
        });
    let a = &mut c.asistente;
    if cerrar || modal.should_close() || destino.is_some() {
        a.herramienta = None;
        a.temporales = None;
        a.tareas.candidatos.clear();
        a.tareas.seleccion.clear();

        a.tareas.objetivo = None;
    }
    destino
}

#[allow(clippy::too_many_arguments)]
pub(super) fn contenido_herramienta(
    ui: &mut Ui,
    c: &mut Centro,
    s: &crate::sistema::muestreo::Lectura,
    red: &EstadisticasRed,
    cpu: &std::collections::VecDeque<f32>,
    ram: &std::collections::VecDeque<f32>,
    filtro: &mut String,
    tema: usize,
    destino: &mut Option<Vista>,
) {
    let a = &mut c.asistente;
    let color = color_herramienta(tema);
    if matches!(tema, 0 | 1) && s.procesos.is_empty() {
        ui.spinner();
        ui.label("Leyendo aplicaciones…");
        return;
    }
    match tema {
        1 => {
            let t = &mut a.tareas;
            let uso = ram.back().copied().unwrap_or_default();
            ui.horizontal(|ui| {
                ui.label(titular(format!("{uso:.1}% en uso"), 20.).color(color));
                ui.label(format!("{} disponibles", formatear_bytes(s.disponible)));
            });
            super::super::componentes::barra_progreso(ui, uso / 100., color);
            ui.label(if uso < c.limite as f32 {
                "La memoria está por debajo de tu umbral. Puedes dejar que Windows la gestione."
            } else {
                "Uso elevado. Elige una aplicación que no estés usando."
            });
            ui.weak("El ajuste es temporal. Al volver a usar la aplicación, puede tardar más y recuperar la memoria.");
            if t.impulso.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Midiendo la memoria disponible después del ajuste…");
                });
                return;
            }
            if !t.resultado_impulso.is_empty() {
                ui.label(&t.resultado_impulso);
                ui.weak("Los procesos pueden compartir páginas. La memoria disponible también depende de otras tareas.");
            }
            t.seleccion.retain(|&(id, inicio)| {
                s.procesos
                    .get(&sysinfo::Pid::from_u32(id))
                    .is_some_and(|p| p.inicio == inicio)
            });
            if ui.button("Actualizar lista de aplicaciones").clicked() || t.candidatos.is_empty() {
                let mut lista: Vec<_> = s
                    .procesos
                    .values()
                    .filter(|p| {
                        p.bytes > 0
                            && s.minimizadas.contains(&p.pid.as_u32())
                            && p.inicio > 0
                            && !matches!(
                                p.nombre.to_string_lossy().to_ascii_lowercase().as_str(),
                                "explorer.exe"
                                    | "dwm.exe"
                                    | "winlogon.exe"
                                    | "csrss.exe"
                                    | "sihost.exe"
                                    | "fontdrvhost.exe"
                                    | "taskmgr.exe"
                                    | "ctfmon.exe"
                                    | "startmenuexperiencehost.exe"
                                    | "shellexperiencehost.exe"
                            )
                    })
                    .collect();
                lista.sort_unstable_by_key(|p| (std::cmp::Reverse(p.bytes), p.pid));
                t.seleccion.clear();
                t.candidatos = lista
                    .into_iter()
                    .filter(|p| crate::sistema::mantenimiento::misma_sesion(p.pid.as_u32()))
                    .take(25)
                    .map(|p| (p.pid, p.inicio))
                    .collect();
            }
            let mut visibles = 0;
            ui.horizontal(|ui| {
                ui.label(titular(format!("{} seleccionados", t.seleccion.len()), 15.));
                if ui.button("Quitar selección").clicked() {
                    t.seleccion.clear();
                }
            });
            egui::ScrollArea::vertical()
                .id_salt("impulso_ram")
                .max_height(210.)
                .show(ui, |ui| {
                    for &(pid, inicio) in &t.candidatos {
                        let Some(p) = s.procesos.get(&pid).filter(|p| p.inicio == inicio) else {
                            continue;
                        };
                        visibles += 1;
                        let clave = (p.pid.as_u32(), p.inicio);
                        let activo = t.seleccion.contains(&clave);
                        let (r, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), 40.),
                            egui::Sense::hover(),
                        );
                        let res = ui.interact(r, ui.id().with(clave), egui::Sense::click());
                        let pintor = ui.painter_at(r);
                        pintor.rect_filled(
                            r,
                            9,
                            if activo {
                                color_memoria().gamma_multiply(0.15)
                            } else if res.hovered() {
                                color_superficie_suave()
                            } else {
                                color_barra_lateral()
                            },
                        );
                        let centro = r.left_center() + vec2(18., 0.);
                        pintor.circle_stroke(
                            centro,
                            7.,
                            Stroke::new(1.5_f32, if activo { color } else { color_secundario() }),
                        );
                        if activo {
                            pintor.circle_filled(centro, 4., color);
                        }
                        let mut fila = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(egui::Rect::from_min_max(
                                    r.min + vec2(36., 0.),
                                    r.max - vec2(12., 0.),
                                ))
                                .layout(egui::Layout::right_to_left(egui::Align::Center)),
                        );
                        fila.add_sized(
                            [108., 35.],
                            egui::Label::new(titular(formatear_bytes(p.bytes), 14.).color(color)),
                        );
                        fila.add_sized([94., 35.], egui::Label::new(format!("PID {}", clave.0)));
                        fila.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(egui::Label::new(p.nombre.to_string_lossy()).truncate());
                        });
                        if res
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            if activo {
                                t.seleccion.retain(|k| *k != clave);
                            } else {
                                t.seleccion.push(clave);
                            }
                        }
                    }
                });
            if visibles == 0 {
                ui.weak("Sin procesos disponibles en esta sesión.");
            }
            if !t.seleccion.is_empty() {
                let nombres = t
                    .seleccion
                    .iter()
                    .filter_map(|(id, _)| {
                        s.procesos
                            .get(&sysinfo::Pid::from_u32(*id))
                            .map(|p| format!("{} ({id})", p.nombre.to_string_lossy()))
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.label(format!("Se revisarán · {nombres}"));
                ui.weak("Hasta dos aplicaciones inactivas y minimizadas, solo si falta memoria. Se vuelve a comprobar la actividad al aplicar.");
            }
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(!t.seleccion.is_empty(), |ui| {
                    if accion_color(ui, "Aplicar impulso", color_memoria()) {
                        t.impulsar();
                    }
                });
                if ui.button("Todos los procesos").clicked() {
                    c.orden = 1;
                    c.inverso = false;
                    c.solo_red = false;
                    c.pagina = 0;
                    c.seleccionado = None;
                    filtro.clear();
                    *destino = Some(Vista::Procesos);
                }
            });
        }
        6 => {
            sensores(ui, &a.tareas);
            leer_externos(ui, &mut a.tareas);
        }
        5 => {
            let (_, resumen) = interpretar("", cpu, ram, c.limite, red, s, c.bateria.as_ref());
            ui.label(resumen);
            if accion(ui, "Ver rendimiento") {
                *destino = Some(Vista::Dashboard);
            }
        }
        0 => {
            let n = s.logicos() as f32;
            if let Some(p) = s
                .procesos
                .values()
                .filter(|p| p.pid.as_u32() > 4 && p.pid.as_u32() != std::process::id())
                .max_by(|a, b| a.cpu.total_cmp(&b.cpu))
            {
                ui.label(titular(
                    format!(
                        "{}   ·   {:.1}% de CPU",
                        p.nombre.to_string_lossy(),
                        p.cpu / n
                    ),
                    18.,
                ));
                ui.label("Es el proceso que más CPU usa ahora. Si es una tarea secundaria, puedes reducir su prioridad.");
                ui.horizontal_wrapped(|ui| {
                    if accion(ui, "Revisar proceso") {
                        c.seleccionado = Some((p.pid.as_u32(), p.inicio));
                        c.orden = 0;
                        c.inverso = false;
                        c.solo_red = false;
                        c.pagina = 0;
                        filtro.clear();
                        *destino = Some(Vista::Procesos);
                    }
                    abrir(ui, "Aplicaciones de inicio", "startupapps", &mut c.mensaje);
                });
            }
        }
        2 => {
            ui.label(titular(
                format!(
                    "Descarga {}    ·    Subida {}",
                    formatear_velocidad_red(red.descarga_bytes_segundo),
                    formatear_velocidad_red(red.subida_bytes_segundo)
                ),
                18.,
            ));
            for interfaz in red
                .detalles_interfaces
                .iter()
                .filter(|i| i.estado == "Conectado")
            {
                ui.label(format!(
                    "{} · {} · {} errores acumulados",
                    interfaz.nombre,
                    interfaz.tipo,
                    interfaz
                        .errores_recibidos
                        .saturating_add(interfaz.errores_enviados)
                ));
            }
            ui.add_enabled_ui(a.tareas.red.is_none(), |ui| {
                super::optimizacion::comprobar_dns(ui, &mut a.tareas);
            });
            if a.tareas.red.is_some() {
                ui.spinner();
            } else if !a.tareas.diagnostico.is_empty() {
                ui.colored_label(color_acento(), &a.tareas.diagnostico);
            }
            ui.separator();
            ui.label(titular("IP, puerta de enlace y DNS", 16.));
            ui.add_enabled_ui(a.tareas.adaptadores_rx.is_none(), |ui| {
                if ui.button("Leer adaptadores con Windows").clicked() {
                    a.tareas.cargar_detalle_red();
                }
            });
            if a.tareas.adaptadores_rx.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Consultando GetAdaptersAddresses…");
                });
            } else if !a.tareas.adaptadores.is_empty() {
                for adaptador in &a.tareas.adaptadores {
                    egui::Frame::new()
                        .fill(color_barra_lateral())
                        .corner_radius(9)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.strong(format!(
                                "{} · {} · {}",
                                adaptador.nombre, adaptador.tipo, adaptador.estado
                            ));
                            ui.weak(&adaptador.descripcion);
                            let ipv4 = if adaptador.ipv4.is_empty() {
                                "sin IPv4".into()
                            } else {
                                adaptador.ipv4.join(", ")
                            };
                            let ipv6 = if adaptador.ipv6.is_empty() {
                                "sin IPv6".into()
                            } else {
                                adaptador.ipv6.join(", ")
                            };
                            ui.label(format!("IPv4: {ipv4} · IPv6: {ipv6}"));
                            ui.label(format!(
                                "Puerta de enlace: {} · DNS: {}",
                                if adaptador.puertas_enlace.is_empty() {
                                    "no disponible".into()
                                } else {
                                    adaptador.puertas_enlace.join(", ")
                                },
                                if adaptador.dns.is_empty() {
                                    "no disponible".into()
                                } else {
                                    adaptador.dns.join(", ")
                                }
                            ));
                            ui.weak(format!(
                                "Enlace negociado {} · MTU {} · MAC {}",
                                super::formatear_bits_por_segundo(adaptador.velocidad_bps),
                                adaptador.mtu,
                                if adaptador.mac.is_empty() {
                                    "no disponible"
                                } else {
                                    &adaptador.mac
                                }
                            ));
                        });
                    ui.add_space(4.);
                }
            }
            ui.separator();
            ui.label(titular("Prueba de velocidad y latencia", 16.));
            ui.colored_label(
                color_secundario(),
                "Al pulsar se descargan 5 MB y se suben 1 MB a speed.cloudflare.com (servicio externo). El diagnóstico DNS, TCP e ICMP también contacta con servidores externos.",
            );
            ui.add_enabled_ui(a.tareas.velocidad.is_none(), |ui| {
                if ui.button("Iniciar prueba de velocidad").clicked() {
                    a.tareas.probar_velocidad();
                }
            });
            if a.tareas.velocidad.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Midiendo descarga y subida reales…");
                });
            } else if !a.tareas.resultado_velocidad.detalle.is_empty() {
                ui.label(a.tareas.resultado_velocidad.resumen());
            }
            ui.collapsing("Más opciones de Windows", |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Ver conexiones").clicked() {
                        c.solo_red = true;
                        c.pagina = 0;
                        c.orden = 4;
                        c.inverso = false;
                        c.seleccionado = None;
                        filtro.clear();
                        *destino = Some(Vista::Procesos);
                    }
                    abrir(ui, "Estado de red", "network-status", &mut c.mensaje);
                    abrir(ui, "Wi-Fi", "network-wifi", &mut c.mensaje);
                    abrir(ui, "Uso de datos", "datausage", &mut c.mensaje);
                });
            });
        }
        3 => {
            disco(ui, a);
            ui.collapsing("Otras opciones de limpieza",|ui|ui.horizontal_wrapped(|ui| {
                    abrir(ui, "Almacenamiento de Windows", "storagesense", &mut c.mensaje);
                    if ui
                        .button("Más cachés y papelera…")
                        .on_hover_text("Elegir categorías en el Liberador de espacio de Windows")
                        .clicked()
                    {
                        let ruta = std::env::var_os("SystemRoot")
                            .map(|r| std::path::PathBuf::from(r).join("System32/cleanmgr.exe"));
                        let lanzado = ruta
                            .as_ref()
                            .is_some_and(|r| std::process::Command::new(r).spawn().is_ok());
                        if !lanzado {
                            c.mensaje =
                                "No se pudo abrir el liberador de espacio. Usa Almacenamiento de Windows."
                                    .into();
                        }
                    }
                    if ui.button("Ver unidades").clicked() {
                        c.seccion_hardware=2;
                        *destino = Some(Vista::Hardware);
                    }
                }));
        }
        4 => {
            ui.label(titular("Plan de energía de Windows", 18.));
            ui.label("El plan afecta a todo el equipo y permanece al salir. Alto rendimiento puede aumentar el consumo y la temperatura.");
            if a.planes.is_empty() && a.pendiente.is_none() && a.mensaje.is_empty() {
                a.energia(None);
            }
            ui.add_enabled_ui(a.pendiente.is_none(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    let mut elegido = None;
                    for (id, nombre) in &a.planes {
                        if *id == a.activo {
                            ui.colored_label(color_acento(), format!("Activo · {nombre}"));
                        } else if ui.button(format!("Activar {nombre}")).clicked() {
                            elegido = Some(id.clone());
                        }
                    }
                    if !a.previo.is_empty() && ui.button("Volver al anterior").clicked() {
                        elegido = Some(a.previo.clone());
                    }
                    if elegido.is_some() || ui.button("Actualizar").clicked() {
                        a.energia(elegido);
                    }
                    abrir(ui, "Opciones de energía", "powersleep", &mut c.mensaje);
                });
            });
            ui.weak(&a.mensaje);
        }
        _ => {
            ui.label("Selecciona un tema para continuar.");
        }
    }
    if !c.mensaje.is_empty() {
        ui.weak(&c.mensaje);
    }
}

use crate::sistema::{asistente::Asistente, mantenimiento::Tareas};

fn aplicar_ram(t: &mut Tareas, p: &crate::sistema::muestreo::Proceso) {
    t.objetivo = None;
    if t.impulso.is_none() {
        t.seleccion = vec![(p.pid.as_u32(), p.inicio)];
        t.impulsar();
        t.memoria = if t.impulso.is_some() {
            "Midiendo el cambio de memoria…".into()
        } else if t.borrando.is_some() {
            "Espera a que termine la limpieza.".into()
        } else {
            t.resultado_impulso.clone()
        };
    }
}

pub(super) fn memoria(ui: &mut Ui, t: &mut Tareas, p: &crate::sistema::muestreo::Proceso) {
    let pid = p.pid.as_u32();
    let inicio = p.inicio;
    let nombre = p.nombre.to_string_lossy();
    ui.horizontal_wrapped(|ui| {
        ui.label(titular(nombre.as_ref(), 15.));
        ui.weak(format!("PID {pid}"));
        ui.colored_label(color_memoria(), formatear_bytes(p.bytes));
        if ui
            .button("Optimizar RAM")
            .on_hover_text("Minimiza la aplicación antes de aplicar el ajuste.")
            .clicked()
        {
            t.objetivo = Some((pid, inicio));
            t.memoria.clear();
        }
    });
    if t.objetivo
        .as_ref()
        .is_some_and(|v| v.0 == pid && v.1 == inicio)
        && t.memoria.is_empty()
    {
        ui.label("Se comprobará que falta RAM y que la aplicación sigue minimizada e inactiva. El recorte puede ralentizarla al volver a usarla y la memoria puede volver a ocuparse.");
        ui.horizontal(|ui| {
            if accion_color(ui, "Aplicar a este PID", color_memoria()) {
                aplicar_ram(t, p);
            }
            if ui.button("Cancelar").clicked() {
                t.objetivo = None;
            }
        });
    }
}

pub(super) fn leer_externos(ui: &mut Ui, t: &mut Tareas) {
    ui.weak(
        "Instantánea de CPU y GPU si LibreHardwareMonitor u OpenHardwareMonitor ya están activos.",
    );
    if ui
        .add_enabled(
            t.externos_rx.is_none(),
            egui::Button::new("Consultar sensores externos"),
        )
        .clicked()
    {
        t.externos = None;
        t.externos_rx = Some(crate::sistema::trabajos::ejecutar(
            crate::sistema::proveedores::termicos,
        ));
    }
}
pub(super) fn sensores(ui: &mut Ui, t: &Tareas) {
    ui.label(titular("Temperaturas del sistema", 17.));
    let total = t.sensores.len();
    for sensor in &t.sensores {
        egui::Frame::new()
            .inner_margin(14)
            .corner_radius(12)
            .fill(color_barra_lateral())
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(&sensor.nombre);
                        ui.weak(format!("Origen: {} · IOCTL nativo", sensor.origen));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(titular(&sensor.valor, 21.).color(color_memoria()));
                    });
                });
            });
    }
    if t.consulta {
        ui.weak("Consultando sensores del sistema…");
    } else if total == 0 {
        ui.label("No disponible: Windows no expone la temperatura de CPU o GPU por APIs nativas en este equipo.");
        ui.weak("Solo se muestran temperaturas de almacenamiento cuando el firmware las informa.");
    }
    ui.weak(
        "Los discos se actualizan cada 15 s. Los sensores externos se leen solo al solicitarlos.",
    );
    if t.externos_rx.is_some() {
        ui.spinner();
    }
    if let Some(datos) = &t.externos {
        if datos.is_empty() {
            ui.weak("Sin proveedores compatibles activos o sin permisos.");
        }
        for sensor in datos {
            ui.label(format!(
                "{}  ·  {}  ·  {}",
                sensor.origen, sensor.nombre, sensor.valor
            ));
        }
    }
}

pub(super) fn disco(ui: &mut Ui, a: &mut Asistente) {
    let t = &mut a.tareas;
    if !t.informe.is_empty() {
        ui.colored_label(color_acento(), &t.informe);
    }
    if t.borrando.is_some() {
        let n = t.progreso.load(std::sync::atomic::Ordering::Relaxed);
        ui.add(
            egui::ProgressBar::new(n as f32 / t.total.max(1) as f32)
                .text(format!("{n} de {} procesados", t.total)),
        );
        if ui.button("Detener después del archivo actual").clicked() {
            t.detener.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        ui.weak("Los archivos ya eliminados no se recuperan al detener.");
        return;
    }
    if a.escaneo.is_some() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Revisando archivos temporales…");
            if ui.button("Detener análisis").clicked() {
                a.cancelar_escaneo
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
        });
        return;
    }
    {
        let mut repetir = false;
        ui.horizontal_wrapped(|ui| {
            ui.label("Sin modificar durante");
            for (dias, texto) in [(1, "24 horas"), (7, "7 días"), (30, "30 días")] {
                repetir |= ui.selectable_value(&mut a.dias, dias, texto).changed();
            }
            repetir |= ui.button("Volver a analizar").clicked();
        });
        if repetir {
            a.analizar();
            return;
        }
    }
    let Some(datos) = &mut a.temporales else {
        ui.weak("Usa Volver a analizar para obtener una lista actualizada.");
        return;
    };
    ui.label(titular(
        format!(
            "{} · {} {} para revisar",
            formatear_bytes(datos.bytes),
            datos.archivos,
            if datos.archivos == 1 {
                "archivo"
            } else {
                "archivos"
            }
        ),
        17.,
    ));
    let omitidos = datos.sin_acceso + datos.protegidos + datos.sin_identidad;
    ui.weak(format!(
        "{} · {} ubicaciones disponibles · {omitidos} omitidos por protección o acceso.",
        if datos.parcial {
            "Análisis parcial"
        } else {
            "Análisis terminado"
        },
        datos.origenes
    ));
    ui.collapsing("Qué se excluyó del análisis", |ui| {
        ui.label(format!("{} sin acceso o fecha válida · {} protegidos, enlaces o sin conexión · {} sin identidad única",
            datos.sin_acceso, datos.protegidos, datos.sin_identidad));
        ui.label(format!("{} demasiado recientes · {} archivos sin regla de limpieza", datos.recientes, datos.sin_regla));
        ui.weak("En Temp solo se incluyen archivos TMP, TEMP, CACHE, LOG, ETL y DMP. Los instaladores y los tipos desconocidos quedan fuera.");
    });
    if datos.lista.is_empty() {
        return;
    }
    use crate::sistema::mantenimiento::CATEGORIAS;
    ui.horizontal_wrapped(|ui| {
        if ui
            .button("Recomendadas · solo cachés")
            .on_hover_text("Cachés compatibles de navegadores, aplicaciones, gráficos y miniaturas. Los registros y temporales requieren selección manual.")
            .clicked()
        {
            for v in &mut datos.lista {
                v.elegido = crate::sistema::mantenimiento::recomendada(v.categoria());
            }
        }
        if ui.button("Desmarcar todo").clicked() {
            for v in &mut datos.lista {
                v.elegido = false;
            }
        }
    });
    let mut grupos = [(0_usize, 0_usize, 0_u64); CATEGORIAS.len()];
    for archivo in &datos.lista {
        let grupo = &mut grupos[archivo.categoria() - 1];
        grupo.0 += 1;
        grupo.1 += usize::from(archivo.elegido);
        grupo.2 += archivo.bytes;
    }
    ui.weak("Cierra las aplicaciones antes de limpiar sus cachés. Se omiten las que se detecten abiertas al empezar. Se reconocen perfiles Default y Profile N de Chromium y cachés compatibles de Firefox. Los temporales de Windows exigen aquí 7 días como mínimo.");
    ui.collapsing("Riesgo de cada categoría", |ui| {
        ui.label("Cachés gráficas y miniaturas · se regeneran. El primer arranque puede ser más lento.");
        ui.label("Navegadores y aplicaciones · algunos recursos se descargarán de nuevo. No se seleccionan contraseñas, cookies ni perfiles completos.");
        ui.label("Registros, informes y volcados · útiles para investigar fallos. Consérvalos si hay un problema pendiente.");
        ui.label("Temporales · revisa cada ruta. La antigüedad no garantiza que el archivo sea prescindible.");
    });
    for (i, nombre) in CATEGORIAS.iter().enumerate() {
        let (total, marcados, tamano) = grupos[i];
        if total == 0 {
            continue;
        }
        egui::Frame::new()
            .fill(color_barra_lateral())
            .corner_radius(10)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut todo = marcados == total;
                    let parcial = marcados > 0 && !todo;
                    if ui
                        .add(
                            egui::Checkbox::new(&mut todo, titular(*nombre, 15.))
                                .indeterminate(parcial),
                        )
                        .changed()
                    {
                        for archivo in datos.lista.iter_mut().filter(|v| v.categoria() == i + 1) {
                            archivo.elegido = todo;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_sized(
                            [115., 24.],
                            egui::Label::new(
                                titular(formatear_bytes(tamano), 15.).color(color_coral()),
                            ),
                        );
                        ui.weak(format!("{marcados} de {total} seleccionados"));
                    });
                });
                ui.weak(match i + 1 {
                    2..=4 | 6 => {
                        "Revisión manual · Se pierde información útil para diagnosticar fallos."
                    }
                    1 | 11 => {
                        "Precaución · Comprueba las rutas y que no haya instalaciones en curso."
                    }
                    5 | 12 | 14 => {
                        "Caché regenerable · Los juegos podrían recompilar sombreadores."
                    }
                    8..=10 | 13 | 18..=21 => {
                        "Caché web · Las páginas volverán a descargar recursos."
                    }
                    _ => "Riesgo bajo · Los archivos de caché pueden volver a generarse.",
                });
            });
    }
    let cantidad = datos.lista.iter().filter(|v| v.elegido).count();
    let bytes = datos
        .lista
        .iter()
        .filter(|v| v.elegido)
        .map(|v| v.bytes)
        .sum();
    if cantidad > 0 && t.impulso.is_some() {
        ui.weak("Espera a que finalice el ajuste de memoria antes de borrar.");
        return;
    }
    if cantidad > 0 {
        ui.colored_label(
            color_ambar(),
            "Se borrará lo seleccionado en todas las páginas sin pasar por la papelera.",
        );
        if accion_color(
            ui,
            &format!(
                "Eliminar definitivamente · {cantidad} {} · {}",
                if cantidad == 1 { "archivo" } else { "archivos" },
                formatear_bytes(bytes)
            ),
            color_coral(),
        ) {
            t.limpiar(
                std::mem::take(&mut datos.lista)
                    .into_iter()
                    .filter(|v| v.elegido)
                    .collect(),
            );
            return;
        }
    }
    ui.collapsing("Elegir archivos individuales", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (i, titulo) in std::iter::once(&"Todos")
                .chain(CATEGORIAS.iter())
                .enumerate()
            {
                if ui.selectable_value(&mut t.categoria, i, *titulo).clicked() {
                    t.pagina = 0;
                }
            }
            if ui
                .add(
                    egui::TextEdit::singleline(&mut t.buscar)
                        .hint_text("Filtrar por ruta")
                        .desired_width(185.),
                )
                .changed()
            {
                t.pagina = 0;
            }
        });
        let filtro = t.buscar.trim().to_lowercase();
        let indices: Vec<_> = datos
            .lista
            .iter()
            .enumerate()
            .filter(|(_, v)| {
                (t.categoria == 0 || t.categoria == v.categoria())
                    && (filtro.is_empty()
                        || v.ruta.to_string_lossy().to_lowercase().contains(&filtro))
            })
            .map(|(i, _)| i)
            .collect();
        let paginas = indices.len().div_ceil(10).max(1);
        t.pagina = t.pagina.min(paginas - 1);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(format!("Marcar filtrados ({})", indices.len()))
                .clicked()
            {
                for i in &indices {
                    datos.lista[*i].elegido = true;
                }
            }
            if ui.button("Desmarcar todo").clicked() {
                for v in &mut datos.lista {
                    v.elegido = false;
                }
            }
            if ui
                .add_enabled(t.pagina > 0, egui::Button::new("Anterior"))
                .clicked()
            {
                t.pagina -= 1;
            }
            ui.label(format!("{} / {paginas}", t.pagina + 1));
            if ui
                .add_enabled(t.pagina + 1 < paginas, egui::Button::new("Siguiente"))
                .clicked()
            {
                t.pagina += 1;
            }
        });
        for i in indices.into_iter().skip(t.pagina * 10).take(10) {
            let v = &mut datos.lista[i];
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut v.elegido, formatear_bytes(v.bytes));
                    let unix = (v.fecha / 10_000_000).saturating_sub(11_644_473_600);
                    let ahora = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    ui.weak(format!("{} días", ahora.saturating_sub(unix) / 86400));
                    ui.add(egui::Label::new(v.ruta.display().to_string()).truncate())
                        .on_hover_text(v.ruta.display().to_string());
                });
            });
        }
    });
}

// El asistente solo propone acciones. Abrir una herramienta nunca aplica un ajuste.
#[allow(clippy::too_many_arguments)]
fn asistente(
    ui: &mut Ui,
    a: &mut Asistente,
    cpu: &std::collections::VecDeque<f32>,
    ram: &std::collections::VecDeque<f32>,
    limite: u8,
    red: &EstadisticasRed,
    s: &crate::sistema::muestreo::Lectura,
    bateria: Option<&crate::sistema::energia::Bateria>,
) -> Option<usize> {
    let mut destino = None;
    // Si la consulta se hizo sin muestra de procesos, se completa en cuanto llega una.
    if let Some((pregunta, instante)) = a.refrescar.clone() {
        let caducada = instante.elapsed().as_secs() >= 10;
        if !s.procesos.is_empty() || caducada {
            if let Some(entrada) = a.historial.iter_mut().find(|e| e.0 == pregunta) {
                let (temas, respuesta) = interpretar(&pregunta, cpu, ram, limite, red, s, bateria);
                entrada.1 = temas;
                entrada.2 = respuesta;
            }
            a.refrescar = None;
        }
    }
    let realce = color_memoria();
    let marco = egui::Frame::new()
        .fill(color_superficie())
        .stroke(Stroke::new(1_f32, realce.gamma_multiply(0.3)))
        .corner_radius(17)
        .inner_margin(16);
    marco.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(44., 44.), egui::Sense::hover());
            let p = ui.painter();
            p.rect_filled(r, 8, realce.gamma_multiply(0.14));
            for (x, h, color) in [
                (-12., 4., color_acento()),
                (-6., 9., color_memoria()),
                (0., 13., realce),
                (6., 7., color_memoria()),
                (12., 3., color_acento()),
            ] {
                let d = vec2(x, 0.);
                p.line_segment(
                    [r.center() + d - vec2(0., h), r.center() + d + vec2(0., h)],
                    Stroke::new(3.5_f32, color),
                );
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.;
                ui.label(titular("Asistente local", 19.));
                ui.label(
                    RichText::new("Describe un síntoma o elige una consulta rápida.")
                        .size(14.)
                        .color(color_secundario()),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::Frame::new()
                    .fill(realce.gamma_multiply(0.1))
                    .corner_radius(8)
                    .inner_margin(egui::Margin::symmetric(12, 5))
                    .show(ui, |ui| {
                        ui.label(titular("Análisis local", 12.).color(realce));
                    });
            });
        });
        ui.add_space(4.);
        let mut enviar = false;
        let id = ui.id().with("consulta");
        let foco = ui.memory(|m| m.has_focus(id));
        egui::Frame::new()
            .fill(color_fondo())
            .corner_radius(8)
            .inner_margin(6)
            .stroke(Stroke::new(
                1_f32,
                if foco { realce } else { color_borde() },
            ))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let ancho = ui.available_width();
                    let r = ui.add_sized(
                        [ancho - 139., 40.],
                        egui::TextEdit::singleline(&mut a.consulta)
                            .id(id)
                            .frame(false)
                            .margin(egui::Margin::symmetric(10, 8))
                            .char_limit(240)
                            .hint_text("Ej. ¿Por qué se congela mi PC mientras juego?"),
                    );
                    let etiqueta = if a.consulta.trim().is_empty() {
                        "Ver resumen"
                    } else {
                        "Analizar"
                    };
                    enviar = ui
                        .add_sized(
                            [126., 40.],
                            egui::Button::new(titular(etiqueta, 14.).color(color_fondo()))
                                .fill(realce)
                                .corner_radius(10),
                        )
                        .clicked()
                        || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                });
            });
        ui.horizontal_wrapped(|ui| {
            for (tema, texto) in [
                (0, "Mi PC va lenta"),
                (2, "Falla el Wi-Fi"),
                (6, "Se calienta"),
                (3, "Falta espacio"),
                (4, "Dura poco la batería"),
                (1, "RAM alta"),
            ] {
                let color = color_herramienta(tema);
                if ui
                    .add(
                        egui::Button::new(RichText::new(texto).size(13.).color(color))
                            .corner_radius(8)
                            .fill(color.gamma_multiply(0.085))
                            .stroke(Stroke::new(1_f32, color.gamma_multiply(0.2))),
                    )
                    .clicked()
                {
                    a.consulta = texto.into();
                    enviar = true;
                }
            }
        });
        if enviar {
            let pregunta = if a.consulta.trim().is_empty() {
                "Resumen de mi equipo".to_owned()
            } else {
                a.consulta.trim().to_owned()
            };
            let (temas, respuesta) = interpretar(&pregunta, cpu, ram, limite, red, s, bateria);
            let sin_procesos = s.procesos.is_empty();
            a.historial.push_front((pregunta.clone(), temas, respuesta));
            a.historial.truncate(5);
            a.refrescar = sin_procesos.then(|| (pregunta, std::time::Instant::now()));
            a.consulta.clear();
        }
        if !a.historial.is_empty() {
            ui.add_space(4.);
            let mut borrar = false;
            ui.horizontal(|ui| {
                if ui.button("Nueva consulta").clicked() {
                    ui.memory_mut(|m| m.request_focus(id));
                    a.consulta.clear();
                }
                if ui.button("Limpiar historial").clicked() {
                    borrar = true;
                }
            });
            if borrar {
                a.historial.clear();
                return;
            }
            let (pregunta, temas, respuesta) = &a.historial[0];
            egui::Frame::new()
                .inner_margin(14)
                .corner_radius(12)
                .fill(color_barra_lateral())
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(titular(pregunta, 17.).color(realce));
                    });
                    ui.label(respuesta);
                    let acciones = [
                        "Revisar CPU",
                        "Ver aplicaciones",
                        "Probar conexión",
                        "Revisar disco",
                        "Ver planes de energía",
                        "Ver resumen",
                        "Consultar sensores",
                    ];
                    ui.horizontal_wrapped(|ui| {
                        for (i, &tema) in temas.iter().enumerate() {
                            let pulsado = if i == 0 {
                                accion_color(ui, acciones[tema], color_herramienta(tema))
                            } else {
                                ui.button(acciones[tema]).clicked()
                            };
                            if pulsado {
                                destino = Some(tema);
                            }
                        }
                    });
                });

            if enviar {
                ui.scroll_to_rect(
                    egui::Rect::from_min_size(ui.cursor().min, vec2(1., 40.)),
                    None,
                );
            }
            if a.historial.len() > 1 {
                ui.collapsing("Consultas anteriores de esta sesión", |ui| {
                    for (pregunta, _, respuesta) in a.historial.iter().skip(1) {
                        ui.label(titular(pregunta, 15.));
                        ui.label(respuesta);
                        ui.separator();
                    }
                });
            }
        }
    });
    destino
}

/// Correlación de Pearson entre las últimas muestras alineadas de CPU y RAM.
/// Solo se calcula si hay al menos 6 muestras y ambas series varían; si no,
/// devuelve `None` en lugar de inventar una relación.
fn correlacion(
    a: &std::collections::VecDeque<f32>,
    b: &std::collections::VecDeque<f32>,
) -> Option<f64> {
    let n = a.len().min(b.len()).min(30);
    if n < 6 {
        return None;
    }
    let (mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0f64, 0f64, 0f64, 0f64, 0f64);
    for (x, y) in a.iter().rev().take(n).zip(b.iter().rev().take(n)) {
        let (x, y) = (f64::from(*x), f64::from(*y));
        sx += x;
        sy += y;
        sxx += x * x;
        syy += y * y;
        sxy += x * y;
    }
    let n = n as f64;
    let vx = sxx / n - (sx / n).powi(2);
    let vy = syy / n - (sy / n).powi(2);
    if vx <= 1e-9 || vy <= 1e-9 {
        return None;
    }
    Some(((sxy / n - (sx / n) * (sy / n)) / (vx.sqrt() * vy.sqrt())).clamp(-1., 1.))
}

/// Evidencia real de la última muestra: picos, correlación, procesos con más
/// CPU/RAM, estado de red y batería si existe. Nada se estima.
fn evidencia(
    cpu: &std::collections::VecDeque<f32>,
    ram: &std::collections::VecDeque<f32>,
    umbral: u8,
    red: &EstadisticasRed,
    s: &crate::sistema::muestreo::Lectura,
    bateria: Option<&crate::sistema::energia::Bateria>,
) -> String {
    let mut lineas = Vec::new();
    let n = cpu.len().min(ram.len());
    if n >= 3 {
        let pico_cpu = cpu.iter().copied().fold(0f32, f32::max);
        let pico_ram = ram.iter().copied().fold(0f32, f32::max);
        let coinciden = cpu
            .iter()
            .rev()
            .zip(ram.iter().rev())
            .filter(|(c, r)| **c >= f32::from(umbral) && **r >= f32::from(umbral))
            .count();
        let mut linea = format!(
            "Evidencia medida ({n} muestras): CPU pico {pico_cpu:.1}% · RAM pico {pico_ram:.1}%"
        );
        if let Some(r) = correlacion(cpu, ram) {
            linea.push_str(&format!(" · correlación CPU-RAM r={r:.2}"));
        }
        if coinciden > 0 {
            linea.push_str(&format!(
                " · {coinciden} muestra(s) con CPU y RAM sobre el umbral"
            ));
        }
        lineas.push(linea);
    }
    let nucleos = s.logicos() as f32;
    let propio = std::process::id();
    let utiles = || {
        s.procesos
            .values()
            .filter(move |p| p.pid.as_u32() > 4 && p.pid.as_u32() != propio)
    };
    if s.procesos.is_empty() {
        lineas.push("Sin muestra de procesos disponible todavía.".into());
    } else {
        let top_cpu = utiles().max_by(|a, b| a.cpu.total_cmp(&b.cpu));
        if let Some(p) = top_cpu.filter(|p| p.cpu > 0.) {
            lineas.push(format!(
                "Más CPU: {} (PID {}) {:.1}%",
                p.nombre.to_string_lossy(),
                p.pid.as_u32(),
                p.cpu / nucleos
            ));
        }
        let top_ram = utiles().max_by_key(|p| p.bytes);
        if let Some(p) = top_ram.filter(|p| p.bytes > 0) {
            lineas.push(format!(
                "Más RAM: {} (PID {}) {}",
                p.nombre.to_string_lossy(),
                p.pid.as_u32(),
                formatear_bytes(p.bytes)
            ));
        }
        if top_cpu.is_none() && top_ram.is_none() {
            lineas.push("Sin procesos de usuario medibles en la muestra.".into());
        }
    }
    let conectadas = red
        .detalles_interfaces
        .iter()
        .filter(|i| i.estado == "Conectado")
        .count();
    lineas.push(format!(
        "Red: {conectadas} interfaz(es) conectada(s) · descarga {} · subida {}",
        formatear_velocidad_red(red.descarga_bytes_segundo),
        formatear_velocidad_red(red.subida_bytes_segundo)
    ));
    if let Some(b) = bateria {
        let estado = if b.cargando {
            "cargando"
        } else if b.descargando {
            "descargando"
        } else if b.conectado {
            "conectada a corriente"
        } else {
            "sin corriente"
        };
        let porcentaje = b
            .porcentaje
            .map_or_else(|| "porcentaje no disponible".into(), |p| format!("{p}%"));
        lineas.push(format!(
            "Batería: {porcentaje} · {estado} · {}",
            b.detalle_capacidad()
        ));
    }
    lineas.join("\n")
}

fn interpretar(
    texto: &str,
    cpu: &std::collections::VecDeque<f32>,
    ram: &std::collections::VecDeque<f32>,
    umbral: u8,
    red: &EstadisticasRed,
    s: &crate::sistema::muestreo::Lectura,
    bateria: Option<&crate::sistema::energia::Bateria>,
) -> (Vec<usize>, String) {
    let normal = texto
        .to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u");
    let normal = normal.replace("wi-fi", "wifi");
    let palabras: Vec<_> = normal.split(|c: char| !c.is_alphanumeric()).collect();
    let media = |v: &std::collections::VecDeque<f32>| {
        v.iter().rev().take(10).sum::<f32>() / v.len().clamp(1, 10) as f32
    };
    let (procesador, memoria) = (media(cpu), media(ram));
    let mut temas = Vec::new();
    for (tema, claves) in [
        (
            6,
            &[
                "calor", "calient", "temper", "ventil", "termic", "sobrecal", "grados",
            ][..],
        ),
        (
            2,
            &[
                "wifi",
                "internet",
                "conex",
                "ping",
                "dns",
                "latenc",
                "red",
                "lag",
                "descarg",
                "subida",
                "ethernet",
                "jitter",
                "perdida",
                "paquete",
                "velocidad",
            ],
        ),
        (1, &["memoria", "ram", "paginacion", "swap", "virtual"]),
        (
            3,
            &[
                "disco", "almacen", "basura", "temporal", "archivo", "espacio", "cache", "limpi",
                "duplicad", "inicio", "arranque", "startup", "grande",
            ],
        ),
        (
            4,
            &[
                "bater",
                "energi",
                "ahorro",
                "autonomia",
                "cargador",
                "plan",
                "perfil",
            ],
        ),
        (
            0,
            &[
                "proces",
                "cpu",
                "juego",
                "fps",
                "rendim",
                "lent",
                "veloc",
                "traba",
                "congela",
                "optimi",
                "prioridad",
                "eficiencia",
                "ecoqos",
            ],
        ),
        (
            5,
            &[
                "seguridad",
                "defender",
                "firewall",
                "antivirus",
                "uac",
                "proteccion",
                "virus",
                "actualiz",
                "resumen",
                "estado",
                "hola",
                "gracias",
            ],
        ),
    ] {
        if claves
            .iter()
            .any(|clave| palabras.iter().any(|v| v.starts_with(clave)))
        {
            temas.push(tema);
        }
    }
    if temas.contains(&2) && palabras.contains(&"dns") && !palabras.contains(&"disco") {
        temas.retain(|i| *i != 3);
    }
    if temas.first() == Some(&0) && memoria >= umbral as f32 && memoria > procesador {
        temas.insert(0, 1);
    }
    let mut r = if cpu.len() < 3 {
        "Estoy reuniendo muestras. ".into()
    } else {
        format!(
            "Media reciente · CPU {procesador:.1}% y RAM {memoria:.1}%. {}",
            if memoria >= umbral as f32 {
                "La RAM supera el umbral. Revisa las aplicaciones antes de liberar memoria."
            } else if procesador >= umbral as f32 {
                "La CPU está alta. Comprueba si una tarea secundaria domina el uso."
            } else {
                "No veo saturación sostenida de CPU o RAM en esta ventana."
            }
        )
    };
    let muestras = cpu.len().min(ram.len()).min(10);
    if muestras >= 3 {
        let altos = cpu
            .iter()
            .rev()
            .zip(ram.iter().rev())
            .take(muestras)
            .filter(|(u, m)| u.max(**m) >= umbral as f32)
            .count();
        let tendencia = ram.back().copied().unwrap_or_default() - ram[ram.len() - muestras];
        r.push_str(&format!(" En {altos} de las últimas {muestras} lecturas se alcanzó el límite. La RAM cambió {tendencia:+.1} puntos."));
        if altos * 4 >= muestras * 3 {
            r.push_str(
                " Hay evidencia de presión sostenida. Compara otra medición tras el ajuste.",
            );
        } else {
            r.push_str(
                " No hay suficientes lecturas altas para atribuirle una lentitud persistente.",
            );
        }
    }
    if temas.contains(&2) {
        let conectada = red
            .detalles_interfaces
            .iter()
            .any(|v| v.estado == "Conectado");
        r.push_str(if conectada {
            " Hay enlace local. Prueba la conexión antes de cambiar DNS."
        } else {
            " No se confirmó un enlace activo. Comprueba el cable o Wi-Fi."
        });
    }

    if let Some(tema) = temas.first() {
        let pauta = match tema {
            6 => {
                "Comprueba la temperatura durante la tarea que produce el calor. Una zona térmica puede corresponder a varios componentes."
            }
            3 => {
                "Revisa el tamaño de los temporales y conserva cualquier archivo que no reconozcas."
            }
            4 => "Compara los planes disponibles y revisa el consumo antes de cambiar de plan.",
            1 => {
                "Comprueba qué aplicaciones ocupan más memoria antes de decidir si necesitas liberar RAM."
            }
            0 => "Revisa el proceso que más CPU utiliza mientras ocurre la lentitud.",
            5 => {
                "Usa Almacenamiento para duplicados y Herramientas para aplicaciones de inicio; en Preferencias puedes consultar el estado de seguridad de solo lectura y exportar el historial."
            }
            _ => "",
        };
        if !pauta.is_empty() {
            r.push(' ');
            r.push_str(pauta);
        }
    }
    if temas.is_empty() {
        temas.push(5);
    }
    r.push('\n');
    r.push_str(&evidencia(cpu, ram, umbral, red, s, bateria));
    (temas, r)
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn grafico_con_muestreo_variable_y_serie_corta() {
        let t = std::time::Instant::now();
        let s = std::time::Duration::from_secs(1);
        let tiempos = [t, t + s, t + s * 4].into();
        assert_eq!(
            super::muestras(&[7., 10., 1.], &tiempos),
            vec![(4., 7.), (3., 10.), (0., 1.)]
        );
        assert_eq!(super::muestras(&[f32::NAN, 17.], &tiempos), vec![(0., 17.)]);
        assert!(super::muestras(&[], &tiempos).is_empty());
    }

    use super::*;
    use crate::sistema::muestreo::{Lectura, Nucleo};

    fn lectura(procesos: Vec<(u32, &str, f32, u64)>) -> Lectura {
        let mut mapa = std::collections::HashMap::new();
        for (pid, nombre, cpu, bytes) in procesos {
            let pid = sysinfo::Pid::from_u32(pid);
            mapa.insert(
                pid,
                crate::sistema::muestreo::Proceso {
                    pid,
                    nombre: nombre.into(),
                    inicio: 0,
                    cpu,
                    bytes,
                    padre: None,
                    duracion: 60,
                    lectura: 0,
                    escritura: 0,
                },
            );
        }
        Lectura {
            minimizadas: Default::default(),
            instante: std::time::Instant::now(),
            procesos: mapa,
            nucleos: (0..4)
                .map(|_| Nucleo {
                    uso: 0.,
                    frecuencia: 0,
                })
                .collect(),
            marca: "Prueba".into(),
            total: 16_000_000_000,
            disponible: 8_000_000_000,
            usada: 8_000_000_000,
            porcentaje: 50.,
            cpu: 10.,
        }
    }

    #[test]
    fn pulsar_optimizar_mide_cinco_veces_y_no_recorta_sin_presion() {
        let ctx = egui::Context::default();
        crate::interfaz::estilos::cargar_fuente_sistema(&ctx);
        crate::interfaz::estilos::aplicar(&ctx, false);
        let s = lectura(vec![]);
        let red = crate::sistema::red::leer(&sysinfo::Networks::new());
        let discos = sysinfo::Disks::new();
        let mut c = Centro {
            limite: 85,
            ..Default::default()
        };
        let cpu = [10.; 5].into();
        let ram = [50.; 5].into();
        let mut posicion = None;
        for paso in 0..3 {
            let mut raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1000., 700.),
                )),
                ..Default::default()
            };
            if let Some(pos) = posicion {
                raw.events.push(egui::Event::PointerMoved(pos));
                raw.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: paso == 1,
                    modifiers: Default::default(),
                });
            }
            let salida = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert!(portada(ui, &mut c, &cpu, &ram, &red, &s, &discos).is_none());
                });
            });
            if paso == 0 {
                posicion = salida.shapes.iter().find_map(|forma| match &forma.shape {
                    egui::Shape::Text(t) if t.galley.text().contains("Analizar ahora") => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                });
                assert!(posicion.is_some());
            }
        }
        assert!(c.asistente.tareas.vigilancia.solicitada);
        for paso in 1..=5 {
            c.asistente.medir(s.cpu, s.porcentaje, &discos);
            c.evaluar_muestra(&s, std::time::Instant::now());
            assert_eq!(c.asistente.tareas.vigilancia.solicitada, paso < 5);
        }
        assert!(
            c.asistente
                .tareas
                .vigilancia
                .resumen
                .contains("No se necesitan")
        );
        assert!(c.asistente.tareas.impulso.is_none());
        c.asistente.empezar();
        c.asistente.tareas.vigilancia.solicitada = true;
        for _ in 0..5 {
            c.asistente.medir(88., 98., &discos);
            c.evaluar_muestra(&s, std::time::Instant::now());
        }
        assert!(c.asistente.tareas.vigilancia.resumen.contains("presión"));
        assert!(c.asistente.tareas.impulso.is_none());
    }

    #[test]
    fn consultas_rapidas_dirigen_a_su_herramienta() {
        let red = crate::sistema::red::leer(&sysinfo::Networks::new());
        let s = lectura(vec![(120, "navegador.exe", 200., 400_000_000)]);
        for (texto, tema) in [
            ("Mi PC va lenta", 0),
            ("Falla el Wi-Fi", 2),
            ("Se calienta", 6),
            ("Falta espacio", 3),
            ("Dura poco la batería", 4),
            ("RAM alta", 1),
            ("Resumen de mi equipo", 5),
        ] {
            let cpu = std::collections::VecDeque::from([5.; 5]);
            let ram = std::collections::VecDeque::from([60.; 5]);
            let (temas, diagnostico) = interpretar(texto, &cpu, &ram, 85, &red, &s, None);
            assert_eq!(temas.first(), Some(&tema), "{texto}");
            assert!(!diagnostico.is_empty());
        }
    }

    #[test]
    fn evidencia_incluye_procesos_reales_y_correlacion() {
        let red = crate::sistema::red::leer(&sysinfo::Networks::new());
        let s = lectura(vec![
            (120, "navegador.exe", 200., 400_000_000),
            (121, "editor.exe", 40., 900_000_000),
        ]);
        let cpu = std::collections::VecDeque::from([10., 20., 30., 40., 50., 60., 70., 80.]);
        let ram = std::collections::VecDeque::from([30., 32., 35., 38., 42., 45., 48., 52.]);
        let (_, r) = interpretar("Mi PC va lenta", &cpu, &ram, 85, &red, &s, None);
        // 200 % de 4 núcleos = 50 % del total.
        assert!(r.contains("Más CPU: navegador.exe (PID 120) 50.0%"), "{r}");
        assert!(r.contains("Más RAM: editor.exe (PID 121)"), "{r}");
        assert!(r.contains("correlación CPU-RAM r=1.00"), "{r}");
        assert!(r.contains("CPU pico 80.0%"));
    }

    #[test]
    fn correlacion_requiere_muestras_y_variacion() {
        let a = std::collections::VecDeque::from([10.; 10]);
        let b = std::collections::VecDeque::from([20.; 10]);
        assert_eq!(correlacion(&a, &b), None);
        let corta = std::collections::VecDeque::from([1., 2., 3.]);
        assert_eq!(correlacion(&corta, &corta), None);
        let x = std::collections::VecDeque::from([1., 2., 3., 4., 5., 6.]);
        let y = std::collections::VecDeque::from([6., 5., 4., 3., 2., 1.]);
        let r = correlacion(&x, &y).unwrap();
        assert!((r + 1.0).abs() < 1e-9);
    }

    #[test]
    fn sin_procesos_lo_indica_honestamente() {
        let red = crate::sistema::red::leer(&sysinfo::Networks::new());
        let s = lectura(Vec::new());
        let cpu = std::collections::VecDeque::from([5.; 5]);
        let (_, r) = interpretar("RAM alta", &cpu, &cpu, 85, &red, &s, None);
        assert!(
            r.contains("Sin muestra de procesos disponible todavía."),
            "{r}"
        );
        assert!(!r.contains("correlación"));
    }
}
