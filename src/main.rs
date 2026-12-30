#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod aplicacion;
#[cfg(debug_assertions)]
mod galeria;
mod interfaz;
mod modelos;
mod sistema;

mod lienzo;
mod ventana;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let resultado = ventana::ejecutar();
    sistema::motores::trafico::finalizar();
    resultado
}
