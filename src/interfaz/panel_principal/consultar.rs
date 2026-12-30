use crate::sistema::motores::inspeccion::{self, Consulta};
use egui::Ui;

fn resultado(ui: &mut Ui, estado: &mut Consulta, filtrar: bool) {
    estado.recibir();
    if estado.pendiente.is_some() {
        ui.spinner();
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(150));
    } else if !estado.filas.is_empty() {
        if filtrar && estado.filas.len() > 1 {
            ui.add(egui::TextEdit::singleline(&mut estado.filtro).hint_text("Buscar DLL o ruta"));
        }
        let filtro = if filtrar {
            estado.filtro.trim().to_lowercase()
        } else {
            String::new()
        };
        let filas: Vec<_> = estado
            .filas
            .iter()
            .filter(|v| filtro.is_empty() || v.to_lowercase().contains(&filtro))
            .collect();
        if filtrar && estado.filas.len() > 1 {
            ui.weak(format!(
                "{} de {} módulos · tamaño de imagen",
                filas.len(),
                estado.filas.len()
            ));
        }
        egui::ScrollArea::vertical()
            .id_salt("resultados")
            .max_height(190.)
            .show(ui, |ui| {
                for fila in filas {
                    ui.add(egui::Label::new(fila).wrap());
                }
            });
        if ui.small_button("Ocultar informe").clicked() {
            *estado = Consulta::default();
        }
    }
}

pub(super) fn modulos(ui: &mut Ui, c: &mut Consulta, pid: u32, inicio: u64) {
    if c.destino != Some((pid, inicio)) {
        *c = Consulta {
            destino: Some((pid, inicio)),
            ..Default::default()
        };
    }
    ui.push_id(("modulos", pid, inicio), |ui| {
        if ui
            .add_enabled(
                c.pendiente.is_none(),
                egui::Button::new("Consultar DLL y módulos"),
            )
            .clicked()
        {
            c.filtro.clear();
            c.iniciar(move || inspeccion::modulos(pid, inicio).unwrap_or_else(|e| vec![e.into()]));
        }
        resultado(ui, c, true);
    });
}

pub(super) fn bloqueos(ui: &mut Ui, c: &mut Consulta) {
    ui.collapsing("¿Qué aplicación usa este archivo?", |ui| {
        ui.weak("Pega la ruta de un archivo local. Windows puede omitir algunos procesos. No se cerrará ninguna aplicación.");
        ui.add_enabled_ui(c.pendiente.is_none(), |ui| {
            if ui.add(egui::TextEdit::singleline(&mut c.filtro).desired_width(f32::INFINITY)
                .hint_text(r"C:\Carpeta\archivo.ext")).changed() {
                c.filas.clear();
            }
            if ui.add_enabled(!c.filtro.trim().is_empty(), egui::Button::new("Buscar aplicaciones")).clicked() {
                let ruta = std::path::PathBuf::from(c.filtro.trim().trim_matches('"'));
                c.iniciar(move || match inspeccion::usuarios_archivo(&ruta) {
                    Ok(v) if v.is_empty() => vec!["Windows no indicó aplicaciones. El archivo podría seguir en uso.".into()],
                    Ok(v) => v.into_iter().map(|(id,nombre)|format!("PID {id} · {nombre}")).collect(),
                    Err(e) => vec![e],
                });
            }
        });
        resultado(ui,c,false);
    });
}

pub(super) fn informe(ui: &mut Ui, titulo: &'static str, tarea: fn() -> String) {
    use std::sync::{Arc, Mutex};
    type Lectura = Arc<Mutex<Consulta>>;
    let id = egui::Id::new(("lectura_pulzeh", titulo));
    let estado = ui
        .ctx()
        .data_mut(|d| d.get_temp_mut_or_default::<Lectura>(id).clone());
    let Ok(mut c) = estado.lock() else { return };
    ui.push_id(titulo, |ui| {
        if ui
            .add_enabled(c.pendiente.is_none(), egui::Button::new(titulo))
            .clicked()
        {
            c.iniciar(move || vec![tarea()]);
        }
        resultado(ui, &mut c, false);
    });
}
