use super::{formatear_bytes, inicio::accion, mostrar_cabecera, tarjeta, titular};
use crate::{
    interfaz::estilos::*,
    sistema::{
        energia,
        utilidades::{CARPETAS, Utilidades},
    },
};
use egui::{self, Ui};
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
        if discos.list().is_empty() {
            ui.weak("Esperando información de las unidades…");
        }
        for d in discos.list() {
            let total = d.total_space();
            if total == 0 {
                continue;
            }
            let libre = d.available_space();
            ui.horizontal(|ui| {
                super::mostrar_icono(ui, super::Icono::Disco, 25., color_memoria());
                ui.label(titular(d.mount_point().display().to_string(), 21.));
                ui.label(
                    titular(
                        format!("{:.1}% en uso", 100. * (1. - libre as f64 / total as f64)),
                        18.,
                    )
                    .color(color_memoria()),
                );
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
        super::consultar::bloqueos(ui, &mut u.bloqueos);
        ui.collapsing("Revisión profunda de almacenamiento",|ui|{
            ui.weak("Solo lectura. No se vacía la Papelera ni se modifican aplicaciones, instaladores o actualizaciones.");
            super::consultar::informe(ui,"Contrastar carpetas con aplicaciones instaladas",crate::sistema::motores::catalogo::aplicaciones);
            super::consultar::informe(ui,"Medir archivos protegidos y Windows.old",crate::sistema::motores::catalogo::componentes);
            super::consultar::informe(ui,"Medir Windows Update y consultar categorías",crate::sistema::motores::catalogo::sistema);

        super::consultar::informe(
            ui,
            "Medir Papelera y paquetes antiguos",
            crate::sistema::motores::almacen::revisar,
        );
        });
    });
    ui.add_space(12.);
    u.recibir();
    super::pestanas(ui, &mut u.seccion, &["Archivos grandes", "Duplicados"]);
    if u.seccion == 1 {
        duplicados_card(ui, u);
        return;
    }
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
            if i.antiguos > 0 {
                ui.weak(format!(
                    "Sin modificar en un año · {} archivos · {} · solo lectura",
                    i.antiguos,
                    formatear_bytes(i.bytes_antiguos)
                ));
            }
            if i.bytes_totales > 0 {
                treemap(ui, &i.por_tipo, i.bytes_totales);
            }
            if !i.carpetas.is_empty() {
                ui.add_space(8.);
                ui.label(titular("Carpetas con más peso", 16.));
                for (nombre, bytes) in &i.carpetas {
                    let proporcion = *bytes as f32 / i.bytes_totales.max(1) as f32;
                    ui.horizontal(|ui| {
                        ui.add_sized([180., 18.], egui::Label::new(nombre.as_str()).truncate())
                            .on_hover_text(nombre);
                        ui.add(
                            egui::ProgressBar::new(proporcion)
                                .desired_width((ui.available_width() - 150.).max(60.))
                                .desired_height(8.),
                        );
                        ui.label(format!(
                            "{} · {:.1}%",
                            formatear_bytes(*bytes),
                            proporcion * 100.
                        ));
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

fn treemap(ui: &mut Ui, por_tipo: &[u64; 8], total: u64) {
    let tipos: Vec<(String, u64)> = crate::sistema::utilidades::TIPOS_ARCHIVO
        .iter()
        .zip(por_tipo.iter().copied())
        .filter(|(_, bytes)| *bytes > 0)
        .map(|(nombre, bytes)| ((*nombre).to_owned(), bytes))
        .collect();
    if tipos.is_empty() || total == 0 {
        return;
    }
    ui.add_space(8.);
    ui.label(titular("Mapa de bloques por tipo", 16.));
    let ancho = ui.available_width().max(120.);
    let (area, _) = ui.allocate_exact_size(egui::vec2(ancho, 128.), egui::Sense::hover());
    // Tonos derivados de acento, memoria y neutros: sin ámbar ni rojo, que se
    // reservan para avisos. La mezcla con el texto mantiene el contraste.
    let mezcla = |a: egui::Color32, b: egui::Color32, t: f32| -> egui::Color32 {
        let f = |x: u8, y: u8| (f32::from(x) * (1. - t) + f32::from(y) * t).round() as u8;
        egui::Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
    };
    let texto = color_texto();
    let colores = [
        color_acento(),
        color_memoria(),
        mezcla(color_acento(), texto, 0.30),
        mezcla(color_memoria(), texto, 0.30),
        mezcla(color_acento(), texto, 0.55),
        mezcla(color_memoria(), texto, 0.55),
        color_secundario(),
        mezcla(color_acento(), color_memoria(), 0.5),
    ];
    #[allow(clippy::too_many_arguments)]
    fn pintar(
        pintor: &egui::Painter,
        rect: egui::Rect,
        datos: &[(String, u64)],
        total: u64,
        colores: &[egui::Color32; 8],
        nivel: usize,
    ) {
        if datos.is_empty() || rect.width() < 2. || rect.height() < 2. {
            return;
        }
        if datos.len() == 1 {
            let color = crate::sistema::utilidades::TIPOS_ARCHIVO
                .iter()
                .position(|t| *t == datos[0].0)
                .map_or(colores[7], |i| colores[i]);
            pintor.rect_filled(rect.shrink(1.), 4., color.gamma_multiply(0.82));
            if rect.width() > 58. && rect.height() > 24. {
                pintor.text(
                    rect.left_top() + egui::vec2(6., 5.),
                    egui::Align2::LEFT_TOP,
                    format!(
                        "{}\n{:.0}%",
                        datos[0].0,
                        datos[0].1 as f64 / total.max(1) as f64 * 100.
                    ),
                    egui::FontId::proportional(12.),
                    color_fondo(),
                );
            }
            return;
        }
        let suma: u64 = datos.iter().map(|d| d.1).sum();
        if suma == 0 {
            return;
        }
        let mut acumulado = 0;
        let mut corte = 1;
        for (i, (_, bytes)) in datos.iter().enumerate() {
            acumulado += bytes;
            if acumulado * 2 >= suma && i + 1 < datos.len() {
                corte = i + 1;
                break;
            }
        }
        let fraccion = datos[..corte].iter().map(|d| d.1).sum::<u64>() as f32 / suma as f32;
        let (a, b) = if nivel.is_multiple_of(2) {
            (
                egui::Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.left() + rect.width() * fraccion, rect.bottom()),
                ),
                egui::Rect::from_min_max(
                    egui::pos2(rect.left() + rect.width() * fraccion, rect.top()),
                    rect.max,
                ),
            )
        } else {
            (
                egui::Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.right(), rect.top() + rect.height() * fraccion),
                ),
                egui::Rect::from_min_max(
                    egui::pos2(rect.left(), rect.top() + rect.height() * fraccion),
                    rect.max,
                ),
            )
        };
        pintar(pintor, a, &datos[..corte], total, colores, nivel + 1);
        pintar(pintor, b, &datos[corte..], total, colores, nivel + 1);
    }
    pintar(ui.painter(), area, &tipos, total, &colores, 0);
}

fn duplicados_card(ui: &mut Ui, u: &mut Utilidades) {
    u.recibir();
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Archivos duplicados", 21.));
            ui.weak("Comparación exacta · Para quitar una copia revisa las dos rutas y confirma.");
        });
        ui.colored_label(
            color_secundario(),
            "Agrupa archivos idénticos por tamaño y contenido. Los enlaces duros al mismo archivo físico se cuentan aparte.",
        );
        ui.add_enabled_ui(!u.duplicados_ocupado(), |ui| {
            ui.horizontal_wrapped(|ui| {
                for (n, (nombre, _)) in CARPETAS.iter().enumerate() {
                    if ui
                        .selectable_value(&mut u.dup_carpeta, n, *nombre)
                        .changed()
                    {
                        u.duplicados = None;
                        u.pareja = None;
                        u.dup_mensaje.clear();
                    }
                }
            });
        });
        if u.eliminando.is_some() {
            ui.spinner();
            ui.label("Comprobando las dos copias…");
            return;
        }
        if let Some((original, copia, bytes)) = u.pareja.clone() {
            ui.colored_label(
                color_coral(),
                "Se eliminará una copia definitivamente, sin pasar por la papelera.",
            );
            ui.label(format!("Conservar   {}", original.display()));
            ui.label(format!("Eliminar   {}", copia.display()));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Comparar y eliminar esta copia").clicked()
                    && let Some(perfil) = std::env::var_os("USERPROFILE")
                {
                    let raiz = std::path::PathBuf::from(perfil)
                        .join(crate::sistema::utilidades::CARPETAS[u.dup_carpeta].1);
                    u.inicio_borrado = Some(std::time::Instant::now());
                    u.eliminando = Some(crate::sistema::trabajos::ejecutar(move || {
                        crate::sistema::duplicados::quitar(&raiz, &original, &copia, bytes)
                    }));
                    u.pareja = None;
                }
                if ui.button("Cancelar").clicked() {
                    u.pareja = None;
                }
            });
            return;
        }
        if u.duplicados_ocupado() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Comparando archivos duplicados…");
                if ui.button("Detener").clicked() {
                    u.detener_duplicados();
                }
            });
        } else if accion(ui, "Buscar duplicados") {
            u.iniciar_duplicados();
        }
        if !u.dup_mensaje.is_empty() {
            ui.colored_label(color_coral(), &u.dup_mensaje);
        }
        if let Some(i) = &u.duplicados {
            ui.separator();
            ui.label(titular(
                format!(
                    "{} · {} grupos · {} recuperables · {} archivos analizados",
                    if i.parcial {
                        "Análisis parcial"
                    } else {
                        "Análisis finalizado"
                    },
                    i.grupos.len(),
                    formatear_bytes(i.bytes_recuperables()),
                    i.archivos
                ),
                16.,
            ));
            ui.weak(format!(
                "{} enlaces duros omitidos · {} archivos omitidos",
                i.enlaces_duros, i.omitidos
            ));
            if i.grupos.is_empty() {
                ui.label("No se encontraron duplicados exactos en la carpeta analizada.");
            }
            egui::ScrollArea::vertical()
                .id_salt("dup_grupos")
                .max_height(260.)
                .show(ui, |ui| {
                    for grupo in i.grupos.iter().take(50) {
                        egui::Frame::new()
                            .fill(color_barra_lateral())
                            .corner_radius(9)
                            .inner_margin(9)
                            .show(ui, |ui| {
                                ui.label(titular(
                                    format!(
                                        "{} · {} copias",
                                        formatear_bytes(grupo.bytes),
                                        grupo.archivos.len()
                                    ),
                                    14.,
                                ));
                                for ruta in &grupo.archivos {
                                    if ui.small_button("Revisar eliminación…").clicked()
                                        && let Some(original) =
                                            grupo.archivos.iter().find(|p| *p != ruta)
                                    {
                                        u.pareja =
                                            Some((original.clone(), ruta.clone(), grupo.bytes));
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.button("Ver carpeta").clicked()
                                            && let Some(p) = ruta.parent()
                                        {
                                            explorar(p.as_os_str(), &mut u.dup_mensaje);
                                        }
                                        ui.add(egui::Label::new(ruta.to_string_lossy()).truncate())
                                            .on_hover_text(ruta.display().to_string());
                                    });
                                }
                            });
                        ui.add_space(4.);
                    }
                });
        }
    });
}
pub(super) fn caja(
    ui: &mut Ui,
    u: &mut Utilidades,
    tiempo: &str,
    bateria: Option<&energia::Bateria>,
    historial: &mut crate::sistema::historial::Historial,
) {
    mostrar_cabecera(
        ui,
        "Herramientas",
        "Abre el panel correspondiente de Windows y elige qué ajustes cambiar.",
        None,
    );
    ui.add_space(14.);
    u.recibir();
    super::pestanas(
        ui,
        &mut u.seccion,
        &["Ajustes de Windows", "Aplicaciones de inicio"],
    );
    if u.seccion == 0 {
        tarjeta(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(bateria) = bateria {
                    // Solo los portátiles muestran y consultan el estado de la batería.
                    ui.label(titular(bateria.resumen(), 18.).color(color_acento()));
                    ui.separator();
                    ui.label(bateria.detalle_capacidad());
                } else {
                    ui.label(
                        titular("Equipo de escritorio · sin batería", 18.).color(color_acento()),
                    );
                }
                ui.separator();
                ui.label(tiempo);
            });
            if !u.mensaje.is_empty() {
                ui.colored_label(color_secundario(), &u.mensaje);
            }
        });
        ui.collapsing("Diagnóstico de Windows", |ui|{
            super::consultar::informe(ui,"Servicios y fallos recientes",crate::sistema::seguridad::resumen_windows);
            super::consultar::informe(ui,"Aplicaciones y tamaños declarados",crate::sistema::motores::catalogo::instaladas);
            super::consultar::informe(ui,"Suspensión e hibernación",crate::sistema::energia::suspension);
            ui.weak("Windows solicita confirmación para las operaciones que la requieren.");
            for (problema,detalle,uri) in [
                ("No se instala una actualización","Revisa el código de error antes de elegir una reparación.","windowsupdate-history"),
                ("Una app de la tienda no abre","En Opciones avanzadas prueba Reparar. Restablecer puede borrar sus datos.","appsfeatures"),
                ("Impresión detenida","Abre la cola y comprueba si hay trabajo pendiente antes de cancelarlo.","printers"),
                ("Hora incorrecta","Verifica zona horaria y sincronización.","dateandtime"),
                ("Conexión intermitente","Revisa el adaptador activo y sus propiedades antes de restablecer la red.","network-status"),
                ("Errores de Windows","Utiliza el solucionador del componente afectado. No se ejecutan comandos elevados.","troubleshoot"),
            ]{
                ui.collapsing(problema,|ui|{ui.label(detalle);if ui.button("Abrir en Windows").clicked(){explorar(format!("ms-settings:{uri}").as_ref(),&mut u.mensaje);}});
            }
        });
        ui.collapsing("Privacidad y segundo plano",|ui|{
            ui.weak("Estos ajustes se revisan en Windows. La disponibilidad depende de la edición y las políticas del equipo.");
            for (nombre,uri) in [
                ("Diagnóstico y comentarios","privacy-feedback"),
                ("Aplicaciones en segundo plano","privacy-backgroundapps"),
                ("Sugerencias y publicidad","privacy-general"),
                ("Instantáneas de Recall","privacy-snapshotsandapps"),
                ("Administrar Copilot y otras apps","appsfeatures"),
            ]{
                if ui.button(nombre).clicked(){explorar(format!("ms-settings:{uri}").as_ref(),&mut u.mensaje);}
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
                color_memoria(),
                [
                    ("Energía y suspensión", "powersleep"),
                    ("Pantalla", "display"),
                    ("Solucionar problemas", "troubleshoot"),
                ],
            ),
            (
                "Conectividad",
                color_acento(),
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
        return;
    }
    u.cargar_inicio();
    tarjeta(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(titular("Aplicaciones de inicio", 19.).color(color_acento()));
            ui.weak(
                "Registro y carpetas Startup · cambios del usuario con confirmación y respaldo",
            );
        });
        ui.add_space(4.);
        super::consultar::informe(
            ui,
            "Consultar demoras de arranque de Windows",
            crate::sistema::motores::arranque::medir,
        );
        if !u.inicio_mensaje.is_empty() {
            ui.colored_label(color_acento(), &u.inicio_mensaje);
        }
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
                    "{} entradas detectadas. Solo las entradas de usuario en HKCU\\Run pueden activarse o desactivarse aquí; el resto se administra en Configuración de Windows.",
                    lista.len()
                ));
                let mut cambio: Option<(String, bool, String)> = None;
                egui::ScrollArea::vertical()
                    .id_salt("apps_inicio")
                    .max_height(280.)
                    .show(ui, |ui| {
                        for app in lista {
                            ui.horizontal_wrapped(|ui| {
                                ui.strong(&app.nombre);
                                ui.weak(format!(
                                    "· {} · {} · {}",
                                    app.ambito, app.origen, app.estado
                                ));
                                if app.editable
                                    && let Some(valor) = &app.valor_registro
                                {
                                    let deshabilitada = app.estado.starts_with("Deshabilitada");
                                    if u.inicio_confirmar.as_deref() == Some(valor.as_str()) {
                                        ui.colored_label(
                                            color_coral(),
                                            if deshabilitada {
                                                "¿Confirmar habilitación?"
                                            } else {
                                                "¿Confirmar desactivación?"
                                            },
                                        );
                                        if ui.button("Confirmar").clicked() {
                                            cambio = Some((
                                                valor.clone(),
                                                deshabilitada,
                                                app.comando.clone(),
                                            ));
                                        }
                                        if ui.button("Cancelar").clicked() {
                                            u.inicio_confirmar = None;
                                        }
                                    } else {
                                        let texto = if deshabilitada {
                                            "Habilitar"
                                        } else {
                                            "Deshabilitar"
                                        };
                                        if ui.button(texto).clicked() {
                                            u.inicio_confirmar = Some(valor.clone());
                                        }
                                    }
                                }
                            });
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&app.comando).monospace().small(),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&app.comando);
                            ui.weak(format!("Editor declarado · {}",app.editor.as_deref().unwrap_or("No disponible"))).on_hover_text("El editor procede del recurso de versión del archivo. No acredita su firma.");
                            if let Some(info)=&app.observacion {
                                ui.label(info).on_hover_text("Coincidencia por ruta. El tiempo indica cuándo se abrió el programa, no cuánto retrasó el inicio. La RAM puede incluir páginas compartidas.");
                            } else {ui.weak("Sin coincidencia verificable entre los procesos activos.");}
                            ui.weak(if !app.editable {"Conserva esta entrada hasta comprobar su función en Windows."}
                                else if app.estado.starts_with("Deshabilitada") {"Actívala si necesitas que se abra al iniciar sesión."}
                                else {"Si reconoces la aplicación y solo la usas ocasionalmente, puedes abrirla a mano."});
                            ui.add_space(4.);
                        }
                    });
                if let Some((valor, habilitar, comando)) = cambio {
                    let inicio = std::time::Instant::now();
                    match crate::sistema::inicio::alternar_usuario(&valor, habilitar, &comando) {
                        Ok(mensaje) => {
                            historial.registrar(
                                if habilitar {
                                    "Inicio de aplicación habilitado"
                                } else {
                                    "Inicio de aplicación deshabilitado"
                                },
                                &mensaje,
                                if habilitar {
                                    "Deshabilitada"
                                } else {
                                    "Habilitada"
                                },
                                if habilitar {
                                    "Habilitada"
                                } else {
                                    "Deshabilitada"
                                },
                                inicio.elapsed().as_millis() as u64,
                                true,
                            );
                            u.inicio_respaldo = true;
                            u.inicio_mensaje = mensaje;
                            u.inicio_confirmar = None;
                            u.inicio = None;
                            u.cargar_inicio();
                        }
                        Err(e) => u.inicio_mensaje = e,
                    }
                }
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
                u.inicio_mensaje.clear();
                u.cargar_inicio();
            }
            if u.inicio_respaldo {
                if u.inicio_restaurar_confirmar {
                    ui.colored_label(
                        color_coral(),
                        "¿Confirmar restauración de todos los cambios de inicio?",
                    );
                    if ui.button("Confirmar restauración").clicked() {
                        let inicio = std::time::Instant::now();
                        match crate::sistema::inicio::restaurar_respaldo() {
                            Ok(mensaje) => {
                                historial.registrar(
                                    "Inicio restaurado al estado original",
                                    &mensaje,
                                    "Cambios de esta aplicación",
                                    "Estado original guardado",
                                    inicio.elapsed().as_millis() as u64,
                                    false,
                                );
                                u.inicio_respaldo = false;
                                u.inicio_mensaje = mensaje;
                                u.inicio_restaurar_confirmar = false;
                                u.inicio = None;
                                u.cargar_inicio();
                            }
                            Err(e) => u.inicio_mensaje = e,
                        }
                    }
                    if ui.button("Cancelar restauración").clicked() {
                        u.inicio_restaurar_confirmar = false;
                    }
                } else if ui.button("Restaurar cambios de inicio").clicked() {
                    u.inicio_restaurar_confirmar = true;
                }
            }
        });
    });
}
