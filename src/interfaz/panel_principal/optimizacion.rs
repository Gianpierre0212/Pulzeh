//! Acciones independientes con resultados compartidos entre Inicio y Optimizar.
use super::{Icono, formatear_bytes, inicio, mostrar_cabecera, mostrar_icono, tarjeta, titular};
use crate::{
    interfaz::estilos::*,
    modelos::{Centro, Vista},
    sistema::{mantenimiento::Tareas, muestreo::Lectura},
};
use egui::{self, Ui};

pub(super) const RAM: &str = "Solo con presión, hasta dos apps minimizadas e inactivas de 96 MB o más. Puede causar recargas.";
pub(super) const DNS: &str =
    "Mide DNS y TCP con www.microsoft.com e ICMP con 1.1.1.1. No modifica la red.";
pub(super) fn comprobar_dns(ui: &mut Ui, t: &mut Tareas) {
    let id = ui.id().with("confirmacion_dns");
    let pendiente = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(id).unwrap_or_default());
    if !pendiente {
        if inicio::accion(ui, "Probar conexión…") {
            ui.ctx().data_mut(|d| d.insert_temp(id, true));
        }
        return;
    }
    ui.vertical(|ui| {
        ui.label(DNS);
        if ui.button("Confirmar prueba").clicked() {
            ui.ctx().data_mut(|d| d.remove::<bool>(id));
            t.conexion();
        }
        if ui.button("Cancelar").clicked() {
            ui.ctx().data_mut(|d| d.remove::<bool>(id));
        }
    });
}

pub(super) fn ocupado(t: &Tareas) -> bool {
    t.impulso.is_some() || t.red.is_some() || t.borrando.is_some()
}
pub(super) fn resultado(ui: &mut Ui, t: &mut Tareas) {
    for (nombre, pendiente, texto) in [
        ("RAM", t.impulso.is_some(), &mut t.resultado_impulso),
        ("DNS y conexión", t.red.is_some(), &mut t.diagnostico),
        ("Disco", t.borrando.is_some(), &mut t.informe),
    ] {
        if pendiente || !texto.is_empty() {
            tarjeta(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(titular(nombre, 15.).color(color_acento()));
                    if pendiente {
                        ui.spinner();
                        ui.label("En curso…");
                    } else if ui.small_button("Descartar").clicked() {
                        texto.clear();
                    }
                });
                if !pendiente {
                    ui.label(texto.as_str());
                }
            });
            ui.add_space(8.);
        }
    }
}

pub(super) fn mostrar(ui: &mut Ui, c: &mut Centro, s: &Lectura) -> Option<Vista> {
    mostrar_cabecera(
        ui,
        "Optimizar",
        "Elige una intervención y comprueba el resultado.",
        None,
    );
    ui.add_space(ESPACIO_3);
    let a = &mut c.asistente;
    let pausa = a.tareas.vigilancia.en_pausa();
    let tarjetas = [
        (
            Icono::Memoria,
            color_memoria(),
            "Memoria",
            format!("{} disponibles", formatear_bytes(s.disponible)),
            RAM,
            if a.tareas.vigilancia.en_pausa() {
                "En pausa · 5 min"
            } else {
                "Liberar RAM"
            },
            a.tareas.impulso.is_some(),
        ),
        (
            Icono::Disco,
            color_ambar(),
            "Disco",
            "Temporales y cachés".into(),
            "Busca archivos antiguos. Tú decides qué se elimina de forma permanente.",
            "Limpiar disco…",
            a.tareas.borrando.is_some() || a.escaneo.is_some(),
        ),
        (
            Icono::Red,
            color_acento(),
            "Conexión",
            "DNS y latencia".into(),
            DNS,
            "Probar conexión",
            a.tareas.red.is_some(),
        ),
    ];
    ui.columns(3, |cols| {
        for (i, (icono, color, titulo, dato, detalle, boton, activo)) in
            tarjetas.into_iter().enumerate()
        {
            tarjeta(&mut cols[i], |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    mostrar_icono(ui, icono, 28., color);
                    ui.label(titular(titulo, 20.));
                });
                ui.add_space(10.);
                ui.label(titular(dato, 16.).color(color));
                let alto = if ui.available_width() < 240. {
                    125.
                } else {
                    86.
                };
                let y = ui.cursor().top();
                ui.label(
                    egui::RichText::new(detalle)
                        .size(14.)
                        .color(color_secundario()),
                );
                ui.add_space((y + alto - ui.cursor().top()).max(0.));
                ui.add_enabled_ui(
                    !activo && (i != 0 || (!pausa && a.tareas.borrando.is_none())),
                    |ui| {
                        if i == 2 && !activo {
                            comprobar_dns(ui, &mut a.tareas);
                        } else if inicio::accion_color(
                            ui,
                            if activo { "En curso…" } else { boton },
                            color,
                        ) {
                            match i {
                                0 => a.tareas.liberar_inactivas(),
                                1 => {
                                    c.mostrar_limpieza = true;
                                    a.analizar();
                                }
                                _ => {}
                            }
                        }
                    },
                );
            });
        }
    });
    ui.add_space(ESPACIO_3);
    resultado(ui, &mut a.tareas);
    if c.mostrar_limpieza
        && egui::Modal::new(egui::Id::new("limpieza_directa"))
            .show(ui.ctx(), |ui| {
                ui.set_width((ui.ctx().content_rect().width() - 90.).min(760.));
                ui.horizontal(|ui| {
                    ui.label(titular("Limpiar disco", 22.));
                    if ui.button("Cerrar").clicked() {
                        c.mostrar_limpieza = false;
                    }
                });
                egui::ScrollArea::vertical()
                    .max_height(ui.ctx().content_rect().height() * 0.68)
                    .show(ui, |ui| inicio::disco(ui, a));
            })
            .should_close()
    {
        c.mostrar_limpieza = false;
    }
    if !c.mostrar_limpieza {
        c.asistente.temporales = None;
    }
    if let Some((uso, limite, cache)) = c.compromiso {
        ui.add_space(8.);
        ui.weak(format!("Memoria comprometida {} de {}    ·    Caché del sistema {}",formatear_bytes(uso),formatear_bytes(limite),formatear_bytes(cache)))
        .on_hover_text("El compromiso incluye memoria respaldada por RAM o por el archivo de paginación. La caché puede reutilizarse y no se suma al espacio libre.");
    }
    ui.collapsing("Comparar memoria entre dos momentos", |ui| {
        ui.weak("Guarda una referencia local, usa tus aplicaciones y vuelve aquí. Solo se comparan los procesos presentes en ambas lecturas.");
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(s.total>0 && s.procesos.values().any(|p|p.inicio>0 && p.pid.as_u32()>4),egui::Button::new("Tomar referencia")).clicked() {
                c.foto_ram=crate::sistema::memoria::Instantanea::tomar(s,c.compromiso);
            }
            if c.foto_ram.is_some() && ui.button("Descartar referencia").clicked(){c.foto_ram=None;}
        });
        if let Some(base)=&c.foto_ram {
            if s.procesos.is_empty() || s.instante<=base.instante || s.total==0 {
                ui.weak("Esperando una lectura nueva con procesos…");
                return;
            }
            let dif = |actual:u64, anterior:u64|format!("{:+.1} MB",(actual as f64-anterior as f64)/1e6);
            ui.label(format!("Tras {} s · RAM disponible {}",s.instante.duration_since(base.instante).as_secs(),dif(s.disponible,base.disponible)));
            if let (Some((uso,_,cache)),Some((anterior,_,previa)))=(c.compromiso,base.compromiso){
                ui.label(format!("Compromiso {} · Caché del sistema {}",dif(uso,anterior),dif(cache,previa)));
            }
            ui.weak("Mayores cambios de memoria residente. Las páginas compartidas pueden figurar en varios procesos.");
            for (p,delta) in base.cambios(s) {
                ui.label(format!("{} · PID {} · {:+.2} MB",p.nombre.to_string_lossy(),p.pid,delta as f64/1e6));
            }
        }
    });
    eficiencia(ui, c, s);
    None
}

/// La aplicación objetivo figura en el botón y se vuelve a validar al pulsarlo.
fn eficiencia(ui: &mut Ui, c: &mut Centro, s: &Lectura) {
    tarjeta(ui, |ui| {
        ui.horizontal(|ui| {
            mostrar_icono(ui, Icono::Cpu, 26., color_acento());
            ui.label(titular("Eficiencia de CPU", 19.));
        });
        ui.add_space(5.);
        if let Some(e) = &c.eficiencia {
            ui.label(format!("Modo eficiencia activo en {} · PID {}. Se revierte al detectar que la ventana vuelve a estar visible o al salir de PULZEH.",e.nombre,e.pid));
            if inicio::accion(ui, "Restaurar") {
                if e.restaurar() {
                    c.historial.registrar(
                        "Eficiencia de CPU",
                        "Restaurada",
                        "EcoQoS",
                        "Estado anterior",
                        0,
                        false,
                    );
                    c.eficiencia = None;
                    c.ajuste = "Se restauró el estado anterior.".into();
                } else {
                    c.ajuste = "Windows no pudo restaurar el estado anterior.".into();
                }
            }
        } else if c.prioridad.is_some() {
            ui.label("Restaura primero la prioridad en Procesos.");
        } else {
            let candidato = s
                .procesos
                .values()
                .filter(|p| {
                    s.minimizadas.contains(&p.pid.as_u32())
                        && p.cpu.is_finite()
                        && c.cpu_sostenida
                            .get(&(p.pid.as_u32(), p.inicio))
                            .is_some_and(|n| *n >= 3)
                        && p.inicio > 0
                })
                .max_by(|a, b| a.cpu.total_cmp(&b.cpu));
            if let Some(p) = candidato {
                let nombre = p.nombre.to_string_lossy().to_string();
                ui.label("Windows dará preferencia al ahorro de energía en esta aplicación minimizada. Puede responder más lento hasta que restaures el ajuste.");
                let pid = p.pid.as_u32();
                ui.push_id((pid, p.inicio), |ui| {
                    if inicio::accion(ui, &format!("Activar en {nombre} · PID {pid}")) {
                        match crate::sistema::rendimiento::Eficiencia::minimizada(
                            pid, p.inicio, nombre,
                        ) {
                            Ok(e) => {
                                c.historial.registrar(
                                    "Eficiencia de CPU",
                                    &format!("PID {pid}"),
                                    "Estado anterior",
                                    "EcoQoS",
                                    0,
                                    true,
                                );
                                c.eficiencia = Some(e);
                                c.ajuste.clear();
                            }
                            Err(m) => c.ajuste = m,
                        }
                    }
                });
            } else {
                ui.weak("Se proponen aplicaciones minimizadas con tres minutos de antigüedad y tres lecturas de al menos el 5 % de un núcleo sin actividad de E/S registrada.");
            }
        }
        if !c.ajuste.is_empty() {
            ui.label(&c.ajuste);
        }
    });
}
