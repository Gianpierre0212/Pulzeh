use super::{formatear_bytes, inicio::accion, mostrar_cabecera, tarjeta, titular};
use crate::{
    interfaz::estilos::*,
    modelos::{Centro, Vista},
    sistema::{muestreo::Lectura, perfiles::Perfil},
};
use eframe::egui::{self, Ui};

pub(super) fn mostrar(ui: &mut Ui, c: &mut Centro, s: &Lectura) -> Option<Vista> {
    let mut destino = None;
    mostrar_cabecera(
        ui,
        "Optimizar equipo",
        "Selecciona las revisiones que te interesan. Cada cambio se confirma por separado.",
        None,
    );
    ui.add_space(12.);
    tarjeta(ui, |ui| {
        let anterior = c.perfil;
        ui.horizontal_wrapped(|ui| {
            for p in Perfil::TODOS {
                ui.selectable_value(&mut c.perfil, p, p.nombre());
            }
        });
        if anterior != c.perfil {
            c.plan = Some(c.perfil.acciones());
        }
        ui.weak(c.perfil.descripcion());
        ui.horizontal_wrapped(|ui| {
            if ui.button("Guardar perfil").clicked() {
                c.guardar()
            }
            if ui.button("Restablecer selección").clicked() {
                c.plan = Some(c.perfil.acciones());
            }
            ui.weak(&c.mensaje);
        });
    });
    ui.add_space(12.);
    let r = c.asistente.actual.unwrap_or_default();
    if r.cantidad < 5 {
        tarjeta(ui, |ui| {
            ui.label(titular(
                format!("Midiendo el equipo   ·   {} de 5", r.cantidad),
                18.,
            ));
            ui.add(egui::ProgressBar::new(r.cantidad as f32 / 5.).fill(color_acento()));
            ui.weak(
                "Recopilando muestras de CPU, memoria y almacenamiento. Puedes seguir navegando.",
            );
        });
        return None;
    }
    let seleccion = c.plan.get_or_insert_with(|| c.perfil.acciones());
    let libre = r.libre.map_or("Sin lectura".into(), formatear_bytes);
    let limite = f32::from(c.limite);
    let avisos = [
        r.cpu >= limite,
        r.ram >= limite,
        false,
        r.libre.is_some_and(|v| v < 5_000_000_000),
        c.bateria
            .as_ref()
            .is_some_and(|b| !b.conectado && b.porcentaje.is_some_and(|p| p < 20)),
        false,
        false,
    ];
    let filas = [
        (
            "Procesador",
            format!("{:.1}% de media", r.cpu),
            "Revisar prioridad y eficiencia. Los ajustes pueden ralentizar una tarea y se pueden revertir.",
        ),
        (
            "Memoria",
            format!("{:.1}% de media", r.ram),
            "Elige aplicaciones inactivas. El recorte es temporal y puede causar recargas.",
        ),
        (
            "Internet",
            "Pruebas opcionales".into(),
            "Contrasta la red local con el acceso externo. Las pruebas usan datos.",
        ),
        (
            "Almacenamiento",
            format!("{libre} libres"),
            "Inspecciona temporales antes de borrar. La eliminación es permanente.",
        ),
        (
            "Energía",
            c.bateria
                .as_ref()
                .and_then(|b| b.porcentaje)
                .map_or("Planes disponibles".into(), |v| format!("Batería {v}%")),
            "Compara los planes de Windows y conserva el anterior para poder volver.",
        ),
        (
            "Arranque",
            "Programas de inicio".into(),
            "Revisa las aplicaciones al iniciar sesión. Los cambios afectan al siguiente inicio.",
        ),
        (
            "Temperaturas",
            "Sensores compatibles".into(),
            "Consulta de solo lectura. La disponibilidad depende del dispositivo.",
        ),
    ];
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular(
                format!(
                    "Plan de mantenimiento   ·   {} seleccionadas",
                    seleccion.iter().filter(|v| **v).count()
                ),
                18.,
            ));
            if accion(ui, "Volver a medir") {
                c.asistente.empezar();
            }
        });
        if let Some(p) = c.asistente.anterior {
            ui.label(format!(
                "Cambio entre revisiones   ·   CPU {:+.1} puntos   ·   RAM {:+.1} puntos",
                r.cpu - p.cpu,
                r.ram - p.ram
            ));
            if let (Some(antes), Some(ahora)) = (p.libre, r.libre) {
                ui.weak(format!(
                    "Espacio libre {:+.2} GB. También influyen otras aplicaciones.",
                    (ahora as f64 - antes as f64) / 1e9
                ));
            }
        }
        ui.weak(format!("Umbral {}%   ·   {} GB de RAM disponibles ahora   ·   Revisa primero los avisos en ámbar.",c.limite,format_args!("{:.2}",s.disponible as f64/1e9)));
        for (i, (titulo, valor, detalle)) in filas.iter().enumerate() {
            ui.separator();
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut seleccion[i], "")
                        .on_hover_text("Incluir en el plan");
                    ui.label(titular(*titulo, 16.).color(if avisos[i] {
                        color_ambar()
                    } else {
                        color_texto()
                    }));
                    ui.colored_label(
                        if avisos[i] {
                            color_ambar()
                        } else {
                            color_secundario()
                        },
                        valor,
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                seleccion[i],
                                egui::Button::new("Revisar  ›").min_size(egui::vec2(110., 30.)),
                            )
                            .clicked()
                        {
                            destino = Some(match i {
                                2 => Vista::Internet,
                                5 => Vista::Utilidades,
                                _ => {
                                    c.asistente.herramienta = Some(i);
                                    Vista::Inicio
                                }
                            });
                        }
                    });
                });
                if seleccion[i] {
                    ui.weak(*detalle);
                }
            });
        }
    });
    destino
}
