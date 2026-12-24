use super::{formatear_bytes, formatear_velocidad_red, tarjeta, titular};
use crate::{
    modelos::Centro,
    sistema::{conectividad::*, red::EstadisticasRed, trabajos::ejecutar},
};
use eframe::egui::{self, Ui};
pub fn local(ui: &mut Ui, c: &mut Centro, red: &EstadisticasRed) {
    let local = &mut c.red_local;
    tarjeta(ui, |ui| {
        ui.label(titular("Red local", 19.));
        ui.weak("Comparar DNS consulta www.microsoft.com mediante Windows, Cloudflare y Google. El nombre de la red puede requerir permiso de ubicación. La prueba local envía cuatro solicitudes por puerta de enlace.");
        ui.add_enabled_ui(local.rx.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                for (titulo, trabajo) in [
                    ("Señal y canal Wi-Fi", wifi as fn() -> String),
                    ("Latencia al router", router),
                    ("Puertos UDP por PID", resumen_udp),
                    ("Comparar DNS externos", comparar_dns),
                ] {
                    if ui.button(titulo).clicked() {
                        local.rx = Some(ejecutar(trabajo));
                        local.resultado.clear();
                    }
                }
            });
        });
        if let Some(rx) = &local.rx {
            match rx.try_recv() {
                Ok(v) => {
                    local.resultado = v;
                    local.rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    local.resultado = "No se completó la consulta".into();
                    local.rx = None;
                }
                Err(_) => {
                    ui.spinner();
                }
            }
        }
        if !local.resultado.is_empty() {
            egui::ScrollArea::vertical()
                .id_salt("local")
                .max_height(160.)
                .show(ui, |ui| {
                    ui.label(&local.resultado);
                });
        }
    });
    ui.add_space(12.);
    tarjeta(ui, |ui| {
        let mut mapa = std::collections::BTreeMap::new();
        let mut disponibles = 0;
        for conexion in &red.conexiones_tcp {
            let Some((entrada, salida)) = conexion.bytes else {
                continue;
            };
            disponibles += 1;
            let total = mapa
                .entry((conexion.pid, &conexion.nombre_proceso))
                .or_insert((0u64, 0u64, 0f64, 0f64, 0usize));
            total.0 += entrada;
            total.1 += salida;
            if let Some((rx, tx)) = conexion.tasa {
                total.2 += rx;
                total.3 += tx;
                total.4 += 1;
            }
        }
        ui.label(titular(
            format!(
                "Tráfico TCP medido   ·   {disponibles} de {} conexiones",
                red.conexiones_tcp.len()
            ),
            18.,
        ));
        ui.weak("IPv4 e IPv6 · Hasta 256 conexiones por muestra. Solo sesiones abiertas con contadores disponibles. Las tasas requieren dos lecturas. No incluye UDP.");
        if disponibles == 0 {
            ui.label(
                "Sin contadores EStats activos. El tráfico por aplicación no está disponible.",
            );
        }
        let mut filas: Vec<_> = mapa.into_iter().collect();
        filas.sort_by(|(_, a), (_, b)| (b.2 + b.3).total_cmp(&(a.2 + a.3)));
        for ((pid, nombre), (rx, tx, bajada, subida, n)) in filas {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{nombre} · PID {pid}"));
                if n > 0 {
                    ui.label(format!(
                        "↓ {}   ↑ {}",
                        formatear_velocidad_red(bajada),
                        formatear_velocidad_red(subida)
                    ));
                }
                ui.weak(format!(
                    "Recibido {} · Enviado {}",
                    formatear_bytes(rx),
                    formatear_bytes(tx)
                ));
            });
        }
    });
    ui.add_space(12.);
}
