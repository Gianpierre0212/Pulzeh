//! Una sola serie externa no atribuye el problema al proveedor.
pub fn interpretar(rtts: &[u32], enviados: usize, tcp: bool) -> String {
    if rtts.is_empty() {
        return if tcp {
            "TCP responde, pero no se pudo medir ICMP. Puede haber filtrado.".into()
        } else {
            "Sin respuesta TCP ni ICMP. Comprueba el enlace y prueba la latencia al router antes de cambiar ajustes.".into()
        };
    }
    if !tcp {
        return "Hay respuesta IP, pero el destino HTTPS no respondió. Comprueba otro sitio y las políticas de red. El DNS ya resolvió.".into();
    }
    if rtts.len() < enviados {
        return "Faltan respuestas ICMP. Repite la prueba y compara con el router. Una serie corta no confirma pérdida de tráfico de aplicaciones.".into();
    }
    if rtts.len() < 4 || enviados != rtts.len() {
        return "Muestra insuficiente para evaluar la estabilidad. Repite la prueba.".into();
    }
    let mut tiempos = rtts.to_vec();
    tiempos.sort_unstable();
    let mediana =
        (f64::from(tiempos[(tiempos.len() - 1) / 2]) + f64::from(tiempos[tiempos.len() / 2])) / 2.;
    let variacion = rtts
        .windows(2)
        .map(|p| f64::from(p[0].abs_diff(p[1])))
        .sum::<f64>()
        / (rtts.len() - 1) as f64;
    let pauta = if variacion >= 20. {
        "Hay variación entre respuestas. Compara Wi-Fi y cable, y repite sin transferencias en curso."
    } else if mediana >= 100. {
        "El destino tiene latencia elevada en esta medición. Compara con el router y con otro destino."
    } else {
        "Sin señales claras de inestabilidad en esta muestra. La latencia no mide los Mbps contratados."
    };
    format!("Mediana externa {mediana:.1} ms · {pauta}")
}

pub fn cobertura(total: usize, tasas: usize) -> String {
    if total == 0 {
        return "No hay sesiones TCP visibles en esta muestra.".into();
    }
    if tasas > total {
        return "La muestra cambió. Esperando otra lectura.".into();
    }
    let pct = 100. * tasas as f64 / total as f64;
    format!(
        "{tasas} de {total} sesiones TCP visibles con velocidad medible ({pct:.0} %). Es cobertura de sesiones, no porcentaje de bytes de la red."
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn distingue_filtrado_y_alcance() {
        assert!(interpretar(&[], 6, true).contains("filtrado"));
        assert!(interpretar(&[], 6, false).contains("enlace"));
        assert!(interpretar(&[25], 6, false).contains("HTTPS"));
        assert!(interpretar(&[20, 21], 6, true).contains("Faltan"));
    }

    #[test]
    fn separa_variacion_de_latencia_sostenida() {
        assert!(interpretar(&[10, 95, 10, 95], 4, true).contains("variación"));
        assert!(interpretar(&[110, 120, 115, 115], 4, true).contains("elevada"));
        assert!(interpretar(&[5, 7, 5, 7], 4, true).contains("6.0 ms"));
        assert!(interpretar(&[1], 1, true).contains("insuficiente"));
        assert!(cobertura(8, 2).contains("25 %"));
        assert!(!cobertura(0, 0).contains('%'));
        assert!(!cobertura(3, 4).contains('%'));
    }
}

/// Solo se acumulan incrementos observados en dos muestras consecutivas.
/// Se conservan en memoria durante la visita a Internet, sin direcciones IP.
#[derive(Default)]
pub struct Consumo {
    pub datos: std::collections::BTreeMap<(u32, u64), (String, u64, u64)>,
    pub parcial: bool,
}
impl Consumo {
    pub fn sumar(&mut self, clave: (u32, u64), nombre: &str, entrada: u64, salida: u64) {
        if clave.1 == 0 || (entrada == 0 && salida == 0) {
            return;
        }
        if self.datos.len() >= 256 && !self.datos.contains_key(&clave) {
            self.parcial = true;
            return;
        }
        let fila = self
            .datos
            .entry(clave)
            .or_insert_with(|| (nombre.to_owned(), 0, 0));
        fila.1 = fila.1.saturating_add(entrada);
        fila.2 = fila.2.saturating_add(salida);
    }
}

#[test]
fn consumo_separa_reutilizacion_de_pid_y_limita_memoria() {
    let mut consumo = Consumo::default();
    consumo.sumar((7, 100), "a", 35, 12);
    consumo.sumar((7, 100), "a", 11, 7);
    consumo.sumar((7, 101), "b", 90, 0);
    consumo.sumar((8, 0), "sin identidad", 50, 0);
    assert_eq!(consumo.datos.len(), 2);
    assert_eq!(consumo.datos[&(7, 100)], ("a".into(), 46, 19));
    for id in 10..400 {
        consumo.sumar((id, 100), "x", 40, 2);
    }
    assert!(consumo.parcial);
    assert_eq!(consumo.datos.len(), 256);
}
