//! Interacción sintética dentro del contexto egui. Nunca se envía entrada a Windows.
use super::*;
use crate::modelos::Vista;
use crate::sistema::{
    asistente::Temporales,
    mantenimiento::{Archivo, Origen},
};
use egui::{Event, Key, Modifiers, Pos2};

struct Banco {
    ctx: egui::Context,
    app: AplicacionPulzeh,
    lienzo: crate::lienzo::Lienzo,
    textos: Vec<(String, Pos2)>,
    tiempo: f64,
}
impl Banco {
    fn nuevo() -> Self {
        let ctx = egui::Context::default();
        crate::interfaz::estilos::cargar_fuente_sistema(&ctx);
        let mut app = AplicacionPulzeh::nueva(&ctx);
        app.centro = modelos::Centro {
            limite: 85,
            ..Default::default()
        };
        app.vista_actual = Vista::Inicio;
        Self {
            ctx,
            app,
            lienzo: Default::default(),
            textos: vec![],
            tiempo: 0.,
        }
    }
    fn cuadro(&mut self, events: Vec<Event>, guardar: Option<&str>) {
        self.tiempo += 0.12;
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1200., 760.),
            )),
            time: Some(self.tiempo),
            events,
            ..Default::default()
        };
        let salida = self.ctx.run(raw, |ctx| self.app.actualizar(ctx));
        self.textos = salida
            .shapes
            .iter()
            .filter_map(|f| match &f.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5))
                }
                _ => None,
            })
            .collect();
        self.lienzo.actualizar(&salida.textures_delta);
        if let Some(nombre) = guardar {
            self.lienzo.dibujar(
                1200,
                760,
                salida.pixels_per_point,
                self.ctx.tessellate(salida.shapes, salida.pixels_per_point),
            );
            let im = self.lienzo.captura();
            let pixeles: Vec<u8> = im.pixels.iter().flat_map(|v| v.to_array()).collect();
            let dir = std::path::Path::new("target/estados-prueba");
            std::fs::create_dir_all(dir).unwrap();
            image::save_buffer(
                dir.join(format!("{nombre}.png")),
                &pixeles,
                1200,
                760,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
        self.lienzo.liberar(salida.textures_delta);
    }
    fn buscar(&self, texto: &str) -> Option<Pos2> {
        self.textos
            .iter()
            .rev()
            .find(|(t, _)| t.contains(texto))
            .map(|x| x.1)
    }
    fn pulsar(&mut self, texto: &str) {
        // Permite que la ventana se centre de nuevo si cambió su altura.
        for _ in 0..3 {
            self.cuadro(vec![], None);
        }
        let pos = self
            .buscar(texto)
            .unwrap_or_else(|| panic!("Falta el control {texto}"));
        assert!(pos.x > 0. && pos.y > 0. && pos.y < 760. && pos.x < 1200.);
        self.cuadro(vec![Event::PointerMoved(pos)], None);
        for pressed in [true, false] {
            self.cuadro(
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                }],
                None,
            );
        }
        self.cuadro(vec![], None);
    }
}
#[test]
fn rutas_y_atajos() {
    let mut b = Banco::nuevo();
    b.cuadro(vec![], None);
    for (key, vista) in [
        (Key::Num2, Vista::Dashboard),
        (Key::Num3, Vista::Hardware),
        (Key::Num4, Vista::Procesos),
        (Key::Num5, Vista::Espacio),
        (Key::Num6, Vista::Utilidades),
        (Key::Num7, Vista::Centro),
        (Key::Num8, Vista::Optimizar),
        (Key::Num9, Vista::Internet),
        (Key::Num1, Vista::Inicio),
    ] {
        for pressed in [true, false] {
            b.cuadro(
                vec![Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::ALT,
                }],
                None,
            );
        }
        assert!(b.app.vista_actual == vista, "Falló {key:?}");
    }
}
#[test]
fn dialogo_de_limpieza_sin_tocar_el_disco_del_usuario() {
    let mut b = Banco::nuevo();
    b.app.centro.asistente.herramienta = Some(3);
    b.app.centro.asistente.temporales = Some(Temporales::default());
    for _ in 0..3 {
        b.cuadro(vec![], None);
    }
    b.cuadro(vec![], Some("vacio"));
    assert!(b.buscar("0 archivos para revisar").is_some());
    assert!(b.buscar("Eliminar definitivamente").is_none());
    let t = b.app.centro.asistente.temporales.as_mut().unwrap();
    for grupo in [4, 5] {
        t.lista.push(Archivo {
            identidad: (0, 0, 0),
            origen: Origen::Temporal,
            ruta: format!("prueba-{grupo}.tmp").into(),
            bytes: 1024,
            fecha: 0,
            creacion: 0,
            elegido: false,
            grupo,
        });
    }
    t.archivos = 2;
    t.bytes = 2048;
    b.cuadro(vec![], None);
    b.pulsar("Recomendadas");
    b.cuadro(vec![], Some("seleccion"));
    let lista = &b.app.centro.asistente.temporales.as_ref().unwrap().lista;
    assert!(!lista[0].elegido && lista[1].elegido);
    assert!(b.buscar("Eliminar definitivamente").is_some());
    b.pulsar("Desmarcar todo");
    assert!(b.buscar("Eliminar definitivamente").is_none());
    assert!(b.app.centro.asistente.tareas.borrando.is_none());
    b.pulsar("Cerrar");
    assert!(b.app.centro.asistente.herramienta.is_none());
    b.app.centro.asistente.tareas.diagnostico =
        "Prueba interrumpida por falta de conectividad.".into();
    b.cuadro(vec![], Some("error"));
    b.pulsar("Descartar");
    assert!(b.app.centro.asistente.tareas.diagnostico.is_empty());
}

#[test]
#[ignore = "Abre una ventana auxiliar propia sin tomar el foco"]
fn prioridad_temporal_en_ventana_propia() {
    use crate::sistema::rendimiento::{Eficiencia, Prioridad};
    use std::{
        io::{Read, Write},
        os::windows::process::CommandExt,
        process::{Command, Stdio},
        time::Duration,
    };
    use windows_sys::Win32::{System::Threading::*, UI::WindowsAndMessaging::*};
    const MARCA: &str = "PULZEH_HIJO_VENTANA";
    if std::env::var_os(MARCA).is_some() {
        let clase: Vec<u16> = "STATIC".encode_utf16().chain(Some(0)).collect();
        let titulo: Vec<u16> = "PULZEH · Prueba local"
            .encode_utf16()
            .chain(Some(0))
            .collect();
        // SAFETY: clase predefinida de Windows y cadenas terminadas en cero.
        unsafe {
            let h = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                clase.as_ptr(),
                titulo.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                20,
                20,
                240,
                70,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!h.is_null());
            let mut orden = [0];
            while std::io::stdin().read_exact(&mut orden).is_ok() {
                match orden[0] {
                    1 => {
                        ShowWindow(h, SW_SHOWMINNOACTIVE);
                    }
                    2 => {
                        ShowWindow(h, SW_SHOWNOACTIVATE);
                    }
                    _ => break,
                }
            }
            DestroyWindow(h);
        }
        return;
    }
    let mut hijo = Command::new(std::env::current_exe().unwrap())
        .env(MARCA, "1")
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .args([
            "--exact",
            "aplicacion::pruebas::prioridad_temporal_en_ventana_propia",
            "--ignored",
        ])
        .spawn()
        .unwrap();
    let mut canal = hijo.stdin.take().unwrap();
    let pid = hijo.id();
    let ventana = |canal: &mut std::process::ChildStdin, modo: u8| {
        canal.write_all(&[modo]).unwrap();
        for _ in 0..80 {
            std::thread::sleep(Duration::from_millis(25));
            if sistema::mantenimiento::minimizadas().contains(&pid) == (modo == 1) {
                return;
            }
        }
        panic!("La ventana del auxiliar no llegó al estado {modo}");
    };
    ventana(&mut canal, 1);
    let mut sys = System::new();
    let id = sysinfo::Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::Some(&[id]),
        true,
        sysinfo::ProcessRefreshKind::nothing().with_memory(),
    );
    let inicio = sys.process(id).unwrap().start_time();
    use std::os::windows::io::AsRawHandle;
    // SAFETY: el objeto Child conserva el identificador hasta el final de la prueba.
    let prioridad = || unsafe { GetPriorityClass(hijo.as_raw_handle()) };
    assert_eq!(prioridad(), NORMAL_PRIORITY_CLASS);
    let mut centro = modelos::Centro::default();
    let mut muestra = Lectura::tomar(&System::new(), &sys);
    let reloj = Instant::now();
    centro.prioridad = Some(Prioridad::reducir(pid, inicio, "Auxiliar".into()).unwrap());
    assert_eq!(prioridad(), BELOW_NORMAL_PRIORITY_CLASS);
    muestra.minimizadas.insert(pid);
    centro.evaluar_muestra(&muestra, Instant::now());
    assert!(centro.prioridad.is_some());
    ventana(&mut canal, 2);
    muestra.minimizadas = sistema::mantenimiento::minimizadas();
    centro.evaluar_muestra(&muestra, Instant::now());
    assert!(centro.prioridad.is_none());
    assert_eq!(prioridad(), NORMAL_PRIORITY_CLASS);
    assert!(Prioridad::reducir(pid, inicio, "Auxiliar".into()).is_err());
    assert!(Eficiencia::minimizada(pid, inicio, "Auxiliar".into()).is_err());
    println!("Prioridad reducida y restaurada en {:?}", reloj.elapsed());
    ventana(&mut canal, 1);
    let reloj = Instant::now();
    centro.eficiencia = Some(Eficiencia::minimizada(pid, inicio, "Auxiliar".into()).unwrap());
    ventana(&mut canal, 2);
    muestra.minimizadas = sistema::mantenimiento::minimizadas();
    centro.evaluar_muestra(&muestra, Instant::now());
    assert!(centro.eficiencia.is_none());
    println!(
        "EcoQoS retirado al recuperar la ventana en {:?}",
        reloj.elapsed()
    );
    drop(canal);
    assert!(hijo.wait().unwrap().success());
}

#[test]
fn cancelar_prueba_dns_no_inicia_trafico() {
    let mut b = Banco::nuevo();
    b.app.vista_actual = Vista::Optimizar;
    b.pulsar("Probar conexión");
    assert!(b.buscar("Confirmar prueba").is_some());
    assert!(b.app.centro.asistente.tareas.red.is_none());
    b.pulsar("Cancelar");
    assert!(b.buscar("Confirmar prueba").is_none());
    assert!(b.app.centro.asistente.tareas.red.is_none());
    assert!(b.app.centro.asistente.tareas.diagnostico.is_empty());
}

#[test]
fn diagnostico_de_inicio_visible_sin_respaldo() {
    let mut b = Banco::nuevo();
    b.app.vista_actual = Vista::Utilidades;
    b.cuadro(vec![], None);
    b.pulsar("Aplicaciones de inicio");
    assert!(b.buscar("Consultar demoras").is_some());
}

#[test]
fn vistas_de_motores_sin_realizar_cambios() {
    let mut b = Banco::nuevo();
    b.app.vista_actual = Vista::Optimizar;
    for _ in 0..3 {
        b.cuadro(vec![], None);
    }
    b.cuadro(vec![], Some("acciones-33"));
    assert!(b.buscar("Comparar memoria").is_some());
    b.app.vista_actual = Vista::Espacio;
    b.pulsar("Revisión profunda");
    for _ in 0..3 {
        b.cuadro(vec![], None);
    }
    b.cuadro(vec![], Some("almacenamiento-33"));
    assert!(b.buscar("Contrastar carpetas").is_some());
    assert!(b.buscar("Medir Windows Update").is_some());
    assert!(b.app.centro.asistente.tareas.borrando.is_none());
    b.app.vista_actual = Vista::Internet;
    b.app.centro.seccion_internet = 2;
    b.cuadro(vec![], Some("red-33"));
    assert!(b.buscar("Medir TCP y UDP").is_some());
    assert!(b.app.centro.red_local.rx.is_none());
}
