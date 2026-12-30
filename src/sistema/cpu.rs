//! Uso global sin abrir contadores por núcleo hasta que se consultan.
use windows_sys::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};
#[derive(Clone, Copy)]
pub struct Tiempos {
    inactivo: u64,
    total: u64,
}
impl Tiempos {
    pub fn leer() -> Option<Self> {
        let mut t = [FILETIME::default(); 3];
        // SAFETY: los tres destinos son locales diferentes, vivos durante la llamada.
        if unsafe { GetSystemTimes(&mut t[0], &mut t[1], &mut t[2]) } == 0 {
            return None;
        }
        let [inactivo, kernel, usuario] =
            t.map(|x| u64::from(x.dwHighDateTime) << 32 | u64::from(x.dwLowDateTime));
        Some(Self {
            inactivo,
            total: kernel.checked_add(usuario)?,
        })
    }
    pub fn uso(self, fin: Self) -> Option<f32> {
        let total = fin.total.checked_sub(self.total)?;
        let ocupado = total.checked_sub(fin.inactivo.checked_sub(self.inactivo)?)?;
        (total > 0).then(|| (100. * ocupado as f64 / total as f64) as f32)
    }
}
#[test]
fn evita_reinicios_y_duplicados() {
    let inicio = Tiempos {
        inactivo: 50,
        total: 100,
    };
    assert_eq!(inicio.uso(inicio), None);
    assert_eq!(
        inicio.uso(Tiempos {
            inactivo: 125,
            total: 200
        }),
        Some(25.)
    );
    assert_eq!(
        inicio.uso(Tiempos {
            inactivo: 125,
            total: 124
        }),
        None
    );
}
