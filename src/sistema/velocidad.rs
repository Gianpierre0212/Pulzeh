//! Prueba de velocidad de descarga y subida con WinHTTP nativo.
//!
//! Solo se ejecuta cuando el usuario pulsa la prueba explícitamente. Descarga
//! 5 MB y sube 1 MB a `speed.cloudflare.com`; es el único servicio externo que
//! usa PULZEH y el resultado se muestra sin estimaciones si falla.
use std::time::Instant;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResultadoVelocidad {
    pub descarga_mbps: Option<f64>,
    pub subida_mbps: Option<f64>,
    pub detalle: String,
    pub duracion_ms: u64,
}

impl ResultadoVelocidad {
    pub fn resumen(&self) -> String {
        let d = self.descarga_mbps.map_or_else(
            || "descarga no disponible".into(),
            |v| format!("descarga {v:.2} Mbps"),
        );
        let s = self.subida_mbps.map_or_else(
            || "subida no disponible".into(),
            |v| format!("subida {v:.2} Mbps"),
        );
        let duracion = if self.duracion_ms > 0 {
            format!(" · {:.1} s", self.duracion_ms as f64 / 1000.)
        } else {
            String::new()
        };
        if self.detalle.is_empty() {
            format!("{d} · {s}{duracion}")
        } else {
            format!("{d} · {s} · {}{duracion}", self.detalle)
        }
    }
}

const HOST: &str = "speed.cloudflare.com";
const BYTES_DESCARGA: usize = 5_000_000;
const BYTES_SUBIDA: usize = 1_000_000;

#[cfg(windows)]
pub fn probar() -> ResultadoVelocidad {
    let inicio = Instant::now();
    let mut resultado = ResultadoVelocidad::default();
    let mut errores = Vec::new();
    match descargar(BYTES_DESCARGA) {
        Ok((bytes, segundos)) => {
            resultado.descarga_mbps = Some(bytes as f64 * 8. / segundos / 1_000_000.);
        }
        Err(e) => errores.push(format!("descarga: {e}")),
    }
    match subir(BYTES_SUBIDA) {
        Ok((bytes, segundos)) => {
            resultado.subida_mbps = Some(bytes as f64 * 8. / segundos / 1_000_000.);
        }
        Err(e) => errores.push(format!("subida: {e}")),
    }
    resultado.detalle = if errores.is_empty() {
        format!(
            "5 MB descargados y {} MB subidos a speed.cloudflare.com",
            BYTES_SUBIDA / 1_000_000
        )
    } else {
        errores.join(" · ")
    };
    resultado.duracion_ms = inicio.elapsed().as_millis() as u64;
    resultado
}

#[cfg(not(windows))]
pub fn probar() -> ResultadoVelocidad {
    ResultadoVelocidad {
        detalle: "Solo disponible en Windows".into(),
        duracion_ms: 0,
        ..Default::default()
    }
}

#[cfg(windows)]
struct Recurso(*mut std::ffi::c_void);

#[cfg(windows)]
impl Drop for Recurso {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: el puntero lo devolvió una API de WinHTTP y solo se cierra aquí.
            unsafe { windows_sys::Win32::Networking::WinHttp::WinHttpCloseHandle(self.0) };
        }
    }
}

#[cfg(windows)]
fn ancho(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(Some(0)).collect()
}

#[cfg(windows)]
struct Sesion {
    peticion: Recurso,
    // Los campos se liberan en orden: petición, conexión y sesión.
    _conexion: Recurso,
    _sesion: Recurso,
}

#[cfg(windows)]
fn abrir(verbo: &str, ruta: &str) -> Result<Sesion, String> {
    use windows_sys::Win32::Networking::WinHttp::*;
    let agente = ancho("PULZEH/2.0");
    let host = ancho(HOST);
    let verbo_w = ancho(verbo);
    let ruta_w = ancho(ruta);
    // SAFETY: todas las cadenas son UTF-16 terminadas en cero y viven durante
    // la llamada; los handles se envuelven en `Recurso` y se cierran al salir.
    unsafe {
        let sesion = WinHttpOpen(
            agente.as_ptr(),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if sesion.is_null() {
            return Err("no se pudo iniciar WinHTTP".into());
        }
        let sesion = Recurso(sesion);
        WinHttpSetTimeouts(sesion.0, 5_000, 5_000, 10_000, 15_000);
        let conexion = WinHttpConnect(sesion.0, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conexion.is_null() {
            return Err("no se pudo conectar con speed.cloudflare.com".into());
        }
        let conexion = Recurso(conexion);
        let peticion = WinHttpOpenRequest(
            conexion.0,
            verbo_w.as_ptr(),
            ruta_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if peticion.is_null() {
            return Err("no se pudo preparar la petición HTTPS".into());
        }
        Ok(Sesion {
            peticion: Recurso(peticion),
            _conexion: conexion,
            _sesion: sesion,
        })
    }
}

#[cfg(windows)]
fn codigo_http(peticion: &Recurso) -> Option<u32> {
    use windows_sys::Win32::Networking::WinHttp::*;
    let mut codigo = 0u32;
    let mut largo = std::mem::size_of::<u32>() as u32;
    // SAFETY: el búfer es local, del tamaño exacto indicado y el handle es válido.
    let ok = unsafe {
        WinHttpQueryHeaders(
            peticion.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            (&mut codigo as *mut u32).cast(),
            &mut largo,
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(codigo)
}

#[cfg(windows)]
fn descargar(bytes: usize) -> Result<(usize, f64), String> {
    use windows_sys::Win32::Networking::WinHttp::*;
    let ruta = format!("/__down?bytes={bytes}");
    let sesion = abrir("GET", &ruta)?;
    let peticion = &sesion.peticion;
    let inicio = Instant::now();
    // SAFETY: el handle es válido y sin cabeceras ni cuerpo opcionales.
    unsafe {
        if WinHttpSendRequest(peticion.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 {
            return Err("falló el envío de la petición de descarga".into());
        }
        if WinHttpReceiveResponse(peticion.0, std::ptr::null_mut()) == 0 {
            return Err("sin respuesta del servidor de prueba".into());
        }
    }
    if codigo_http(peticion) != Some(200) {
        return Err("el servidor de prueba no respondió 200".into());
    }
    let mut buffer = vec![0u8; 64 * 1024];
    let mut total = 0usize;
    loop {
        let mut leidos = 0u32;
        // SAFETY: el búfer local tiene `buffer.len()` bytes y `leidos` es local.
        let ok = unsafe {
            WinHttpReadData(
                peticion.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut leidos,
            )
        };
        if ok == 0 {
            return Err("lectura interrumpida".into());
        }
        if leidos == 0 {
            break;
        }
        total = total.saturating_add(leidos as usize);
        if total > bytes.saturating_mul(2) {
            break;
        }
    }
    let segundos = inicio.elapsed().as_secs_f64();
    if total != bytes || segundos <= 0.0 {
        return Err("transferencia incompleta o sin duración medible".into());
    }
    Ok((total, segundos))
}

#[cfg(windows)]
fn subir(bytes: usize) -> Result<(usize, f64), String> {
    use windows_sys::Win32::Networking::WinHttp::*;
    let sesion = abrir("POST", "/__up")?;
    let peticion = &sesion.peticion;
    let datos = vec![7_u8; bytes];
    let cabeceras = ancho("Content-Type: application/octet-stream");
    let inicio = Instant::now();
    // SAFETY: el handle es válido, la cabecera es UTF-16 terminada en cero y el
    // cuerpo vive hasta que termina la llamada sincrónica.
    unsafe {
        if WinHttpSendRequest(
            peticion.0,
            cabeceras.as_ptr(),
            u32::MAX,
            datos.as_ptr().cast(),
            datos.len() as u32,
            datos.len() as u32,
            0,
        ) == 0
        {
            return Err("falló el envío de datos".into());
        }
        if WinHttpReceiveResponse(peticion.0, std::ptr::null_mut()) == 0 {
            return Err("sin confirmación del servidor de prueba".into());
        }
    }
    let codigo = codigo_http(peticion);
    if !matches!(codigo, Some(200..=299)) {
        return Err("el servidor rechazó la subida".into());
    }
    let segundos = inicio.elapsed().as_secs_f64();
    if segundos <= 0.0 {
        return Err("tiempo no medible".into());
    }
    Ok((bytes, segundos))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn resumen_sin_datos_es_honesto() {
        let r = ResultadoVelocidad::default();
        let texto = r.resumen();
        assert!(texto.contains("descarga no disponible"));
        assert!(texto.contains("subida no disponible"));
        let con = ResultadoVelocidad {
            descarga_mbps: Some(93.456),
            subida_mbps: Some(12.3),
            detalle: "prueba".into(),
            duracion_ms: 1200,
        };
        assert!(con.resumen().contains("descarga 93.46 Mbps"));
        assert!(con.resumen().contains("subida 12.30 Mbps"));
        assert_eq!(con.duracion_ms, 1200);
    }
}
