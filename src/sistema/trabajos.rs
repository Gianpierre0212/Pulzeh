//! Cola acotada de trabajos en segundo plano.
//!
//! Las operaciones costosas (limpieza, impulso de RAM, diagnóstico de red,
//! inventario de hardware) se ejecutan en un número fijo de trabajadores en
//! lugar de crear un hilo nuevo por operación. La interfaz evita duplicar
//! trabajos del mismo tipo, por lo que la cola no crece sin control.
use std::sync::{
    Arc, Mutex, OnceLock,
    mpsc::{self, Receiver, SyncSender},
};

type Trabajo = Box<dyn FnOnce() + Send + 'static>;

const TRABAJADORES: usize = 3;

fn cola() -> &'static SyncSender<Trabajo> {
    static COLA: OnceLock<SyncSender<Trabajo>> = OnceLock::new();
    COLA.get_or_init(|| {
        let (enviar, recibir) = mpsc::sync_channel::<Trabajo>(48);
        let recibir = Arc::new(Mutex::new(recibir));
        for indice in 0..TRABAJADORES {
            let recibir = Arc::clone(&recibir);
            let _ = std::thread::Builder::new()
                .name(format!("pulzeh-trabajo-{indice}"))
                .spawn(move || {
                    loop {
                        let trabajo = {
                            let Ok(cola) = recibir.lock() else {
                                break;
                            };
                            cola.recv()
                        };
                        match trabajo {
                            Ok(trabajo) => trabajo(),
                            Err(_) => break,
                        }
                    }
                });
        }
        enviar
    })
}

/// Programa `f` en la cola compartida y devuelve el canal de resultado.
pub fn ejecutar<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (enviar, recibir) = mpsc::channel();
    let trabajo = Box::new(move || {
        let _ = enviar.send(f());
    });
    if cola().try_send(trabajo).is_err() {
        // Solo ocurriría si todos los trabajadores terminaron; el canal queda
        // desconectado y quien espera el resultado lo trata como interrupción.
        let (enviar, recibir) = mpsc::channel();
        drop(enviar);
        return recibir;
    }
    recibir
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::time::Duration;

    #[test]
    fn ejecuta_y_devuelve_el_resultado() {
        let rx = ejecutar(|| 6 * 7);
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), 42);
    }

    #[test]
    fn reparte_varios_trabajos() {
        let canales: Vec<_> = (0..10).map(|n| ejecutar(move || n * 2)).collect();
        for (n, rx) in canales.into_iter().enumerate() {
            assert_eq!(
                rx.recv_timeout(Duration::from_secs(2)).unwrap(),
                n as i32 * 2
            );
        }
    }
}
