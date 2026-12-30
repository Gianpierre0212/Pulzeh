//! Reglas de decisión sobre las lecturas locales. Las operaciones de Windows
//! vuelven a comprobar identidad y permisos en el momento de aplicarse.
pub mod almacen;
pub mod arranque;
pub mod catalogo;
pub mod conexion;
pub mod informe;
pub mod inspeccion;
pub mod revision;
pub mod trafico;

pub fn candidato_cpu(
    minimizada: bool,
    inicio: u64,
    cpu: f32,
    sin_entrada_salida: bool,
    ahora: u64,
) -> bool {
    minimizada
        && inicio > 0
        && ahora.saturating_sub(inicio) >= 180
        && cpu.is_finite()
        && cpu >= 5.
        && sin_entrada_salida
}

#[test]
fn exige_reposo_de_disco_y_antiguedad() {
    assert!(candidato_cpu(true, 10, 5., true, 190));
    assert!(!candidato_cpu(true, 10, 5., true, 189));
    assert!(!candidato_cpu(true, 10, 5., false, 190));
    assert!(!candidato_cpu(false, 10, 5., true, 190));
    assert!(!candidato_cpu(true, 10, f32::NAN, true, 190));
    assert!(!candidato_cpu(true, 500, 5., true, 190));
}
