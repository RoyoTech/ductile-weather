//! Persistencia exclusiva en `%APPDATA%\ductile-weather\config.json`.
//!
//! La carga es tolerante: si el archivo no existe se usan los valores por
//! defecto sin ruido; si esta danado se avisa y se restablece. La escritura es
//! atomica (`.tmp` + `rename`) y nunca toca ninguna otra ruta.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::weather::{City, TemperatureUnit};

/// Carpeta de datos dentro de `%APPDATA%`.
pub const APP_DIR: &str = "ductile-weather";
/// Nombre del archivo de configuracion.
pub const CONFIG_FILE: &str = "config.json";

/// Configuracion persistida: solo ciudad, siempre visible y unidad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub city: City,
    pub always_on_top: bool,
    pub unit: TemperatureUnit,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            city: City::default(),
            always_on_top: true,
            unit: TemperatureUnit::Celsius,
        }
    }
}

impl AppConfig {
    /// Corrige valores imposibles sin descartar el resto de la configuracion.
    pub fn sanitized(mut self) -> Self {
        let fallback = City::default();
        if !self.city.latitude.is_finite() || !(-90.0..=90.0).contains(&self.city.latitude) {
            self.city.latitude = fallback.latitude;
        }
        if !self.city.longitude.is_finite() || !(-180.0..=180.0).contains(&self.city.longitude) {
            self.city.longitude = fallback.longitude;
        }
        if self.city.name.trim().is_empty() {
            self.city.name = fallback.name;
        }
        self.city.name = self.city.name.trim().chars().take(80).collect();
        self.city.country = self.city.country.trim().chars().take(80).collect();
        self
    }
}

/// Ruta de la configuracion derivada unicamente de `APPDATA`.
pub fn config_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    if appdata.is_empty() {
        return None;
    }
    let mut path = PathBuf::from(appdata);
    path.push(APP_DIR);
    path.push(CONFIG_FILE);
    Some(path)
}

/// Indica si ya existe un fichero de configuracion en disco.
pub fn exists() -> bool {
    config_path().is_some_and(|path| path.exists())
}

/// Lee la configuracion y devuelve un aviso opcional para la interfaz.
pub fn load() -> (AppConfig, Option<String>) {
    let Some(path) = config_path() else {
        return (
            AppConfig::default(),
            Some("No se encontró la carpeta APPDATA: se usan los valores por defecto.".to_owned()),
        );
    };
    match fs::read_to_string(&path) {
        Ok(text) => match parse(&text) {
            Ok(config) => (config, None),
            Err(error) => (
                AppConfig::default(),
                Some(format!(
                    "La configuración estaba dañada y se restableció: {error}"
                )),
            ),
        },
        Err(error) if error.kind() == ErrorKind::NotFound => (AppConfig::default(), None),
        Err(error) => (
            AppConfig::default(),
            Some(format!("No se pudo leer la configuración: {error}")),
        ),
    }
}

/// Parsea JSON aplicando los valores por defecto y la saneacion.
pub fn parse(text: &str) -> Result<AppConfig, serde_json::Error> {
    let config: AppConfig = serde_json::from_str(text)?;
    Ok(config.sanitized())
}

/// Serializa la configuracion con formato legible.
pub fn to_json(config: &AppConfig) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(config)
}

/// Guarda la configuracion de forma atomica en `%APPDATA%`.
pub fn save(config: &AppConfig) -> Result<(), String> {
    let Some(path) = config_path() else {
        return Err("No se pudo guardar: la carpeta APPDATA no está disponible.".to_owned());
    };
    let json = to_json(config)
        .map_err(|error| format!("No se pudo serializar la configuración: {error}"))?;
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)
            .map_err(|error| format!("No se pudo crear la carpeta de configuración: {error}"))?;
    }
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, json.as_bytes())
        .map_err(|error| format!("No se pudo escribir la configuración: {error}"))?;
    match fs::rename(&temporary, &path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            Err(format!("No se pudo guardar la configuración: {error}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_santiago() {
        let config = AppConfig::default();
        assert_eq!(config.city.name, "Santiago");
        assert_eq!(config.city.country, "Chile");
        assert!((config.city.latitude - (-33.4489)).abs() < f64::EPSILON);
        assert!((config.city.longitude - (-70.6693)).abs() < f64::EPSILON);
        assert!(config.always_on_top);
        assert_eq!(config.unit, TemperatureUnit::Celsius);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let config = parse(r#"{"always_on_top": false}"#).expect("json valido");
        assert_eq!(config.city.name, "Santiago");
        assert!(!config.always_on_top);
        assert_eq!(config.unit, TemperatureUnit::Celsius);

        let broken = parse("{}").expect("objeto vacio valido");
        assert_eq!(broken, AppConfig::default());

        let invalid = parse(r#"{"city":{"latitude":999.0,"longitude":-70.0}}"#)
            .expect("coordenadas se sanean");
        assert!((invalid.city.latitude - (-33.4489)).abs() < f64::EPSILON);

        assert!(parse("no es json").is_err());
    }

    #[test]
    fn json_roundtrip() {
        let config = AppConfig {
            city: City {
                name: "Madrid".to_owned(),
                country: "Espana".to_owned(),
                latitude: 40.4168,
                longitude: -3.7038,
            },
            always_on_top: false,
            unit: TemperatureUnit::Fahrenheit,
        };
        let json = to_json(&config).expect("serializa");
        assert!(json.contains("\"unit\": \"fahrenheit\""));
        assert!(json.contains("\"always_on_top\": false"));
        assert!(json.contains("\"name\": \"Madrid\""));
        let parsed = parse(&json).expect("parsea");
        assert_eq!(parsed, config);
    }
}
