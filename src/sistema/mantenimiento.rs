use std::{
    fs,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
        process::CommandExt,
    },
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Storage::FileSystem::*,
    System::{
        ProcessStatus::{K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        RemoteDesktop::ProcessIdToSessionId,
        Threading::*,
    },
};

#[derive(Clone)]
pub struct Archivo {
    pub ruta: PathBuf,
    pub bytes: u64,
    pub fecha: u64,
    pub creacion: u64,
    pub elegido: bool,
}

pub fn raiz() -> Option<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Temp");
    if !local.is_absolute()
        || fs::symlink_metadata(&local).ok()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    {
        return None;
    }
    fs::canonicalize(local).ok()
}

impl Archivo {
    pub fn categoria(&self) -> usize {
        match self
            .ruta
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "tmp" | "temp" | "cache" => 1,
            "log" | "etl" | "dmp" => 2,
            _ => 3,
        }
    }

    // Validamos el archivo abierto en exclusiva y eliminamos usando ese mismo identificador.
    fn eliminar(&self, base: &std::path::Path) -> bool {
        if !self.elegido || !self.ruta.starts_with(base) {
            return false;
        }
        let Ok(f) = fs::OpenOptions::new()
            .access_mode(DELETE | FILE_READ_ATTRIBUTES)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&self.ruta)
        else {
            return false;
        };
        let Ok(m) = f.metadata() else {
            return false;
        };
        if !m.is_file()
            || m.file_attributes()
                & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_READONLY)
                != 0
            || m.len() != self.bytes
            || m.last_write_time() != self.fecha
            || m.creation_time() != self.creacion
        {
            return false;
        }
        unsafe {
            let h = f.as_raw_handle();
            let mut info = BY_HANDLE_FILE_INFORMATION::default();
            if GetFileInformationByHandle(h, &mut info) == 0 || info.nNumberOfLinks != 1 {
                return false;
            }
            let mut ruta = vec![0u16; 32768];
            let n = GetFinalPathNameByHandleW(h, ruta.as_mut_ptr(), ruta.len() as u32, 0) as usize;
            if n == 0 || n >= ruta.len() {
                return false;
            }
            use std::os::windows::ffi::OsStringExt;
            let real = PathBuf::from(std::ffi::OsString::from_wide(&ruta[..n]));
            if real != self.ruta || !real.starts_with(base) {
                return false;
            }
            let borrar = FILE_DISPOSITION_INFO { DeleteFile: true };
            SetFileInformationByHandle(
                h,
                FileDispositionInfo,
                (&borrar as *const FILE_DISPOSITION_INFO).cast(),
                std::mem::size_of_val(&borrar) as u32,
            ) != 0
        }
    }
}

#[derive(Default)]
pub struct Tareas {
    pub pagina: usize,
    pub categoria: usize,
    pub buscar: String,
    pub confirmar: bool,
    pub borrando: Option<Receiver<String>>,
    pub informe: String,
    pub red: Option<Receiver<String>>,
    pub diagnostico: String,
    pub sensores: Vec<String>,
    pub consulta: Option<Receiver<Vec<String>>>,
    pub hora: Option<Instant>,
    pub objetivo: Option<(u32, u64)>,
    pub memoria: String,
    pub temas: Vec<usize>,
    pub respuesta: String,
}

fn ejecutar<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx
}

fn recibir<T: Default>(canal: &mut Option<Receiver<T>>) -> Option<T> {
    let resultado = match canal.as_ref()?.try_recv() {
        Ok(v) => v,
        Err(mpsc::TryRecvError::Empty) => return None,
        Err(_) => T::default(),
    };
    *canal = None;
    Some(resultado)
}

impl Tareas {
    pub fn limpiar(&mut self, lista: Vec<Archivo>) {
        if self.borrando.is_some() {
            return;
        }
        self.confirmar = false;
        self.borrando = Some(ejecutar(move || {
            let Some(base) = raiz() else {
                return "No se pudo verificar la carpeta temporal".into();
            };
            let mut cantidad = 0;
            let mut bytes = 0;
            for archivo in &lista {
                if archivo.eliminar(&base) {
                    cantidad += 1;
                    bytes += archivo.bytes;
                }
            }
            format!(
                "{cantidad} eliminados · {:.2} MB de archivos · {} omitidos por cambios, permisos o uso",
                bytes as f64 / 1e6,
                lista.len() - cantidad
            )
        }));
    }
    pub fn actualizar(&mut self, termico: bool) -> bool {
        if let Some(v) = recibir(&mut self.red) {
            self.diagnostico = v;
        }
        if let Some(v) = recibir(&mut self.consulta) {
            self.sensores = v;
            self.hora = Some(Instant::now());
        }
        if termico
            && self.consulta.is_none()
            && self.hora.is_none_or(|t| t.elapsed().as_secs() >= 15)
        {
            self.consulta = Some(ejecutar(temperaturas));
        }
        if let Some(v) = recibir(&mut self.borrando) {
            self.informe = v;
            return true;
        }
        false
    }
    pub fn conexion(&mut self, limpiar: bool) {
        if self.red.is_some() {
            return;
        }
        self.red = Some(ejecutar(move || {
            let antes = probar_conexion();
            if !limpiar {
                return antes;
            }
            let Some(ruta) = std::env::var_os("SystemRoot") else {
                return "No se localizó Windows".into();
            };
            let ok = std::process::Command::new(PathBuf::from(ruta).join("System32/ipconfig.exe"))
                .arg("/flushdns")
                .creation_flags(0x08000000)
                .output()
                .is_ok_and(|o| o.status.success());
            if !ok {
                return format!(
                    "No se pudo vaciar la caché. Revisa los permisos.\nPrueba · {antes}"
                );
            }
            format!(
                "Caché DNS vaciada por Windows\nAntes · {antes}\nDespués · {}",
                probar_conexion()
            )
        }));
    }
}

fn probar_conexion() -> String {
    use std::net::{TcpStream, ToSocketAddrs};
    let t = Instant::now();
    let Ok(direcciones) = ("www.microsoft.com", 443).to_socket_addrs() else {
        return "No se pudo resolver www.microsoft.com. Revisa tu conexión y el DNS.".into();
    };
    let dns = t.elapsed().as_millis();
    for dir in direcciones.take(4) {
        let t = Instant::now();
        if TcpStream::connect_timeout(&dir, std::time::Duration::from_secs(2)).is_ok() {
            return format!(
                "Resolución local {dns} ms · Conexión TCP a Microsoft {} ms",
                t.elapsed().as_millis()
            );
        }
    }
    format!("Resolución {dns} ms · No se logró conectar al puerto 443 de Microsoft")
}

fn temperaturas() -> Vec<String> {
    let Some(raiz) = std::env::var_os("SystemRoot") else {
        return vec![];
    };
    let script = r#"[Console]::OutputEncoding=[Text.Encoding]::UTF8
$ErrorActionPreference='SilentlyContinue'
foreach($ns in 'LibreHardwareMonitor','OpenHardwareMonitor'){
 $datos=Get-CimInstance -Namespace "root\$ns" -ClassName Sensor -Filter "SensorType='Temperature'" -OperationTimeoutSec 3
 if($datos){foreach($d in $datos){if($d.Value -gt 0 -and $d.Value -lt 150){"$($d.Name) · $([math]::Round($d.Value,1)) °C"}};break}
}
Get-CimInstance -Namespace root/wmi -ClassName MSAcpi_ThermalZoneTemperature -OperationTimeoutSec 3 | ForEach-Object {$t=$_.CurrentTemperature/10-273.15;if($t -gt 0 -and $t -lt 150){"Zona ACPI $($_.InstanceName) · $([math]::Round($t,1)) °C"}}
Get-CimInstance -ClassName Win32_PerfFormattedData_Counters_ThermalZoneInformation -OperationTimeoutSec 3 | ForEach-Object {$t=$_.Temperature-273.15;if($t -gt 0 -and $t -lt 150){"Zona térmica $($_.Name) · $([math]::Round($t,1)) °C"}}
Get-PhysicalDisk | ForEach-Object {$n=$_.FriendlyName;$t=($_ | Get-StorageReliabilityCounter).Temperature;if($t -gt 0 -and $t -lt 150){"Disco $n · $t °C"}}"#;
    std::process::Command::new(
        PathBuf::from(raiz).join("System32/WindowsPowerShell/v1.0/powershell.exe"),
    )
    .creation_flags(0x08000000)
    .args(["-NoProfile", "-NonInteractive", "-Command", script])
    .output()
    .map(|r| {
        String::from_utf8_lossy(&r.stdout)
            .lines()
            .filter(|v| v.ends_with("°C"))
            .take(64)
            .map(str::to_owned)
            .collect()
    })
    .unwrap_or_default()
}

// El recorte libera páginas residentes. Windows puede volver a cargarlas al instante.
pub fn misma_sesion(pid: u32) -> bool {
    unsafe {
        let (mut sesion, mut mia) = (0, 0);
        if pid == std::process::id()
            || pid <= 4
            || ProcessIdToSessionId(pid, &mut sesion) == 0
            || ProcessIdToSessionId(std::process::id(), &mut mia) == 0
            || sesion == 0
            || sesion != mia
        {
            return false;
        }
        true
    }
}

// Se toman ambas lecturas con el mismo identificador abierto para evitar comparar procesos distintos.
pub fn recortar(pid: u32, inicio: u64) -> Option<(u64, Option<u64>)> {
    if !misma_sesion(pid) {
        return None;
    }
    unsafe {
        let h = OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA | PROCESS_VM_READ,
            0,
            pid,
        );
        if h.is_null() {
            return None;
        }
        let mut critico = 1;
        let mut t = [FILETIME::default(); 4];
        let ok = IsProcessCritical(h, &mut critico) != 0
            && critico == 0
            && GetProcessTimes(h, &mut t[0], &mut t[1], &mut t[2], &mut t[3]) != 0
            && (((t[0].dwHighDateTime as u64) << 32) | t[0].dwLowDateTime as u64) / 10_000_000
                == inicio + 11_644_473_600;
        let medir = || {
            let mut datos = PROCESS_MEMORY_COUNTERS::default();
            let tam = std::mem::size_of_val(&datos) as u32;
            datos.cb = tam;
            (K32GetProcessMemoryInfo(h, &mut datos, tam) != 0)
                .then_some(datos.WorkingSetSize as u64)
        };
        let resultado = if ok {
            medir().and_then(|antes| (K32EmptyWorkingSet(h) != 0).then(|| (antes, medir())))
        } else {
            None
        };
        CloseHandle(h);
        resultado
    }
}
