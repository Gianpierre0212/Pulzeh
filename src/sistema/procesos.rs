//! Detalles puntuales de procesos que no se consultan en cada muestra.
//!
//! La ruta del ejecutable se obtiene solo cuando el usuario abre el detalle de
//! una aplicación concreta, con el PID y el instante de creación ya validados.
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    },
};

/// Ruta completa del ejecutable de un proceso vivo.
///
/// Devuelve `None` si Windows deniega el acceso (por ejemplo, procesos de otro
/// usuario o protegidos por el sistema) o si el PID ya no existe.
pub fn ruta_ejecutable(pid: u32) -> Option<String> {
    if pid <= 4 {
        return None;
    }
    // SAFETY: se solicita únicamente consulta limitada y el handle se cierra
    // en todas las salidas; el búfer UTF-16 pertenece a esta función.
    unsafe {
        let proceso = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proceso.is_null() {
            return None;
        }
        let mut bufer = [0u16; 1024];
        let mut largo = bufer.len() as u32;
        let ok =
            QueryFullProcessImageNameW(proceso, PROCESS_NAME_WIN32, bufer.as_mut_ptr(), &mut largo);
        CloseHandle(proceso);
        if ok == 0 || largo == 0 || largo as usize > bufer.len() {
            return None;
        }
        let ruta = String::from_utf16_lossy(&bufer[..largo as usize]);
        (!ruta.trim().is_empty()).then_some(ruta)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ruta_del_propio_proceso_es_absoluta() {
        let ruta =
            ruta_ejecutable(std::process::id()).expect("la ruta propia debe estar accesible");
        assert!(std::path::Path::new(&ruta).is_absolute());
        assert!(
            ruta.to_lowercase().contains("pulzeh"),
            "ruta inesperada: {ruta}"
        );
    }

    #[test]
    fn pid_del_sistema_no_se_consulta() {
        assert!(ruta_ejecutable(4).is_none());
        assert!(ruta_ejecutable(0).is_none());
    }
}
