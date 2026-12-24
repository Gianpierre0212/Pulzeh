//! Lectura de sensores con APIs nativas y sin PowerShell ni WMI.
//!
//! Windows no ofrece una API Win32 para la temperatura de la CPU o la GPU.
//! Solo se publican las lecturas que el firmware expone de forma fiable:
//! temperaturas de almacenamiento mediante IOCTL. Si no hay datos, la lista
//! queda vacía y la interfaz indica "No disponible" en lugar de inventar valores.
use super::hardware;

/// Lectura individual con su origen explícito para que la interfaz no mezcle
/// sensores de fuentes distintas ni sugiera datos que Windows no proporciona.
#[derive(Clone, Debug, PartialEq)]
pub struct Sensor {
    pub origen: &'static str,
    pub nombre: String,
    pub valor: String,
}

/// Devuelve las lecturas disponibles con su origen.
pub fn leer(discos: &[hardware::DiscoFisico]) -> Vec<Sensor> {
    let mut salida = Vec::new();
    for disco in discos {
        if let Some(temp) = disco.temperatura_c {
            salida.push(Sensor {
                origen: "Almacenamiento",
                nombre: disco.nombre(),
                valor: format!("{temp:.1} °C"),
            });
        }
    }
    salida
}
