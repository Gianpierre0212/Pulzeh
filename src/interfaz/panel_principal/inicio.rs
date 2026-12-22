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
        let texto = if r.libre.is_some_and(|v| v < 5_000_000_000) {
            "Quedan menos de 5 GB en la unidad del sistema. Revisa Almacenamiento."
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
                    .map(|b| b as f32 / 1000000000.),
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
                            format!("{v:.1} GB")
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

#[allow(clippy::too_many_arguments)]
pub(super) fn inicio(
    ui: &mut Ui,
    c: &mut Centro,
    s: &sysinfo::System,
    red: &EstadisticasRed,
    cpu: &[f32],
    ram: &[f32],
    filtro: &mut String,
    componentes: &sysinfo::Components,
) -> Option<Vista> {
    let mut destino = None;
    let mut enfocar = false;
    portada(ui, c, cpu, ram);
    ui.add_space(9.);
    ui.columns(4, |cols| {
        for (i, (tema, nombre, nota, icono, color)) in [
            (
                1,
                "Optimizar RAM",
                "Elegir aplicación",
                Icono::Memoria,
                color_acento(),
            ),
            (
                3,
                "Limpiar disco",
                "Revisar archivos",
                Icono::Hardware,
                Color32::from_rgb(255, 191, 109),
            ),
            (
                2,
                "Mejorar red",
                "Diagnóstico y DNS",
                Icono::Red,
                color_memoria(),
            ),
            (
                6,
                "Temperaturas",
                "Consultar sensores",
                Icono::Procesos,
                Color32::from_rgb(235, 144, 193),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let ui = &mut cols[i];
            let (r, res) =
                ui.allocate_exact_size(vec2(ui.available_width(), 72.), egui::Sense::click());
            let activo = c.asistente.tema == tema;
            let p = ui.painter();
            p.rect_filled(
                r,
                13,
                if activo || res.hovered() {
                    color_superficie_suave()
                } else {
                    color_superficie()
                },
            );
            p.rect_stroke(
                r,
                13,
                Stroke::new(
                    1_f32,
                    if activo || res.hovered() {
                        color
                    } else {
                        color_borde()
                    },
                ),
                egui::StrokeKind::Inside,
            );
            super::pintar_icono(
                p,
                egui::Rect::from_center_size(r.left_center() + vec2(24., 0.), vec2(23., 23.)),
                icono,
                color,
            );
            p.text(
                r.left_center() + vec2(44., -10.),
                egui::Align2::LEFT_CENTER,
                nombre,
                egui::FontId::proportional(15.),
                color,
            );
            p.text(
                r.left_center() + vec2(44., 11.),
                egui::Align2::LEFT_CENTER,
                nota,
                egui::FontId::proportional(12.),
                color_secundario(),
            );
            if res
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                enfocar = true;
                c.asistente.tareas.temas.clear();
                c.asistente.tema = tema;
                c.asistente.tareas.respuesta.clear();
                if tema == 3 && c.asistente.temporales.is_none() {
                    c.asistente.analizar();
                }
            }
        }
    });
    ui.add_space(8.);
    if enfocar {
        ui.scroll_to_cursor(Some(egui::Align::Min));
    }
    ui.horizontal(|ui| {
        mostrar_icono(ui, Icono::Procesos, 24., color_acento());
        ui.label(titular("Asistente del equipo", 21.));
        ui.weak("Análisis local");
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
                ui.scroll_to_cursor(Some(egui::Align::Min));
                let (temas, diagnostico) = interpretar(&a.consulta, cpu, ram, c.limite, red);
                a.tema = temas[0];
                a.tareas.temas = temas;
                a.tareas.respuesta = diagnostico;
                if a.tema == 3 && a.temporales.is_none() {
                    a.analizar();
                }
            }
        });
        if !a.tareas.respuesta.is_empty() {
            ui.label(&a.tareas.respuesta);
        }
        ui.horizontal_wrapped(|ui| {
            for (i, t) in [
                "Velocidad",
                "RAM",
                "Red",
                "Disco",
                "Energía",
                "Resumen",
                "Temperatura",
            ]
            .iter()
            .enumerate()
            {
                let activo = a.tareas.temas.contains(&i);
                ui.selectable_value(
                    &mut a.tema,
                    i,
                    if activo {
                        format!("• {t}")
                    } else {
                        t.to_string()
                    },
                );
            }
        });
        ui.separator();
        match a.tema {
            6 => sensores(ui, &a.tareas, componentes),
            5 => {
                let (_, resumen) = interpretar("", cpu, ram, c.limite, red);
                if a.tareas.respuesta.is_empty() {
                    ui.label(resumen);
                }
                if accion(ui, "Ver rendimiento") {
                    destino = Some(Vista::Dashboard);
                }
            }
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
                if memoria {
                    ui.weak("Elige una aplicación en segundo plano. Puedes consultar el resto en Procesos.");
                    let mut lista: Vec<_> = s
                        .processes()
                        .values()
                        .filter(|p| p.pid().as_u32() > 4)
                        .collect();
                    lista.sort_unstable_by_key(|p| std::cmp::Reverse(p.memory()));
                    for p in lista.into_iter().take(5) {
                        ui.push_id(p.pid().as_u32(), |ui| self::memoria(ui, &mut a.tareas, p));
                    }
                    if let Some((pid, inicio, _, _)) = &a.tareas.objetivo
                        && let Some(p) = s
                            .process(sysinfo::Pid::from_u32(*pid))
                            .filter(|p| p.start_time() == *inicio)
                    {
                        ui.label(format!(
                            "Lectura actual de {} · {}",
                            p.name().to_string_lossy(),
                            formatear_bytes(p.memory())
                        ));
                    }
                    ui.label(&a.tareas.memoria);
                    if ui.button("Todas las aplicaciones").clicked() {
                        c.orden = 1;
                        c.inverso = false;
                        c.solo_red = false;
                        c.pagina = 0;
                        c.seleccionado = None;
                        filtro.clear();
                        destino = Some(Vista::Procesos);
                    }
                } else if let Some(p) = primero {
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
                ui.label("La prueba mide resolución y conexión a www.microsoft.com. Vaciar DNS puede corregir direcciones obsoletas, pero no aumenta el ancho de banda.");
                ui.add_enabled_ui(a.tareas.red.is_none(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if accion(ui, "Probar conexión") {
                            a.tareas.conexion(false);
                        }
                        if ui.button("Vaciar caché DNS de Windows").clicked() {
                            a.tareas.conexion(true);
                        }
                    });
                });
                if a.tareas.red.is_some() {
                    ui.spinner();
                } else {
                    ui.colored_label(color_acento(), &a.tareas.diagnostico);
                }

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
                disco(ui, a);
                ui.horizontal_wrapped(|ui| {
                    abrir(ui, "Almacenamiento de Windows", "storagesense", &mut c.mensaje);
                    if ui.button("Más cachés y papelera…").on_hover_text("Elegir categorías en el Liberador de espacio de Windows").clicked(){
                        let ruta=std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32/cleanmgr.exe");
                        if std::process::Command::new(ruta).spawn().is_err(){c.mensaje="No se pudo abrir el liberador de espacio. Usa Almacenamiento de Windows.".into();}
                    }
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
                ui.label("Selecciona un tema para continuar.");
            }
        }
        if !c.mensaje.is_empty() {
            ui.weak(&c.mensaje);
        }
    });
    destino
}

use crate::sistema::{
    asistente::Asistente,
    mantenimiento::{Tareas, recortar},
};

pub(super) fn memoria(ui: &mut Ui, t: &mut Tareas, p: &sysinfo::Process) {
    let pid = p.pid().as_u32();
    let inicio = p.start_time();
    let nombre = p.name().to_string_lossy();
    ui.horizontal_wrapped(|ui| {
        ui.label(titular(nombre.as_ref(), 15.));
        ui.weak(format!("PID {pid}"));
        ui.colored_label(color_memoria(), formatear_bytes(p.memory()));
        if ui.button("Optimizar RAM").clicked() {
            t.objetivo = Some((pid, inicio, nombre.to_string(), p.memory()));
            t.memoria.clear();
        }
    });
    if t.objetivo
        .as_ref()
        .is_some_and(|v| v.0 == pid && v.1 == inicio)
        && t.memoria.is_empty()
    {
        ui.label("Windows intentará retirar páginas de la RAM de esta aplicación. Puede ralentizarla temporalmente y la memoria puede volver a ocuparse.");
        ui.horizontal(|ui| {
            if accion(ui, "Aplicar a este PID") {
                t.memoria = if recortar(pid, inicio) {
                    format!(
                        "Solicitud aceptada · Antes: {}. Compara la siguiente lectura.",
                        formatear_bytes(p.memory())
                    )
                } else {
                    "Proceso protegido, finalizado o sin permisos suficientes.".into()
                };
            }
            if ui.button("Cancelar").clicked() {
                t.objetivo = None;
            }
        });
    }
}

pub(super) fn sensores(ui: &mut Ui, t: &Tareas, componentes: &sysinfo::Components) {
    ui.label(titular("Temperaturas del equipo", 19.));
    let mut total = 0;
    for sensor in componentes.list() {
        if let Some(v) = sensor
            .temperature()
            .filter(|v| v.is_finite() && *v > 0. && *v < 150.)
        {
            ui.colored_label(color_acento(), format!("{} · {v:.1} °C", sensor.label()));
            total += 1;
        }
    }
    for linea in &t.sensores {
        ui.colored_label(color_acento(), linea);
    }
    if t.consulta.is_some() {
        ui.weak("Consultando sensores del sistema…");
    } else if total == 0 && t.sensores.is_empty() {
        ui.label("Sin lecturas disponibles. El controlador o los permisos de Windows pueden impedir el acceso.");
        ui.weak("Para leer CPU o GPU, abre LibreHardwareMonitor u Open Hardware Monitor con sus sensores WMI disponibles.");
    }
    ui.weak("Lecturas adicionales cada 15 s mientras esta vista esté abierta. Una zona ACPI mide una zona del equipo, no necesariamente la CPU.");
}

fn disco(ui: &mut Ui, a: &mut Asistente) {
    let t = &mut a.tareas;
    if !t.informe.is_empty() {
        ui.colored_label(color_acento(), &t.informe);
    }
    if t.borrando.is_some() {
        ui.label("Procesando selección…");
        return;
    }
    if a.escaneo.is_some() {
        ui.label("Revisando archivos temporales…");
        return;
    }
    if !t.confirmar && ui.button("Analizar temporales").clicked() {
        a.analizar();
        return;
    }
    let Some(datos) = &mut a.temporales else {
        return;
    };
    ui.label(titular(
        format!(
            "{} · {} archivos sin modificar en 7 días",
            formatear_bytes(datos.bytes),
            datos.archivos
        ),
        17.,
    ));
    ui.weak(format!("Temp del usuario · {} omitidos · {}. Revisa cada selección. Un archivo antiguo puede seguir siendo útil.",datos.omitidos,if datos.parcial{"Análisis parcial"}else{"Análisis terminado"}));
    if datos.lista.is_empty() {
        return;
    }
    let cantidad = datos.lista.iter().filter(|v| v.elegido).count();
    let bytes = datos
        .lista
        .iter()
        .filter(|v| v.elegido)
        .map(|v| v.bytes)
        .sum();
    if t.confirmar {
        ui.colored_label(Color32::from_rgb(255,174,111),format!("Se eliminarán definitivamente {cantidad} archivos ({}) sin pasar por la papelera. Incluye la selección de todas las páginas.",formatear_bytes(bytes)));
        egui::ScrollArea::vertical()
            .id_salt("confirmar_archivos")
            .max_height(140.)
            .show(ui, |ui| {
                for v in datos.lista.iter().filter(|v| v.elegido) {
                    ui.small(format!(
                        "{} · {}",
                        formatear_bytes(v.bytes),
                        v.ruta.display()
                    ));
                }
            });
        ui.horizontal(|ui| {
            if ui.button("Volver a la selección").clicked() {
                t.confirmar = false;
            }
            if ui
                .add(
                    egui::Button::new("Eliminar definitivamente")
                        .fill(Color32::from_rgb(146, 42, 57)),
                )
                .clicked()
            {
                t.limpiar(datos.lista.iter().filter(|v| v.elegido).cloned().collect());
            }
        });
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, titulo) in [
            "Todos",
            "Caché y temporales",
            "Registros y volcados",
            "Otros",
        ]
        .iter()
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
                && (filtro.is_empty() || v.ruta.to_string_lossy().to_lowercase().contains(&filtro))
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
                ui.add(egui::Label::new(v.ruta.display().to_string()).truncate())
                    .on_hover_text(v.ruta.display().to_string());
            });
        });
    }
    if ui
        .add_enabled(
            cantidad > 0,
            egui::Button::new(format!(
                "Revisar eliminación · {cantidad} archivos · {}",
                formatear_bytes(bytes)
            )),
        )
        .clicked()
    {
        t.confirmar = true;
    }
}

fn interpretar(
    texto: &str,
    cpu: &[f32],
    ram: &[f32],
    umbral: u8,
    red: &EstadisticasRed,
) -> (Vec<usize>, String) {
    let normal = texto
        .to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u");
    let palabras: Vec<_> = normal.split(|c: char| !c.is_alphanumeric()).collect();
    let media = |v: &[f32]| v.iter().rev().take(10).sum::<f32>() / v.len().clamp(1, 10) as f32;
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
                "wifi", "internet", "conex", "ping", "dns", "latenc", "red", "lag", "descarg",
                "subida", "ethernet",
            ],
        ),
        (1, &["memoria", "ram", "paginacion"]),
        (
            3,
            &[
                "disco", "almacen", "basura", "temporal", "archivo", "espacio", "cache", "limpi",
            ],
        ),
        (4, &["bater", "energi", "ahorro", "autonomia", "cargador"]),
        (
            0,
            &[
                "proces", "cpu", "juego", "fps", "rendim", "lent", "veloc", "traba", "congela",
                "optimi",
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
    if temas.len() > 1 {
        r.push_str(" Marcados con • los temas relacionados.");
    }
    if temas.is_empty() {
        temas.push(5);
    }
    (temas, r)
}
