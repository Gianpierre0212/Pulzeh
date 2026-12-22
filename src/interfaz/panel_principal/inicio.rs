use super::{Icono, formatear_bytes, formatear_velocidad_red, mostrar_icono, tarjeta};
use crate::{
    interfaz::estilos::*,
    modelos::{Centro, Vista},
    sistema::red::EstadisticasRed,
};
use eframe::egui::{self, Color32, RichText, Stroke, Ui, pos2, vec2};

pub(super) fn titular(t: impl Into<String>, tam: f32) -> RichText {
    static FUENTE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let texto = RichText::new(t).size(tam);
    if *FUENTE.get_or_init(|| {
        std::env::var_os("WINDIR").is_some_and(|p| {
            std::path::PathBuf::from(p)
                .join("Fonts/segoeuib.ttf")
                .is_file()
        })
    }) {
        texto.family(egui::FontFamily::Name("Titular".into()))
    } else {
        texto.strong()
    }
}

fn accion(ui: &mut Ui, t: &str) -> bool {
    ui.add(
        egui::Button::new(titular(t, 14.).color(Color32::from_rgb(9, 30, 35)))
            .fill(color_acento())
            .min_size(vec2(136., 38.))
            .corner_radius(10),
    )
    .clicked()
}

fn abrir(ui: &mut Ui, t: &str, opcion: &str, mensaje: &mut String) {
    if ui.button(t).clicked() {
        *mensaje = match std::process::Command::new("explorer.exe")
            .arg(format!("ms-settings:{opcion}"))
            .spawn()
        {
            Ok(_) => "Se solicitó abrir Configuración de Windows".into(),
            Err(_) => "No se pudo abrir Configuración".into(),
        };
    }
}

// El anillo representa las muestras completadas, sin inventar una nota de salud.
fn portada(ui: &mut Ui, c: &mut Centro, cpu: &[f32], ram: &[f32]) {
    let a = &mut c.asistente;
    let n = a.actual.map_or(0, |r| r.cantidad);
    let revisando = a.actual.is_some() && n < 5;
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 193.), egui::Sense::hover());
    let p = ui.painter_at(area);
    p.rect_filled(area, 20, Color32::from_rgb(25, 41, 56));
    let centro = pos2(area.right() - area.width() * 0.19, area.center().y);
    for i in (1..=22).rev() {
        p.circle_filled(
            centro,
            i as f32 * 8.,
            Color32::from_rgba_unmultiplied(23, 204, 193, 4),
        );
    }
    for i in 0..72 {
        let v = egui::Vec2::angled(
            std::f32::consts::TAU * i as f32 / 72. - std::f32::consts::FRAC_PI_2,
        );
        let color = if i * 5 < n * 72 || a.actual.is_none() {
            color_acento()
        } else {
            color_borde()
        };
        p.line_segment(
            [
                centro + v * 61.,
                centro + v * if i % 6 == 0 { 72. } else { 67. },
            ],
            Stroke::new(2_f32, color),
        );
    }
    p.circle_filled(centro, 54., Color32::from_rgb(15, 34, 48));
    let puntos = if n == 5 {
        vec![(-21., 0.), (-5., 15.), (23., -15.)]
    } else {
        vec![
            (-33., 1.),
            (-18., 1.),
            (-9., -16.),
            (3., 21.),
            (14., -7.),
            (21., 1.),
            (33., 1.),
        ]
    };
    p.add(egui::Shape::line(
        puntos
            .into_iter()
            .map(|(x, y)| centro + vec2(x, y))
            .collect(),
        Stroke::new(4_f32, color_acento()),
    ));
    let interior = egui::Rect::from_min_max(
        area.min + vec2(24., 18.),
        pos2(area.left() + area.width() * 0.60, area.bottom() - 10.),
    );
    {
        let mut contenido = ui.new_child(egui::UiBuilder::new().max_rect(interior));
        let ui = &mut contenido;
        ui.label(titular("PULZEH    /    REVISIÓN LOCAL", 12.).color(color_acento()));
        let titulo = if revisando {
            "Analizando el equipo"
        } else if n == 5 {
            "Revisión completada"
        } else {
            "¿Cómo está tu PC?"
        };
        ui.label(titular(titulo, 29.));
        let descripcion = if revisando {
            format!(
                "{} de 5 muestras   ·   CPU, memoria y espacio disponible",
                n
            )
        } else if let Some(r) = a.actual {
            format!(
                "CPU media {:.1}%   ·   RAM media {:.1}%   ·   {}",
                r.cpu,
                r.ram,
                r.libre.map_or("Disco sin datos".into(), |b| format!(
                    "{} libres",
                    formatear_bytes(b)
                ))
            )
        } else {
            "Detecta cargas altas y compara el resultado de tus ajustes.".into()
        };
        ui.label(RichText::new(descripcion).color(Color32::from_rgb(195, 212, 223)));
        ui.add_space(4.);
        if revisando {
            super::super::componentes::barra_progreso(ui, n as f32 / 5., color_acento());
        } else if accion(
            ui,
            if n == 5 {
                "Volver a medir"
            } else {
                "Iniciar revisión"
            },
        ) {
            a.empezar();
            a.analizar();
        }
    }
    if let Some(r) = a.actual.filter(|r| r.cantidad == 5) {
        let alto = r.cpu.max(r.ram) >= c.limite as f32;
        let texto = if r.libre.is_some_and(|v| v < 5 * 1024 * 1024 * 1024) {
            "Quedan menos de 5 GiB en la unidad del sistema. Revisa Almacenamiento."
        } else if alto && r.ram >= r.cpu {
            "Uso alto de memoria. Revisa las aplicaciones que más RAM utilizan."
        } else if alto {
            "Uso alto de CPU. Revisa qué procesos están ocupando el procesador."
        } else {
            "CPU y RAM por debajo del umbral durante esta revisión."
        };
        ui.label(texto);
        if let Some(prev) = a.anterior {
            ui.colored_label(color_acento(),format!("Cambio frente a la revisión anterior    CPU {:+.1} puntos    ·    RAM {:+.1} puntos",r.cpu-prev.cpu,r.ram-prev.ram));
        }
    }
    ui.add_space(4.);
    ui.columns(4, |cols| {
        let gpu = Color32::from_rgb(201, 156, 255);
        for (i, (titulo, valor, color, serie)) in [
            ("Procesador", cpu.last().copied(), color_acento(), cpu),
            ("Memoria", ram.last().copied(), color_memoria(), ram),
            ("Motor GPU", c.motor, gpu, &[][..]),
            (
                "Disco libre",
                a.actual
                    .filter(|r| r.cantidad == 5)
                    .and_then(|r| r.libre)
                    .map(|b| b as f32 / 1073741824.),
                Color32::from_rgb(252, 184, 105),
                &[][..],
            ),
        ]
        .into_iter()
        .enumerate()
        {
            tarjeta(&mut cols[i], |ui| {
                ui.horizontal(|ui| {
                    ui.painter()
                        .circle_filled(ui.cursor().min + vec2(4., 9.), 3.5, color);
                    ui.add_space(13.);
                    ui.label(RichText::new(titulo).size(14.).color(color_secundario()));
                });
                let texto = valor.map_or_else(
                    || {
                        if i == 3 {
                            if n == 5 {
                                "Sin datos".into()
                            } else {
                                "—".into()
                            }
                        } else {
                            "—".into()
                        }
                    },
                    |v| {
                        if i == 3 {
                            format!("{v:.1} GiB")
                        } else {
                            format!("{v:.1}%")
                        }
                    },
                );
                ui.label(titular(texto, 23.));
                let (rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 20.), egui::Sense::hover());
                let p = ui.painter_at(rect);
                if serie.len() > 1 {
                    let linea = serie
                        .iter()
                        .enumerate()
                        .map(|(j, v)| {
                            pos2(
                                rect.left() + j as f32 * rect.width() / (serie.len() - 1) as f32,
                                rect.bottom() - 1. - v * 0.18,
                            )
                        })
                        .collect();
                    p.add(egui::Shape::line(linea, Stroke::new(1.8_f32, color)));
                } else {
                    p.text(
                        rect.left_center(),
                        egui::Align2::LEFT_CENTER,
                        if i == 3 {
                            if n == 5 {
                                "Última revisión"
                            } else {
                                "Al revisar"
                            }
                        } else {
                            "En vivo"
                        },
                        egui::FontId::proportional(12.),
                        color,
                    );
                }
            });
        }
    });
}

pub(super) fn inicio(
    ui: &mut Ui,
    c: &mut Centro,
    s: &sysinfo::System,
    red: &EstadisticasRed,
    cpu: &[f32],
    ram: &[f32],
    filtro: &mut String,
) -> Option<Vista> {
    let mut destino = None;
    portada(ui, c, cpu, ram);
    ui.add_space(12.);
    ui.horizontal(|ui| {
        mostrar_icono(ui, Icono::Procesos, 24., color_acento());
        ui.label(titular("Asistente del equipo", 21.));
    });
    let a = &mut c.asistente;
    tarjeta(ui, |ui| {
        ui.horizontal(|ui| {
            let respuesta = ui.add_sized(
                [ui.available_width() - 126., 36.],
                egui::TextEdit::singleline(&mut a.consulta)
                    .hint_text("Ej. Mi PC va lenta, me falta espacio o falla el wifi"),
            );
            if ui.button("Consultar").clicked()
                || (respuesta.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                let texto = a.consulta.to_lowercase();
                a.tema = [
                    &["red", "wifi", "wi-fi", "internet", "conex", "ping"][..],
                    &["espacio", "disco", "almacen", "limpi"],
                    &["energ", "bater", "ahorro", "plan"],
                    &["memoria", "ram"],
                    &[
                        "cpu",
                        "lenta",
                        "lento",
                        "proces",
                        "rendimiento",
                        "juego",
                        "veloc",
                    ],
                ]
                .iter()
                .position(|lista| lista.iter().any(|v| texto.contains(v)))
                .map_or(5, |i| [2, 3, 4, 1, 0][i]);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (i, t) in [
                "Velocidad",
                "Memoria",
                "Conexión",
                "Almacenamiento",
                "Energía",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut a.tema, i, *t);
            }
        });
        ui.separator();
        match a.tema {
            0 | 1 => {
                let memoria = a.tema == 1;
                let n = s.cpus().len().max(1) as f32;
                let primero = s
                    .processes()
                    .values()
                    .filter(|p| p.pid().as_u32() > 4 && p.pid().as_u32() != std::process::id())
                    .max_by(|a, b| {
                        if memoria {
                            a.memory().cmp(&b.memory())
                        } else {
                            a.cpu_usage().total_cmp(&b.cpu_usage())
                        }
                    });
                if let Some(p) = primero {
                    ui.label(titular(
                        format!(
                            "{}   ·   {}",
                            p.name().to_string_lossy(),
                            if memoria {
                                formatear_bytes(p.memory())
                            } else {
                                format!("{:.1}% de CPU", p.cpu_usage() / n)
                            }
                        ),
                        18.,
                    ));
                    ui.label(if memoria{"Es el proceso que más RAM usa ahora. Guarda tu trabajo antes de cerrar aplicaciones que no necesites."}else{"Es el proceso que más CPU usa ahora. Si es una tarea secundaria, puedes reducir su prioridad."});
                    ui.horizontal_wrapped(|ui| {
                        if accion(ui, "Revisar proceso") {
                            c.seleccionado = Some((p.pid().as_u32(), p.start_time()));
                            c.orden = usize::from(memoria);
                            c.inverso = false;
                            c.solo_red = false;
                            c.pagina = 0;
                            filtro.clear();
                            destino = Some(Vista::Procesos);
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
                ui.label("El tráfico actual incluye la red local. Revisa las conexiones abiertas y pausa descargas que no necesites.");
                ui.horizontal_wrapped(|ui| {
                    if accion(ui, "Ver conexiones") {
                        c.solo_red = true;
                        c.pagina = 0;
                        c.orden = 4;
                        c.inverso = false;
                        c.seleccionado = None;
                        filtro.clear();
                        destino = Some(Vista::Procesos);
                    }
                    abrir(ui, "Estado de red", "network-status", &mut c.mensaje);
                    abrir(ui, "Wi-Fi", "network-wifi", &mut c.mensaje);
                    abrir(ui, "Uso de datos", "datausage", &mut c.mensaje);
                });
            }
            3 => {
                if a.escaneo.is_some() {
                    ui.label("Analizando la carpeta temporal local…");
                } else {
                    if let Some(d) = &a.temporales {
                        ui.label(titular(
                            format!(
                                "{} en {} archivos temporales sin modificar en 7 días",
                                formatear_bytes(d.bytes),
                                d.archivos
                            ),
                            17.,
                        ));
                        ui.weak(format!(
                            "{} · {} entradas omitidas · El espacio recuperable puede variar.",
                            if d.parcial {
                                "Análisis parcial"
                            } else {
                                "Carpeta temporal del usuario"
                            },
                            d.omitidos
                        ));
                    }
                    if ui.button("Analizar temporales").clicked() {
                        a.analizar();
                    }
                }

                ui.label("Revisa los archivos temporales en Windows. Selecciona solo lo que quieras eliminar y vuelve a medir.");
                ui.horizontal_wrapped(|ui| {
                    abrir(ui, "Abrir almacenamiento", "storagesense", &mut c.mensaje);
                    if ui.button("Ver unidades").clicked() {
                        destino = Some(Vista::Hardware);
                    }
                });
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
                ui.label("Elige uno de los cinco temas. La consulta se interpreta por palabras clave en este equipo.");
            }
        }
        if !c.mensaje.is_empty() {
            ui.weak(&c.mensaje);
        }
    });
    destino
}
