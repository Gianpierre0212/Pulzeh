//! Perfiles de optimización opcionales de PULZEH.
//!
//! Los perfiles solo ajustan el comportamiento de la propia aplicación
//! (frecuencia de muestreo y animaciones). No modifican servicios, registro,
//! energía global ni la configuración de red de Windows.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Perfil {
    #[default]
    Equilibrado,
    Juegos,
    Trabajo,
    AhorroBateria,
    Personalizado,
}

impl Perfil {
    pub const TODOS: [Self; 5] = [
        Self::Equilibrado,
        Self::Juegos,
        Self::Trabajo,
        Self::AhorroBateria,
        Self::Personalizado,
    ];

    pub fn desde_indice(indice: u8) -> Self {
        Self::TODOS
            .get(indice as usize)
            .copied()
            .unwrap_or_default()
    }

    // CPU, RAM, red, disco, energía, inicio, sensores. Ningún ajuste se aplica al elegir el perfil.
    pub fn acciones(self) -> [bool; 7] {
        match self {
            Self::Juegos => [true, true, true, false, true, false, true],
            Self::Trabajo => [true, true, false, true, false, true, false],
            Self::AhorroBateria => [true, false, false, false, true, true, true],
            Self::Equilibrado => [true, true, true, true, false, true, false],
            Self::Personalizado => [false; 7],
        }
    }
    pub fn indice(self) -> u8 {
        Self::TODOS
            .iter()
            .position(|p| *p == self)
            .map_or(0, |i| i as u8)
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Equilibrado => "Equilibrado",
            Self::Juegos => "Juegos",
            Self::Trabajo => "Trabajo y desarrollo",
            Self::AhorroBateria => "Ahorro de batería",
            Self::Personalizado => "Personalizado",
        }
    }

    pub fn descripcion(self) -> &'static str {
        match self {
            Self::Equilibrado => {
                "Monitorización normal cada segundo (o cada 3 s si activas Ahorro), animaciones activas y recomendaciones generales. No cambia nada en Windows."
            }
            Self::Juegos => {
                "Prioriza red, carga, energía y sensores en Optimizar. Pausa la animación para reservar recursos. No cambia prioridades, servicios ni el plan de energía."
            }
            Self::Trabajo => {
                "Prioriza memoria, CPU, espacio e inicio. Evita sugerir ajustes de red o energía durante el trabajo. No modifica otras aplicaciones ni servicios."
            }
            Self::AhorroBateria => {
                "Fuerza el muestreo cada 3 segundos y pausa la animación de Inicio para consumir menos batería. No cambia el plan de energía."
            }
            Self::Personalizado => {
                "Usa los ajustes manuales de frecuencia y animación elegidos en Preferencias."
            }
        }
    }

    /// Intervalo de monitorización en segundos que aplica el perfil.
    ///
    /// El modo Ahorro de batería del perfil fuerza 3 s; en el resto de
    /// perfiles el ajuste manual `ahorro_manual` también se respeta.
    pub fn intervalo_segundos(self, ahorro_manual: bool) -> u64 {
        match self {
            Self::AhorroBateria => 3,
            _ if ahorro_manual => 3,
            _ => 1,
        }
    }

    /// Indica si el perfil pausa la animación decorativa de Inicio.
    pub fn pausa_animacion(self, ahorro_manual: bool) -> bool {
        match self {
            Self::AhorroBateria | Self::Juegos => true,
            _ => ahorro_manual,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn perfiles_tienen_indice_reversible_y_limites() {
        for perfil in Perfil::TODOS {
            assert_eq!(Perfil::desde_indice(perfil.indice()), perfil);
            assert!(!perfil.nombre().is_empty());
            assert!(!perfil.descripcion().is_empty());
        }
        assert_eq!(Perfil::desde_indice(250), Perfil::Equilibrado);
    }

    #[test]
    fn perfiles_de_ahorro_reducen_muestreo() {
        assert_eq!(Perfil::Equilibrado.intervalo_segundos(false), 1);
        assert_eq!(Perfil::Equilibrado.intervalo_segundos(true), 3);
        assert!(Perfil::Equilibrado.pausa_animacion(true));
        assert_eq!(Perfil::AhorroBateria.intervalo_segundos(false), 3);
        assert!(Perfil::AhorroBateria.pausa_animacion(false));
        assert_eq!(Perfil::Personalizado.intervalo_segundos(true), 3);
        assert_eq!(Perfil::Personalizado.intervalo_segundos(false), 1);
        assert!(Perfil::Juegos.pausa_animacion(true));
        assert!(Perfil::Juegos.pausa_animacion(false));
        assert_eq!(Perfil::Juegos.intervalo_segundos(false), 1);
    }
}
