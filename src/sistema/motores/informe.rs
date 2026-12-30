//! Exportación explícita con archivos nuevos y contenido estático.
use super::revision::RevisionProcesos;
use crate::{
    modelos::Vista,
    sistema::{asistente::Revision, muestreo::Lectura, trabajos::ejecutar},
};
use std::{io::Write, path::PathBuf};

fn escapar(s: &str, html: bool) -> String {
    let mut texto = String::new();
    for c in s.chars() {
        match c {
            '&' if html => texto.push_str("&amp;"),
            '<' if html => texto.push_str("&lt;"),
            '>' if html => texto.push_str("&gt;"),
            '"' | '\\' if !html => {
                texto.push('\\');
                texto.push(c);
            }
            _ if !html && (c.is_control() || c == '<') => {
                texto.push_str(&format!("\\u{:04x}", c as u32))
            }
            _ => texto.push(c),
        }
    }
    texto
}
fn documento(filas: &[String], html: bool) -> String {
    if html {
        let items = filas
            .iter()
            .map(|s| format!("<li>{}</li>", escapar(s, true)))
            .collect::<String>();
        format!(
            "<!doctype html><html lang=es><meta charset=utf-8><meta http-equiv=Content-Security-Policy content=\"default-src 'none'; style-src 'unsafe-inline'\"><title>PULZEH</title><style>body{{font:16px/1.5 system-ui;background:#161619;color:#fafafa;max-width:55em;margin:auto;padding:2em}}h1{{color:#ff6374}}li{{white-space:pre-wrap;border-bottom:1px solid #444;padding:.6em;overflow-wrap:anywhere}}</style><h1>PULZEH · Informe local</h1><ul>{items}</ul></html>"
        )
    } else {
        let items = filas
            .iter()
            .map(|s| format!("\"{}\"", escapar(s, false)))
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"version\":1,\"lecturas\":[{items}]}}")
    }
}
fn guardar(filas: Vec<String>, html: bool) -> Result<String, String> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Sin carpeta local")?);
    if !crate::sistema::mantenimiento::directorio_local(&base) {
        return Err("Carpeta local no verificable.".into());
    }
    let fecha = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "Reloj no disponible")?
        .as_nanos();
    let nombre = format!("PULZEH-{fecha}.{}", if html { "html" } else { "json" });
    let mut f = std::fs::File::create_new(base.join(&nombre))
        .map_err(|_| "No se pudo crear el informe.")?;
    f.write_all(documento(&filas, html).as_bytes())
        .and_then(|_| f.sync_all())
        .map_err(|_| "Escritura incompleta.")?;
    Ok(format!("Guardado en %LOCALAPPDATA%\\{nombre}"))
}

impl RevisionProcesos {
    pub fn completar(&mut self, r: Revision, s: &Lectura, limite: u8) {
        self.informe.push(format!(
            "CPU media {:.1} % · RAM media {:.1} % · cinco muestras",
            r.cpu, r.ram
        ));
        self.informe.push(format!(
            "RAM total {:.2} GB · en uso {:.2} GB · disponible {:.2} GB",
            s.total as f64 / 1e9,
            s.usada as f64 / 1e9,
            s.disponible as f64 / 1e9
        ));
        if let Some(b) = r.libre {
            self.informe
                .push(format!("Espacio libre {:.2} GB", b as f64 / 1e9));
        }
        if r.ram >= 85. {
            self.consejos
                .push(("Revisar consumo de memoria", Vista::Procesos));
        }
        if r.libre.is_some_and(|b| b < 5_000_000_000) {
            self.consejos
                .push(("Localizar archivos grandes", Vista::Espacio));
        }
        if r.cpu >= f32::from(limite) {
            self.consejos
                .push(("Comprobar procesos con carga sostenida", Vista::Procesos));
        }
        if self.candidatas > 0 {
            self.consejos
                .push(("Revisar actividad en segundo plano", Vista::Optimizar));
        }
        self.consejos.truncate(3);
        self.contexto = Some(ejecutar(|| {
            let inicio = crate::sistema::inicio::leer();
            let mut filas = vec![
                format!("Entradas de inicio visibles · {}", inicio.len()),
                super::arranque::incidencias(),
                format!(
                    "Servicio Windows Update · {}",
                    crate::sistema::seguridad::estado_servicio("wuauserv").unwrap_or("Sin datos")
                ),
                super::arranque::medir(),
            ];
            if let Some((usado, limite, _)) = crate::sistema::memoria::compromiso() {
                filas.push(format!(
                    "Memoria comprometida · {:.2} GB de {:.2} GB",
                    usado as f64 / 1e9,
                    limite as f64 / 1e9
                ));
            }
            filas
        }));
    }
    pub fn recibir(&mut self, ui: &mut egui::Ui) {
        if let Some(rx) = &self.contexto {
            match rx.try_recv() {
                Ok(filas) => self.informe.extend(filas),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(150));
                    return;
                }
                Err(_) => self.informe.push("Windows · lectura incompleta".into()),
            }
            self.contexto = None;
        }
    }

    pub fn exportar(&mut self, ui: &mut egui::Ui) {
        if self.contexto.is_some() {
            ui.weak("Consultando el registro local de Windows…");
            return;
        }
        if let Some(rx) = &self.guardando {
            match rx.try_recv() {
                Ok(r) => self.aviso = r.unwrap_or_else(|e| e),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ui.spinner();
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(100));
                    return;
                }
                Err(_) => self.aviso = "No se completó la exportación.".into(),
            }
            self.guardando = None;
        }
        ui.horizontal_wrapped(|ui|{
            ui.weak("Informe local con nombres de procesos");
            for (nombre,html) in [("Guardar HTML",true),("Guardar JSON",false)]{
                if ui.button(nombre).clicked(){
                    let mut filas=self.informe.clone();
                    filas.extend(self.consejos.iter().map(|(s,_)| format!("Recomendación · {s}")));
                    filas.push("E/S incluye otras transferencias además del disco. TCP solo cubre contadores disponibles.".into());
                    filas.extend(self.destacados.iter().map(|h|format!("{} · PID {} · {}",h.nombre,h.proceso.0,h.detalle)));
                    self.guardando=Some(ejecutar(move||guardar(filas,html)));
                    self.aviso.clear();
                    ui.ctx().request_repaint();
                    break;
                }
            }
        });
        if !self.aviso.is_empty() {
            ui.label(&self.aviso);
        }
    }
}
#[test]
fn neutraliza_texto_externo() {
    let f = vec!["<script>\"\\\n".to_owned()];
    assert!(!documento(&f, true).contains("<script>"));
    assert_eq!(
        documento(&f, false),
        r#"{"version":1,"lecturas":["\u003cscript>\"\\\u000a"]}"#
    );
    assert_eq!(documento(&[], false), r#"{"version":1,"lecturas":[]}"#);
}
