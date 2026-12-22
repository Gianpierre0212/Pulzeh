use super::{formatear_bytes, inicio::accion, mostrar_cabecera, tarjeta, titular};
use crate::{
    interfaz::estilos::*,
    sistema::{
        energia,
        utilidades::{CARPETAS, Utilidades},
    },
};
use eframe::egui::{self, Ui};
use std::path::Path;
fn explorar(arg: &std::ffi::OsStr, mensaje: &mut String) {
    let Some(dir) = std::env::var_os("SystemRoot") else {
        *mensaje = "Windows no disponible".into();
        return;
    };
    *mensaje = match std::process::Command::new(Path::new(&dir).join("explorer.exe"))
        .arg(arg)
        .spawn()
    {
        Ok(_) => "Solicitud enviada a Windows".into(),
        Err(e) => format!("No se pudo abrir: {e}"),
    };
}
pub(super) fn espacio(ui: &mut Ui, u: &mut Utilidades, discos: &sysinfo::Disks) {
    mostrar_cabecera(
        ui,
        "Almacenamiento",
        "Consulta tus unidades y localiza archivos grandes en el perfil local.",
        None,
    );
    ui.add_space(14.);
    tarjeta(ui, |ui| {
        for d in discos.list() {
            let total = d.total_space();
            if total == 0 {
                continue;
            }
            let libre = d.available_space();
            ui.horizontal(|ui| {
                ui.label(titular(d.mount_point().display().to_string(), 17.));
                ui.label(format!(
                    "{} libres de {}",
                    formatear_bytes(libre),
                    formatear_bytes(total)
                ));
            });
            let uso = 1. - libre as f32 / total as f32;
            ui.add(
                egui::ProgressBar::new(uso)
                    .fill(if uso > 0.9 {
                        color_coral()
                    } else {
                        color_memoria()
                    })
                    .desired_height(9.),
            );
            ui.add_space(6.);
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Sensor de almacenamiento").clicked() {
                explorar("ms-settings:storagepolicies".as_ref(), &mut u.mensaje)
            }
            if ui.button("Papelera de reciclaje").clicked() {
                explorar("shell:RecycleBinFolder".as_ref(), &mut u.mensaje)
            }
        });
    });
    ui.add_space(12.);
    u.recibir();
    tarjeta(ui, |ui| {
        ui.label(titular("Archivos grandes", 21.));
        ui.colored_label(color_secundario(),"Solo lectura · Hasta 100 resultados por tamaño. Se omiten enlaces y archivos sin conexión.");
        const MB: [u64; 4] = [100, 500, 1000, 5000];
        ui.add_enabled_ui(!u.ocupado(), |ui| {
            ui.horizontal_wrapped(|ui| {
                for (n, (nombre, _)) in CARPETAS.iter().enumerate() {
                    if ui.selectable_value(&mut u.carpeta, n, *nombre).changed() {
                        u.informe = None;
                        u.mensaje.clear();
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Desde");
                for (n, nombre) in ["100 MB", "500 MB", "1 GB", "5 GB"].iter().enumerate() {
                    if ui.selectable_value(&mut u.minimo, n, *nombre).changed() {
                        u.informe = None;
                        u.mensaje.clear();
                    }
                }
            });
        });
        if u.ocupado() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Buscando archivos…");
                if ui.button("Detener").clicked() {
                    u.detener()
                }
            });
        } else if accion(ui, "Analizar carpeta") {
            u.iniciar(MB[u.minimo]);
        }
        if !u.mensaje.is_empty() {
            ui.label(&u.mensaje);
        }
        if let Some(i) = &u.informe {
            ui.separator();
            ui.label(titular(
                format!(
                    "{} · {} encontrados · {} omitidos",
                    if i.parcial {
                        "Análisis parcial"
                    } else {
                        "Análisis finalizado"
                    },
                    i.encontrados,
                    i.omitidos
                ),
                16.,
            ));
            ui.label(format!(
                "Carpeta analizada: {} archivos · {} en total",
                i.archivos,
                formatear_bytes(i.bytes_totales)
            ));
            if i.bytes_totales > 0 {
                let ancho = ui.available_width().max(1.);
                for (nombre, bytes) in crate::sistema::utilidades::TIPOS_ARCHIVO
                    .iter()
                    .zip(i.por_tipo)
                    .filter(|(_, bytes)| *bytes > 0)
                {
                    let proporcion = bytes as f32 / i.bytes_totales as f32;
                    ui.horizontal(|ui| {
                        ui.add_sized([110., 18.], egui::Label::new(*nombre));
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2((ancho - 250.).max(60.), 9.),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(rect, 4., color_pista());
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(
                                rect.min,
                                egui::vec2(rect.width() * proporcion, rect.height()),
                            ),
                            4.,
                            color_memoria(),
                        );
                        ui.add_sized(
                            [110., 18.],
                            egui::Label::new(format!(
                                "{} · {:.1}%",
                                formatear_bytes(bytes),
                                proporcion * 100.
                            )),
                        );
                    });
                }
            }
            for (tam, ruta) in &i.grandes {
                ui.horizontal(|ui| {
                    if ui.button("Ver carpeta").clicked()
                        && let Some(p) = ruta.parent()
                    {
                        explorar(p.as_os_str(), &mut u.mensaje);
                    }
                    ui.colored_label(color_memoria(), formatear_bytes(*tam));
                    ui.add(
                        egui::Label::new(ruta.file_name().unwrap_or_default().to_string_lossy())
                            .truncate(),
                    )
                    .on_hover_text(ruta.display().to_string());
                });
            }
        }
    });
}
pub(super) fn caja(
    ui: &mut Ui,
    u: &mut Utilidades,
    tiempo: &str,
    bateria: Option<&energia::Bateria>,
) {
    mostrar_cabecera(
        ui,
        "Herramientas",
        "Abre el panel correspondiente de Windows y elige qué ajustes cambiar.",
        None,
    );
    ui.add_space(14.);
    u.recibir();
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if let Some(bateria) = bateria {
                // Solo los portátiles muestran y consultan el estado de la batería.
                ui.label(titular(bateria.resumen(), 18.).color(color_acento()));
                ui.separator();
                ui.label(bateria.detalle_capacidad());
            } else {
                ui.label(titular("Equipo de escritorio · sin batería", 18.).color(color_acento()));
            }
            ui.separator();
            ui.label(tiempo);
        });
        if !u.mensaje.is_empty() {
            ui.colored_label(color_secundario(), &u.mensaje);
        }
    });
    let grupos = [
        (
            "Aplicaciones",
            color_memoria(),
            [
                ("Inicio automático", "startupapps"),
                ("Aplicaciones instaladas", "appsfeatures"),
                ("Notificaciones", "notifications"),
            ],
        ),
        (
            "Protección",
            color_acento(),
            [
                ("Seguridad de Windows", "windowsdefender"),
                ("Windows Update", "windowsupdate"),
                ("Historial de actualizaciones", "windowsupdate-history"),
            ],
        ),
        (
            "Sistema",
            color_violeta(),
            [
                ("Energía y suspensión", "powersleep"),
                ("Pantalla", "display"),
                ("Solucionar problemas", "troubleshoot"),
            ],
        ),
        (
            "Conectividad",
            color_coral(),
            [
                ("Estado de red", "network-status"),
                ("Uso de datos", "datausage"),
                ("Bluetooth", "bluetooth"),
            ],
        ),
    ];
    for fila in grupos.chunks(2) {
        ui.add_space(12.);
        ui.columns(2, |cols| {
            for (col, (nombre, color, items)) in cols.iter_mut().zip(fila) {
                tarjeta(col, |ui| {
                    ui.label(titular(*nombre, 19.).color(*color));
                    ui.add_space(5.);
                    for (t, uri) in items {
                        if ui
                            .add_sized(
                                [ui.available_width(), 36.],
                                egui::Button::new(*t).corner_radius(9),
                            )
                            .clicked()
                        {
                            explorar(format!("ms-settings:{uri}").as_ref(), &mut u.mensaje);
                        }
                    }
                });
            }
        });
    }
    ui.add_space(12.);
    u.cargar_inicio();
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Aplicaciones de inicio", 19.).color(color_violeta()));
            ui.weak("Solo lectura · las entradas se leen del registro y de las carpetas Startup");
        });
        ui.add_space(4.);
        match &u.inicio {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Leyendo aplicaciones de inicio…");
                });
            }
            Some(lista) if lista.is_empty() => {
                ui.label("Windows no devolvió aplicaciones de inicio para este usuario.");
            }
            Some(lista) => {
                ui.label(format!(
                    "{} entradas detectadas. PULZEH no las modifica: actívalas o desactívalas en Configuración de Windows.",
                    lista.len()
                ));
                egui::ScrollArea::vertical()
                    .id_salt("apps_inicio")
                    .max_height(240.)
                    .show(ui, |ui| {
                        for app in lista {
                            ui.horizontal_wrapped(|ui| {
                                ui.strong(&app.nombre);
                                ui.weak(format!("· {} · {}", app.ambito, app.origen));
                            });
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&app.comando).monospace().small(),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&app.comando);
                            ui.add_space(4.);
                        }
                    });
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Administrar en Configuración de Windows")
                .clicked()
            {
                explorar("ms-settings:startupapps".as_ref(), &mut u.mensaje);
            }
            if ui.button("Volver a leer").clicked() {
                u.inicio = None;
                u.cargar_inicio();
            }
        });
    });
}
