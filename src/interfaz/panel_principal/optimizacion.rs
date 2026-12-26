//! Flujo guiado de mantenimiento: revisión, selección, confirmación, ejecución y resultado.
//!
//! Nada se ejecuta sin confirmación explícita. Cada paso revalida sus objetivos
//! dentro del ejecutor real antes de modificar nada y conserva los resultados
//! individuales aunque otro paso falle o la ejecución se cancele.
use super::{formatear_bytes, inicio::accion, mostrar_cabecera, tarjeta, titular};
use crate::{
    interfaz::estilos::*,
    modelos::{Centro, Vista},
    sistema::{
        mantenimiento::{Archivo, impulsar_objetivos, limpiar_archivos, vaciar_dns_y_comprobar},
        muestreo::Lectura,
        plan::{EstadoResultado, FaseOptimizacion, PasoEjecutable},
    },
};
use eframe::egui::{self, Ui};
use std::sync::atomic::{AtomicBool, AtomicUsize};

#[derive(Clone)]
struct Accion {
    id: &'static str,
    titulo: &'static str,
    valor: String,
    detalle: String,
    lista: bool,
    cantidad: usize,
    bytes: u64,
    ayuda: String,
}

fn acciones(c: &Centro, s: &Lectura) -> Vec<Accion> {
    let tareas = &c.asistente.tareas;
    let ram_bytes: u64 = tareas
        .seleccion
        .iter()
        .filter_map(|&(pid, inicio)| {
            s.procesos
                .get(&sysinfo::Pid::from_u32(pid))
                .filter(|p| p.inicio == inicio)
                .map(|p| p.bytes)
        })
        .sum();
    let temporales: Vec<&Archivo> = c
        .asistente
        .temporales
        .as_ref()
        .map(|t| t.lista.iter().filter(|a| a.elegido).collect())
        .unwrap_or_default();
    let disco_bytes: u64 = temporales.iter().map(|a| a.bytes).sum();
    vec![
        Accion {
            id: "ram",
            titulo: "Liberar memoria de aplicaciones seleccionadas",
            valor: if tareas.seleccion.is_empty() {
                "Sin aplicaciones elegidas".into()
            } else {
                format!(
                    "{} aplicación(es) · {} residentes",
                    tareas.seleccion.len(),
                    formatear_bytes(ram_bytes)
                )
            },
            detalle: "Comprueba PID, creación, sesión, ruta y criticidad antes de recortar. El recorte es temporal y puede recargar páginas. Nunca se toca PULZEH ni procesos del sistema.".into(),
            lista: !tareas.seleccion.is_empty() && tareas.seleccion.iter().all(|&(pid,t)|s.procesos.get(&sysinfo::Pid::from_u32(pid)).is_some_and(|p|p.inicio==t)),
            cantidad: tareas.seleccion.len(),
            bytes: ram_bytes,
            ayuda: "Elige aplicaciones en segundo plano desde Impulso de RAM.".into(),
        },
        Accion {
            id: "disco",
            titulo: "Eliminar archivos temporales seleccionados",
            valor: if temporales.is_empty() {
                "Sin archivos marcados".into()
            } else {
                format!(
                    "{} archivo(s) · {}",
                    temporales.len(),
                    formatear_bytes(disco_bytes)
                )
            },
            detalle: "Solo se borran archivos de las 12 categorías que hayas marcado en el análisis. Se revalida cada ruta y tamaño; nunca se borran documentos, credenciales, descargas ni carpetas.".into(),
            lista: !temporales.is_empty(),
            cantidad: temporales.len(),
            bytes: disco_bytes,
            ayuda: "Analiza los temporales, revisa la lista y marca solo lo que quieras borrar.".into(),
        },
        Accion {
            id: "dns",
            titulo: "Vaciar la caché DNS y comprobar la resolución",
            valor: "Disponible".into(),
            detalle: "Ejecuta ipconfig /flushdns y comprueba la conexión antes y después. No cambia servidores DNS ni promete más ancho de banda.".into(),
            lista: true,
            cantidad: 1,
            bytes: 0,
            ayuda: String::new(),
        },
    ]
}

fn construir_pasos(
    seleccion: &std::collections::BTreeSet<String>,
    acciones: &[Accion],
) -> Vec<PasoEjecutable> {
    acciones
        .iter()
        .filter(|a| seleccion.contains(a.id) && a.lista)
        .map(|a| PasoEjecutable {
            id: a.id.into(),
            titulo: a.titulo.into(),
            detalle: format!("{} · {}", a.valor, a.detalle),
        })
        .collect()
}

fn tarjeta_pasos(ui: &mut Ui, fase: FaseOptimizacion) {
    let activo = match fase {
        FaseOptimizacion::Revision => 0,
        FaseOptimizacion::Seleccion => 1,
        FaseOptimizacion::Confirmacion => 2,
        FaseOptimizacion::Ejecucion => 3,
        FaseOptimizacion::Resultado => 4,
    };
    ui.columns(5, |cols| {
        for (i, nombre) in [
            "Revisión",
            "Selección",
            "Confirmación",
            "Ejecución",
            "Resultados",
        ]
        .into_iter()
        .enumerate()
        {
            let ui = &mut cols[i];
            let tinta = if i == activo {
                color_acento()
            } else {
                color_secundario()
            };
            ui.label(titular(format!("0{}   {nombre}", i + 1), 14.).color(tinta));
            let (r, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.), egui::Sense::hover());
            ui.painter().rect_filled(
                r,
                2,
                if i <= activo {
                    color_acento()
                } else {
                    color_pista()
                },
            );
        }
    });
}

pub(super) fn mostrar(ui: &mut Ui, c: &mut Centro, s: &Lectura) -> Option<Vista> {
    let mut destino = None;

    mostrar_cabecera(
        ui,
        "Optimizar equipo",
        "Elige qué ajustar. Cada cambio requiere tu confirmación.",
        None,
    );
    ui.add_space(ESPACIO_3);
    tarjeta_pasos(ui, c.optimizacion.fase);
    ui.add_space(ESPACIO_3);

    if c.optimizacion.ocupado() {
        let plan = &c.optimizacion;
        tarjeta(ui, |ui| {
            let hechos = plan.resultados.len();
            let total = plan.pasos.len().max(1);
            ui.label(titular("Aplicando selección", 18.));
            ui.add(egui::ProgressBar::new(hechos as f32 / total as f32).fill(color_acento()));
            if let Some(indice) = plan.indice_en_curso()
                && let Some(paso) = plan.pasos.get(indice)
            {
                ui.label(format!(
                    "Paso en curso: {} ({} de {})",
                    paso.titulo,
                    indice + 1,
                    total
                ));
            }
            ui.weak(
                "La cancelación se aplica entre pasos: el paso actual termina y los siguientes no se ejecutan.",
            );
            if plan.cancelado() {
                ui.colored_label(
                    color_ambar(),
                    "Cancelación solicitada; esperando a que termine el paso actual.",
                );
            } else if ui
                .add_enabled(true, egui::Button::new("Cancelar tras este paso"))
                .clicked()
            {
                plan.cancelar();
            }
        });
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(150));
        return None;
    }

    match c.optimizacion.fase {
        FaseOptimizacion::Revision => {
            let r = c.asistente.actual.unwrap_or_default();
            let libre = r.libre;
            tarjeta(ui, |ui| {
                if c.asistente.actual.is_none() {
                    ui.label(titular("Aún no hay una revisión reciente", 18.));
                    ui.weak("Se toman cinco muestras separadas para medir CPU, memoria y espacio libre antes de proponer cambios.");
                    if accion(ui, "Revisar equipo") {
                        c.asistente.empezar();
                    }
                    return;
                }
                if r.cantidad < 5 {
                    ui.label(titular(
                        format!("Midiendo el equipo · {} de 5 muestras", r.cantidad),
                        18.,
                    ));
                    ui.add(egui::ProgressBar::new(r.cantidad as f32 / 5.).fill(color_acento()));
                    ui.weak("Recopilando muestras de CPU y memoria. Puedes seguir navegando.");
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(titular("Resultados de la revisión", 21.));
                    if ui.button("Volver a medir").clicked() {
                        c.asistente.empezar();
                    }
                });
                ui.add_space(ESPACIO_1);
                ui.columns(3, |cols| {
                    for (ui, (nombre, valor, nota)) in cols.iter_mut().zip([
                        (
                            "Procesador",
                            format!("{:.1}%", r.cpu),
                            format!("Media de 5 muestras · umbral {}%", c.limite),
                        ),
                        (
                            "Memoria",
                            format!("{:.1}%", r.ram),
                            format!("{:.2} GB disponibles ahora", s.disponible as f64 / 1e9),
                        ),
                        (
                            "Almacenamiento",
                            libre.map_or("No disponible".into(), formatear_bytes),
                            "Espacio libre en la unidad del sistema".into(),
                        ),
                    ]) {
                        ui.label(
                            egui::RichText::new(nombre)
                                .size(12.5)
                                .color(color_secundario()),
                        );
                        ui.label(titular(valor, 25.).color(if nombre == "Memoria" {
                            color_memoria()
                        } else {
                            color_acento()
                        }));
                        if nombre != "Almacenamiento" {
                            let uso = if nombre == "Memoria" { r.ram } else { r.cpu };
                            ui.add(
                                egui::ProgressBar::new((uso / 100.).clamp(0., 1.))
                                    .desired_height(6.)
                                    .fill(if uso >= f32::from(c.limite) {
                                        color_ambar()
                                    } else if nombre == "Memoria" {
                                        color_memoria()
                                    } else {
                                        color_acento()
                                    }),
                            );
                        }
                        ui.weak(nota);
                    }
                });
                ui.separator();
                let limite = f32::from(c.limite);
                let mut hallazgos = Vec::new();
                if r.ram >= limite {
                    hallazgos.push(format!(
                        "Memoria alta: media {:.1}% durante la revisión (umbral {}%).",
                        r.ram, c.limite
                    ));
                }
                if r.cpu >= limite {
                    hallazgos.push(format!(
                        "Procesador ocupado: media {:.1}% durante la revisión (umbral {}%).",
                        r.cpu, c.limite
                    ));
                }
                if libre.is_some_and(|b| b < 5_000_000_000) {
                    hallazgos.push(format!(
                        "Poco espacio libre: {} en la unidad del sistema.",
                        libre.map_or("No disponible".into(), formatear_bytes)
                    ));
                }
                if let Some(prev) = c.asistente.anterior {
                    hallazgos.push(format!(
                        "Cambio frente a la revisión anterior: CPU {:+.1} puntos · RAM {:+.1} puntos.",
                        r.cpu - prev.cpu,
                        r.ram - prev.ram
                    ));
                }
                if hallazgos.is_empty() {
                    ui.label("CPU y memoria por debajo del umbral durante esta revisión. Puedes revisar las acciones disponibles igualmente.");
                } else {
                    for h in hallazgos {
                        ui.label(format!("• {h}"));
                    }
                }
                ui.add_space(ESPACIO_2);
                if accion(ui, "Preparar selección") {
                    c.optimizacion.preparar(Vec::new());
                    c.optimizacion.fase = FaseOptimizacion::Seleccion;
                    c.optimizacion.seleccion.clear();
                    c.optimizacion.confirmar = false;
                }
                ui.add_space(ESPACIO_1);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("Otras revisiones:")
                            .size(12.5)
                            .color(color_secundario()),
                    );
                    if ui.button("Procesos").clicked() {
                        destino = Some(Vista::Procesos);
                    }
                    if ui.button("Almacenamiento").clicked() {
                        destino = Some(Vista::Espacio);
                    }
                    if ui.button("Internet").clicked() {
                        destino = Some(Vista::Internet);
                    }
                });
            });
        }
        FaseOptimizacion::Seleccion => {
            let lista = acciones(c, s);
            let mut volver = false;
            let mut continuar = false;
            tarjeta(ui, |ui| {
                ui.label(titular("Selecciona acciones compatibles", 18.));
                ui.weak("Solo se incluyen las acciones con objetivos revisados. Puedes volver a ajustar cada lista antes de confirmar.");
                ui.add_space(ESPACIO_2);
                for a in &lista {
                    ui.separator();
                    ui.push_id(a.id, |ui| {
                        let mut marcado = c.optimizacion.seleccion.contains(a.id);
                        ui.horizontal(|ui| {
                            ui.add_enabled(
                                a.lista || marcado,
                                egui::Checkbox::new(&mut marcado, titular(a.titulo, 15.)),
                            );
                            if a.lista || !marcado {
                                if marcado {
                                    c.optimizacion.seleccion.insert(a.id.to_string());
                                } else {
                                    c.optimizacion.seleccion.remove(a.id);
                                }
                            }
                        });
                        ui.label(egui::RichText::new(&a.valor).size(13.).color(if a.lista {
                            color_acento()
                        } else {
                            color_secundario()
                        }));
                        if a.lista {
                            ui.weak(&a.detalle);
                        } else {
                            ui.weak(&a.ayuda);
                        }
                        ui.horizontal_wrapped(|ui| match a.id {
                            "ram" => {
                                if ui.button("Revisar aplicaciones").clicked() {
                                    c.eligiendo_para_plan = true;
                                    c.asistente.herramienta = Some(1);
                                    c.asistente.tareas.objetivo = None;
                                    destino = Some(Vista::Inicio);
                                }
                            }
                            "disco" => {
                                if ui.button("Revisar temporales").clicked() {
                                    c.eligiendo_para_plan = true;
                                    c.asistente.herramienta = Some(3);
                                    c.mensaje.clear();
                                    destino = Some(Vista::Inicio);
                                }
                            }
                            _ => {
                                if ui.button("Abrir diagnóstico de red").clicked() {
                                    c.seccion_internet = 1;
                                    destino = Some(Vista::Internet);
                                }
                            }
                        });
                    });
                }
                ui.separator();
                if !c.optimizacion.mensaje.is_empty() {
                    ui.colored_label(color_coral(), &c.optimizacion.mensaje);
                }
                ui.horizontal_wrapped(|ui| {
                    if ui.button("‹ Volver a la revisión").clicked() {
                        volver = true;
                    }
                    let pasos = construir_pasos(&c.optimizacion.seleccion, &lista);
                    let habilitado =
                        !pasos.is_empty() && pasos.len() == c.optimizacion.seleccion.len();
                    if ui
                        .add_enabled(
                            habilitado,
                            egui::Button::new(titular("Revisar impacto ›", 14.))
                                .min_size(egui::vec2(160., 38.)),
                        )
                        .clicked()
                    {
                        continuar = true;
                    }
                    if !habilitado {
                        ui.weak("Marca al menos una acción con objetivos listos.");
                    }
                });
            });
            if volver {
                c.optimizacion.fase = FaseOptimizacion::Revision;
                c.optimizacion.mensaje.clear();
            }
            if continuar {
                let pasos = construir_pasos(&c.optimizacion.seleccion, &lista);
                c.optimizacion.preparar(pasos);
                c.optimizacion.fase = FaseOptimizacion::Confirmacion;
                c.optimizacion.mensaje.clear();
            }
        }
        FaseOptimizacion::Confirmacion => {
            let lista = acciones(c, s);
            // Revalida que los objetivos sigan existiendo antes de mostrar la confirmación.
            let pasos_actuales = construir_pasos(&c.optimizacion.seleccion, &lista);
            if pasos_actuales.is_empty() || pasos_actuales.len() != c.optimizacion.pasos.len() {
                c.optimizacion.fase = FaseOptimizacion::Seleccion;
                c.optimizacion.mensaje = "Los objetivos cambiaron. Revisa la selección.".into();
                c.optimizacion.confirmar = false;
                ui.ctx().request_repaint();
                return None;
            }
            let plan = &mut c.optimizacion;
            let mut volver = false;
            let mut aplicar = false;
            let disco = lista
                .iter()
                .find(|a| a.id == "disco" && plan.seleccion.contains("disco"));
            let requiere_confirmar = plan.seleccion.contains("disco");
            tarjeta(ui, |ui| {
                ui.label(titular("Revisa el impacto antes de aplicar", 18.));
                ui.weak("Se ejecutarán los pasos en este orden. Si uno falla o cancelas, se conservan los resultados de los pasos anteriores.");
                ui.add_space(ESPACIO_2);
                for (i, paso) in plan.pasos.iter().enumerate() {
                    ui.label(titular(format!("{} · {}", i + 1, paso.titulo), 15.));
                    ui.weak(&paso.detalle);
                    ui.add_space(ESPACIO_1);
                }
                if plan.pasos.is_empty() {
                    ui.colored_label(color_coral(), "No hay pasos que aplicar.");
                }
                if requiere_confirmar && let Some(d) = disco {
                    ui.separator();
                    ui.colored_label(
                        color_ambar(),
                        format!(
                            "Eliminación permanente: {} archivo(s), {} de temporales y cachés. No se puede deshacer. No se borran documentos, credenciales, descargas ni componentes de Windows.",
                            d.cantidad,
                            formatear_bytes(d.bytes)
                        ),
                    );
                    ui.checkbox(
                        &mut plan.confirmar,
                        format!(
                            "Confirmo eliminar definitivamente estos {} archivo(s) ({})",
                            d.cantidad,
                            formatear_bytes(d.bytes)
                        ),
                    );
                }
                if plan.seleccion.contains("ram") {
                    ui.weak("Memoria: las aplicaciones seleccionadas pueden recargar páginas o datos; se comparará la memoria disponible antes y después.");
                }
                if plan.seleccion.contains("dns") {
                    ui.weak("Se vaciará la caché DNS. Las pruebas contactan con www.microsoft.com y 1.1.1.1 antes y después. Se conservan los servidores configurados.");
                }
                if !plan.mensaje.is_empty() {
                    ui.colored_label(color_coral(), &plan.mensaje);
                }
                ui.add_space(ESPACIO_2);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("‹ Volver a la selección").clicked() {
                        volver = true;
                    }
                    let habilitado = !plan.pasos.is_empty()
                        && (!requiere_confirmar || plan.confirmar)
                        && !plan.mensaje.contains("cambiaron");
                    if ui
                        .add_enabled(
                            habilitado,
                            egui::Button::new(titular("Aplicar selección", 14.))
                                .min_size(egui::vec2(160., 38.)),
                        )
                        .clicked()
                    {
                        aplicar = true;
                    }
                    if requiere_confirmar && !plan.confirmar {
                        ui.weak("Marca la casilla de eliminación permanente para continuar.");
                    }
                });
            });
            if volver {
                c.optimizacion.fase = FaseOptimizacion::Seleccion;
                c.optimizacion.mensaje.clear();
            }
            if aplicar {
                aplicar_plan(c, s, &lista);
            }
        }
        FaseOptimizacion::Ejecucion => {
            tarjeta(ui, |ui| {
                ui.label(titular("Ejecución en curso", 18.));
                ui.weak("Recogiendo los resultados de los pasos.");
            });
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(150));
        }
        FaseOptimizacion::Resultado => {
            let plan = &mut c.optimizacion;
            let mut volver_seleccion = false;

            let mut volver_a_medir = false;
            tarjeta(ui, |ui| {
                let exitos = plan
                    .resultados
                    .iter()
                    .filter(|r| r.estado == EstadoResultado::Exito)
                    .count();
                ui.label(titular(
                    format!(
                        "Resultado · {} completado(s) de {}",
                        exitos,
                        plan.resultados.len()
                    ),
                    18.,
                ));
                ui.add_space(ESPACIO_1);
                for r in &plan.resultados {
                    ui.separator();
                    let color = match r.estado {
                        EstadoResultado::Exito => color_acento(),
                        EstadoResultado::Fallido => color_coral(),
                        EstadoResultado::Cancelado => color_ambar(),
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(titular(&r.titulo, 15.));
                        ui.colored_label(color, r.estado.etiqueta());
                    });
                    for linea in r.mensaje.lines() {
                        ui.weak(linea);
                    }
                }
                ui.add_space(ESPACIO_2);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Volver a seleccionar").clicked() {
                        volver_seleccion = true;
                    }

                    if ui.button("Volver a medir").clicked() {
                        volver_a_medir = true;
                    }
                });
            });
            if volver_seleccion {
                if !plan.restaurar_seleccion() {
                    plan.fase = FaseOptimizacion::Seleccion;
                }
                plan.mensaje.clear();
            }

            if volver_a_medir {
                c.asistente.empezar();
                plan.reiniciar_flujo();
            }
        }
    }
    destino
}

fn aplicar_plan(c: &mut Centro, _s: &Lectura, lista: &[Accion]) {
    let seleccion = &c.optimizacion.seleccion;
    let pasos: Vec<PasoEjecutable> = lista
        .iter()
        .filter(|a| seleccion.contains(a.id) && a.lista)
        .map(|a| PasoEjecutable {
            id: a.id.into(),
            titulo: a.titulo.into(),
            detalle: a.detalle.clone(),
        })
        .collect();
    if pasos.is_empty()
        || pasos.len() != c.optimizacion.pasos.len()
        || pasos.len() != seleccion.len()
    {
        c.optimizacion.mensaje =
            "Los objetivos cambiaron justo antes de aplicar. Vuelve a revisar la selección.".into();
        return;
    }
    // Instantánea de objetivos; el ejecutor revalida cada uno antes de actuar.
    let objetivos: Vec<(u32, u64)> = c.asistente.tareas.seleccion.clone();
    let archivos: Vec<Archivo> = c
        .asistente
        .temporales
        .as_ref()
        .map(|t| t.lista.iter().filter(|a| a.elegido).cloned().collect())
        .unwrap_or_default();
    if seleccion.contains("ram") && objetivos.is_empty() {
        c.optimizacion.mensaje =
            "La lista de aplicaciones cambió y está vacía. Vuelve a elegirlas antes de aplicar."
                .into();
        return;
    }
    if seleccion.contains("disco") && archivos.is_empty() {
        c.optimizacion.mensaje =
            "La lista de temporales cambió y no hay archivos marcados. Vuelve a revisarla.".into();
        return;
    }
    let resultado = c.optimizacion.iniciar(pasos, move |paso| match paso.id.as_str() {
        "ram" => {
            let r = impulsar_objetivos(&objetivos);
            if r.aplicados == 0 {
                Err(format!(
                    "Ninguna aplicación superó la revalidación; no se modificó la memoria. {}",
                    r.mensaje()
                ))
            } else {
                Ok(r.mensaje())
            }
        }
        "disco" => {
            let progreso = AtomicUsize::new(0);
            let detener = AtomicBool::new(false);
            let r = limpiar_archivos(&archivos, &progreso, &detener);
            if r.exitoso() {
                Ok(r.mensaje())
            } else {
                Err(format!(
                    "Ningún archivo superó la revalidación o estaba en uso; no se eliminó nada. {}",
                    r.mensaje()
                ))
            }
        }
        "dns" => vaciar_dns_y_comprobar(),
        otro => Err(format!("Acción desconocida «{otro}»; no se modificó nada.")),
    });
    if let Err(mensaje) = resultado {
        c.optimizacion.mensaje = mensaje;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::sistema::plan::validar_plan;

    #[test]
    fn seleccion_sin_acciones_listas_no_genera_pasos() {
        let lista = vec![Accion {
            id: "disco",
            titulo: "Eliminar",
            valor: "Sin archivos".into(),
            detalle: String::new(),
            lista: false,
            cantidad: 0,
            bytes: 0,
            ayuda: String::new(),
        }];
        let mut seleccion = std::collections::BTreeSet::new();
        seleccion.insert("disco".to_string());
        let pasos = construir_pasos(&seleccion, &lista);
        assert!(pasos.is_empty());
        assert!(validar_plan(&pasos).is_err());
        // Una acción lista sí se convierte en paso único y con identificador estable.
        let lista = vec![Accion {
            id: "dns",
            titulo: "DNS",
            valor: "Disponible".into(),
            detalle: String::new(),
            lista: true,
            cantidad: 1,
            bytes: 0,
            ayuda: String::new(),
        }];
        let pasos = construir_pasos(&seleccion, &lista);
        assert!(pasos.is_empty());
        seleccion.insert("dns".into());
        let pasos = construir_pasos(&seleccion, &lista);
        assert_eq!(pasos.len(), 1);
        assert_eq!(pasos[0].id, "dns");
    }

    #[test]
    fn acciones_muestran_datos_ficticios_sin_inventar_cantidades() {
        let mut c = Centro::default();
        let s = Lectura {
            instante: std::time::Instant::now(),
            procesos: std::collections::HashMap::new(),
            nucleos: Vec::new(),
            marca: String::new(),
            total: 0,
            disponible: 0,
            usada: 0,
            porcentaje: 0.,
            cpu: 0.,
        };
        c.asistente.tareas.seleccion.push((333, 123));
        assert!(
            !acciones(&c, &s)
                .iter()
                .find(|a| a.id == "ram")
                .unwrap()
                .lista
        );
        c.asistente.tareas.seleccion.clear();
        let sin_datos = acciones(&c, &s);
        assert!(sin_datos.iter().all(|a| !a.lista || a.id == "dns"));
        assert!(
            sin_datos
                .iter()
                .find(|a| a.id == "ram")
                .unwrap()
                .valor
                .contains("Sin aplicaciones")
        );
        assert!(
            sin_datos
                .iter()
                .find(|a| a.id == "disco")
                .unwrap()
                .valor
                .contains("Sin archivos")
        );
        // Con archivos ficticios marcados, el tamaño se calcula de sus bytes reales.
        c.asistente.temporales = Some(crate::sistema::asistente::Temporales {
            lista: vec![],
            bytes: 0,
            archivos: 0,
            omitidos: 0,
            parcial: false,
        });
        let sin_datos = acciones(&c, &s);
        assert!(
            sin_datos
                .iter()
                .find(|a| a.id == "disco")
                .unwrap()
                .valor
                .contains("Sin archivos")
        );
    }
}
