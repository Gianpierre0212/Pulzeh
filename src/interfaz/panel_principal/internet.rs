use super::{formatear_bytes, formatear_velocidad_red, tarjeta, titular};
use crate::{
    modelos::Centro,
    sistema::{conectividad::*, red::EstadisticasRed, trabajos::ejecutar},
};
use egui::{self, Ui};
pub fn local(ui: &mut Ui, c: &mut Centro, red: &EstadisticasRed) {
    let local = &mut c.red_local;
    tarjeta(ui, |ui| {
        ui.label(titular("Red local", 19.));
        ui.weak("Comparar DNS consulta www.microsoft.com tres veces por servidor (Windows, Cloudflare y Google). El nombre de la red puede requerir permiso de ubicación. La prueba local envía cuatro solicitudes por puerta de enlace.");
        ui.add_enabled_ui(local.rx.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                for (titulo, trabajo) in [
                    ("Señal y canal Wi-Fi", wifi as fn() -> String),
                    ("Latencia al router", router),
                    ("Puertos UDP por PID", resumen_udp),
                    (
                        "Medir TCP y UDP · 5 s",
                        crate::sistema::motores::trafico::medir,
                    ),
                    ("Comparar DNS externos", comparar_dns),
                ] {
                    if ui.button(titulo).clicked() {
                        local.rx = Some(ejecutar(trabajo));
                        local.resultado.clear();
                    }
                }
            });
        });
        ui.weak("Medir TCP y UDP usa contadores locales y, si Windows lo permite, eventos de tamaño por proceso. No guarda direcciones ni contenido.");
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
        ui.weak(crate::sistema::motores::conexion::cobertura(
            red.conexiones_tcp.len(),
            mapa.values().map(|dato| dato.4).sum(),
        ));
        ui.collapsing("Consumo durante esta visita a Internet", |ui| {
            ui.weak("Solo incrementos de bytes TCP entre lecturas compatibles. Incluye sesiones ya cerradas. Se borra al cambiar de vista.");
            if local.consumo.parcial {ui.label("Registro parcial · límite de 256 procesos.");}
            if local.consumo.datos.is_empty() {
                ui.label("Todavía no hay incrementos medibles.");
            } else {
                let mut registros=local.consumo.datos.iter().collect::<Vec<_>>();
                registros.sort_by_key(|(_,(_,a,b))|std::cmp::Reverse(a.saturating_add(*b)));
                egui::ScrollArea::vertical().max_height(180.).show(ui,|ui|{
                    for ((pid,_),(nombre,rx,tx)) in registros {
                        ui.label(format!("{nombre} · PID {pid}   ↓ {}   ↑ {}",formatear_bytes(*rx),formatear_bytes(*tx)));
                    }
                });
                if ui.button("Reiniciar recuento").clicked(){ local.consumo=Default::default(); }
            }
        });
        if disponibles == 0 {
            ui.label(
                "Sin contadores EStats activos. El tráfico por aplicación no está disponible.",
            );
        }
        let mut filas: Vec<_> = mapa.into_iter().collect();
        filas.sort_by(|(_, a), (_, b)| (b.2 + b.3).total_cmp(&(a.2 + a.3)));
        let total = filas.iter().map(|(_, v)| v.2 + v.3).sum::<f64>();
        if total.is_finite()
            && total > 0.
            && let Some(((_, nombre), datos)) = filas.first()
        {
            let porcentaje = (datos.2 + datos.3) * 100. / total;
            ui.label(format!(
                "Mayor tráfico TCP observado · {nombre} · {porcentaje:.0} % del caudal medido"
            ));
        }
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
