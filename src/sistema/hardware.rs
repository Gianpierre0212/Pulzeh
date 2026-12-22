//! Inventario de hardware con APIs nativas de Windows.
//!
//! Se evita lanzar PowerShell o consultar WMI, que en equipos reales tardan
//! cientos de milisegundos y despiertan procesos auxiliares. Las consultas se
//! hacen bajo demanda y se cachean en la capa que las consume.
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    DEVICE_SEEK_PENALTY_DESCRIPTOR, GET_LENGTH_INFORMATION, IOCTL_DISK_GET_LENGTH_INFO,
    IOCTL_STORAGE_PREDICT_FAILURE, IOCTL_STORAGE_QUERY_PROPERTY, IOCTL_STORAGE_READ_CAPACITY,
    PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PREDICT_FAILURE,
    STORAGE_PROPERTY_QUERY, STORAGE_READ_CAPACITY, STORAGE_TEMPERATURE_DATA_DESCRIPTOR,
    STORAGE_TEMPERATURE_VALUE_NOT_REPORTED, StorageDeviceProperty,
    StorageDeviceSeekPenaltyProperty, StorageDeviceTemperatureProperty,
};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
    RegQueryValueExW,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grafico {
    pub nombre: String,
    pub controlador: String,
}

#[derive(Clone, Debug, Default)]
pub struct DiscoFisico {
    pub indice: u32,
    pub modelo: String,
    pub interfaz: String,
    pub tipo: String,
    pub bytes: Option<u64>,
    pub temperatura_c: Option<f64>,
    pub salud: Option<String>,
}

impl DiscoFisico {
    pub fn nombre(&self) -> String {
        if self.modelo.is_empty() {
            format!("Disco físico {}", self.indice)
        } else {
            self.modelo.clone()
        }
    }
}

fn ancho(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(Some(0)).collect()
}

fn cadena_registro(clave: HKEY, nombre: &str) -> Option<String> {
    let nombre_w = ancho(nombre);
    let mut tipo = 0u32;
    let mut bytes = 0u32;
    // Primera llamada: consulta el tamaño. Con un límite razonable evitamos
    // reservar memoria arbitraria si el registro devuelve un valor corrupto.
    let estado = unsafe {
        RegQueryValueExW(
            clave,
            nombre_w.as_ptr(),
            null(),
            &mut tipo,
            null_mut(),
            &mut bytes,
        )
    };
    if estado != ERROR_SUCCESS || bytes == 0 || bytes > 65_536 {
        return None;
    }
    let mut datos = vec![0u8; bytes as usize];
    let estado = unsafe {
        RegQueryValueExW(
            clave,
            nombre_w.as_ptr(),
            null(),
            &mut tipo,
            datos.as_mut_ptr(),
            &mut bytes,
        )
    };
    if estado != ERROR_SUCCESS {
        return None;
    }
    // REG_SZ (1) y REG_EXPAND_SZ (2) se guardan como UTF-16LE terminado en cero.
    if !matches!(tipo, 1 | 2) {
        return None;
    }
    let mut unidades: Vec<u16> = datos
        .as_chunks::<2>()
        .0
        .iter()
        .map(|par| u16::from_le_bytes(*par))
        .take_while(|&u| u != 0)
        .collect();
    if unidades.is_empty() {
        return None;
    }
    // Algunos controladores dejan un segundo terminador; se recorta al primer cero.
    if let Some(pos) = unidades.iter().position(|&u| u == 0) {
        unidades.truncate(pos);
    }
    let texto = String::from_utf16_lossy(&unidades).trim().to_owned();
    (!texto.is_empty()).then_some(texto)
}

/// Adaptadores gráficos presentes en el registro de Windows.
///
/// La clase `{4d36e968-e325-11ce-bfc1-08002be10318}` la mantiene el propio
/// Windows para cada controlador de pantalla instalado.
pub fn graficos() -> Vec<Grafico> {
    let mut salida: Vec<Grafico> = Vec::new();
    let ruta =
        ancho(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}");
    let mut clase: HKEY = null_mut();
    let estado = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            ruta.as_ptr(),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &mut clase,
        )
    };
    if estado != ERROR_SUCCESS {
        return salida;
    }
    let mut indice = 0u32;
    loop {
        let mut nombre = [0u16; 256];
        let mut largo = nombre.len() as u32;
        let estado = unsafe {
            RegEnumKeyExW(
                clase,
                indice,
                nombre.as_mut_ptr(),
                &mut largo,
                null(),
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        indice += 1;
        if estado == ERROR_NO_MORE_ITEMS {
            break;
        }
        if estado != ERROR_SUCCESS {
            continue;
        }
        let subclave = String::from_utf16_lossy(&nombre[..largo as usize]);
        let mut clave: HKEY = null_mut();
        if unsafe {
            RegOpenKeyExW(
                clase,
                ancho(&subclave).as_ptr(),
                0,
                KEY_READ | KEY_WOW64_64KEY,
                &mut clave,
            )
        } != ERROR_SUCCESS
        {
            continue;
        }
        if let Some(descripcion) = cadena_registro(clave, "DriverDesc") {
            let controlador = cadena_registro(clave, "DriverVersion")
                .map(|v| format!("Controlador {v}"))
                .unwrap_or_else(|| "Versión de controlador no disponible".into());
            let grafico = Grafico {
                nombre: descripcion,
                controlador,
            };
            if !salida.contains(&grafico) {
                salida.push(grafico);
            }
        }
        unsafe { RegCloseKey(clave) };
    }
    unsafe { RegCloseKey(clase) };
    salida
}

/// Resumen legible de los adaptadores gráficos para la tarjeta de Hardware.
pub fn resumen_graficos() -> String {
    let lista = graficos();
    if lista.is_empty() {
        return "No disponible".into();
    }
    lista
        .into_iter()
        .map(|g| format!("{} · {}", g.nombre, g.controlador))
        .collect::<Vec<_>>()
        .join("\n")
}

fn abrir_disco(indice: u32) -> Option<HANDLE> {
    let ruta = ancho(&format!(r"\\.\PhysicalDrive{indice}"));
    // Solicitamos solo atributos: Windows permite consultar propiedades y
    // capacidad sin permisos de administrador y sin abrir el volumen para
    // lectura de datos.
    let h = unsafe {
        CreateFileW(
            ruta.as_ptr(),
            FILE_READ_ATTRIBUTES,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    };
    if h.is_null() || h == INVALID_HANDLE_VALUE {
        None
    } else {
        Some(h)
    }
}

fn consultar_propiedad(dispositivo: HANDLE, id: i32, salida: &mut [u8]) -> bool {
    let consulta = STORAGE_PROPERTY_QUERY {
        PropertyId: id,
        QueryType: PropertyStandardQuery,
        ..Default::default()
    };
    let mut devueltos = 0u32;
    // Windows rellena la salida con una estructura de tamaño variable; el
    // búfer lo aporta el llamador con capacidad suficiente.
    let ok = unsafe {
        DeviceIoControl(
            dispositivo,
            IOCTL_STORAGE_QUERY_PROPERTY,
            (&consulta as *const STORAGE_PROPERTY_QUERY).cast::<c_void>(),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            salida.as_mut_ptr().cast::<c_void>(),
            salida.len() as u32,
            &mut devueltos,
            null_mut(),
        )
    };
    ok != 0 && devueltos > 0
}

fn cadena_en(bufer: &[u8], desplazamiento: u32) -> String {
    let inicio = desplazamiento as usize;
    if inicio == 0 || inicio >= bufer.len() {
        return String::new();
    }
    let fin = bufer[inicio..]
        .iter()
        .position(|&b| b == 0)
        .map_or(bufer.len(), |n| inicio + n);
    String::from_utf8_lossy(&bufer[inicio..fin])
        .trim()
        .to_owned()
}

fn nombre_interfaz(tipo: i32) -> &'static str {
    use windows_sys::Win32::Storage::FileSystem::{
        BusTypeAta, BusTypeFileBackedVirtual, BusTypeMmc, BusTypeNvme, BusTypeRAID, BusTypeSas,
        BusTypeSata, BusTypeScsi, BusTypeSpaces, BusTypeUfs, BusTypeUsb,
    };
    [
        (BusTypeScsi, "SCSI"),
        (BusTypeAta, "ATA"),
        (BusTypeUsb, "USB"),
        (BusTypeRAID, "RAID"),
        (BusTypeSas, "SAS"),
        (BusTypeSata, "SATA"),
        (BusTypeMmc, "eMMC"),
        (BusTypeFileBackedVirtual, "Virtual"),
        (BusTypeSpaces, "Espacios de almacenamiento"),
        (BusTypeNvme, "NVMe"),
        (BusTypeUfs, "UFS"),
    ]
    .into_iter()
    .find(|(id, _)| *id == tipo)
    .map_or("No disponible", |(_, nombre)| nombre)
}

fn leer_temperatura(dispositivo: HANDLE) -> Option<f64> {
    let mut bufer = [0u8; 512];
    if !consultar_propiedad(dispositivo, StorageDeviceTemperatureProperty, &mut bufer) {
        return None;
    }
    // La cabecera es estable y `InfoCount` indica cuántas entradas siguen.
    let cabecera = unsafe {
        std::ptr::read_unaligned(bufer.as_ptr().cast::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>())
    };
    if cabecera.InfoCount == 0 || bufer.len() < size_of::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>() {
        return None;
    }
    let info = unsafe {
        std::ptr::read_unaligned(
            bufer
                .as_ptr()
                .add(
                    size_of::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>()
                        - size_of::<windows_sys::Win32::System::Ioctl::STORAGE_TEMPERATURE_INFO>(),
                )
                .cast::<windows_sys::Win32::System::Ioctl::STORAGE_TEMPERATURE_INFO>(),
        )
    };
    if u32::from(info.Temperature as u16) == STORAGE_TEMPERATURE_VALUE_NOT_REPORTED {
        return None;
    }
    let valor = f64::from(info.Temperature);
    (0.0..=125.0).contains(&valor).then_some(valor)
}

fn leer_salud(dispositivo: HANDLE) -> Option<String> {
    let mut datos = STORAGE_PREDICT_FAILURE::default();
    let mut devueltos = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            dispositivo,
            IOCTL_STORAGE_PREDICT_FAILURE,
            null(),
            0,
            (&mut datos as *mut STORAGE_PREDICT_FAILURE).cast::<c_void>(),
            size_of::<STORAGE_PREDICT_FAILURE>() as u32,
            &mut devueltos,
            null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    Some(if datos.PredictFailure == 0 {
        "Sin fallo previsto".into()
    } else {
        "Fallo previsto".into()
    })
}

fn leer_tamano(dispositivo: HANDLE) -> Option<u64> {
    let mut datos = GET_LENGTH_INFORMATION::default();
    let mut devueltos = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            dispositivo,
            IOCTL_DISK_GET_LENGTH_INFO,
            null(),
            0,
            (&mut datos as *mut GET_LENGTH_INFORMATION).cast::<c_void>(),
            size_of::<GET_LENGTH_INFORMATION>() as u32,
            &mut devueltos,
            null_mut(),
        )
    };
    if ok != 0 && datos.Length > 0 {
        return Some(datos.Length as u64);
    }
    // Algunos controladores NVMe deniegan IOCTL_DISK_GET_LENGTH_INFO sin acceso
    // de lectura, pero sí responden a la consulta de capacidad de almacenamiento.
    let mut capacidad = STORAGE_READ_CAPACITY {
        Version: 1,
        Size: size_of::<STORAGE_READ_CAPACITY>() as u32,
        ..Default::default()
    };
    let mut devueltos = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            dispositivo,
            IOCTL_STORAGE_READ_CAPACITY,
            null(),
            0,
            (&mut capacidad as *mut STORAGE_READ_CAPACITY).cast::<c_void>(),
            size_of::<STORAGE_READ_CAPACITY>() as u32,
            &mut devueltos,
            null_mut(),
        )
    };
    if ok != 0 && capacidad.NumberOfBlocks > 0 {
        let bytes = capacidad.NumberOfBlocks as u64 * u64::from(capacidad.BlockLength);
        return (bytes > 0).then_some(bytes);
    }
    None
}

fn consultar_disco(indice: u32) -> Option<DiscoFisico> {
    let dispositivo = abrir_disco(indice)?;
    // A partir de aquí cerramos el identificador siempre, incluso al salir antes.
    let resultado = (|| {
        let mut descripcion = [0u8; 1024];
        if !consultar_propiedad(dispositivo, StorageDeviceProperty, &mut descripcion) {
            return None;
        }
        let cabecera = unsafe {
            std::ptr::read_unaligned(descripcion.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR>())
        };
        let partes: Vec<String> = [
            cadena_en(&descripcion, cabecera.VendorIdOffset),
            cadena_en(&descripcion, cabecera.ProductIdOffset),
            cadena_en(&descripcion, cabecera.ProductRevisionOffset),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
        let modelo = partes.join(" ");
        let mut tipo = "No disponible".to_owned();
        let mut penalizacion = [0u8; 32];
        if consultar_propiedad(
            dispositivo,
            StorageDeviceSeekPenaltyProperty,
            &mut penalizacion,
        ) && penalizacion.len() >= size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>()
        {
            let descriptor = unsafe {
                std::ptr::read_unaligned(
                    penalizacion
                        .as_ptr()
                        .cast::<DEVICE_SEEK_PENALTY_DESCRIPTOR>(),
                )
            };
            tipo = if descriptor.IncursSeekPenalty {
                "HDD mecánico"
            } else {
                "SSD / sin partes móviles"
            }
            .into();
        }
        // Un disco virtual o de red puede no informar de temperatura ni salud:
        // en ese caso se deja `None` y la interfaz muestra "No disponible".
        Some(DiscoFisico {
            indice,
            modelo,
            interfaz: nombre_interfaz(cabecera.BusType).into(),
            tipo,
            bytes: leer_tamano(dispositivo),
            temperatura_c: leer_temperatura(dispositivo),
            salud: leer_salud(dispositivo),
        })
    })();
    unsafe { windows_sys::Win32::Foundation::CloseHandle(dispositivo) };
    resultado
}

/// Discos físicos vistos por Windows. Se consultan como máximo 16 unidades.
pub fn discos_fisicos() -> Vec<DiscoFisico> {
    (0..16).filter_map(consultar_disco).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn adaptadores_del_registro_tienen_nombre() {
        for g in graficos() {
            assert!(!g.nombre.trim().is_empty());
            assert!(!g.controlador.trim().is_empty());
        }
    }

    #[test]
    fn nombres_de_interfaz_conocidos() {
        assert_eq!(nombre_interfaz(17), "NVMe");
        assert_eq!(nombre_interfaz(11), "SATA");
        assert_eq!(nombre_interfaz(0), "No disponible");
    }

    #[test]
    fn disco_fisico_sin_modelo_tiene_nombre_alternativo() {
        let d = DiscoFisico {
            indice: 3,
            ..Default::default()
        };
        assert_eq!(d.nombre(), "Disco físico 3");
    }
}
