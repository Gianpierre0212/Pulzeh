//! Lectura de sensores con APIs nativas y sin PowerShell ni WMI.
//!
//! Windows no ofrece una API Win32 para la temperatura de la CPU o la GPU.
//! Solo se publican las lecturas que el firmware expone de forma fiable:
//! temperaturas de almacenamiento mediante IOCTL. Si no hay datos, la lista
//! queda vacía y la interfaz indica "No disponible" en lugar de inventar valores.
use super::hardware;

/// Devuelve líneas con formato `Nombre · Valor` listas para la interfaz.
pub fn leer() -> Vec<String> {
    let mut salida = Vec::new();
    for disco in hardware::discos_fisicos() {
        if let Some(temp) = disco.temperatura_c {
            salida.push(format!("Disco {} · {temp:.1} °C", disco.nombre()));
        }
    }
    salida
}
