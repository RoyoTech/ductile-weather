//! Dominio meteorologico independiente de la interfaz grafica.
//!
//! Aqui viven los tipos de datos, la tabla WMO completa, el calendario local
//! (con validacion de bisiestos y algoritmo de Sakamoto) y las funciones de
//! formato en espanol. Nada de este modulo conoce egui ni la red.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::icons::WeatherIcon;

/// Ciudad seleccionada y persistida en la configuracion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct City {
    pub name: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
}

impl Default for City {
    fn default() -> Self {
        Self {
            name: "Santiago".to_owned(),
            country: "Chile".to_owned(),
            latitude: -33.4489,
            longitude: -70.6693,
        }
    }
}

impl City {
    /// Etiqueta de cabecera: "Santiago, Chile" o solo el nombre si no hay pais.
    pub fn display_name(&self) -> String {
        let name = self.name.trim();
        let country = self.country.trim();
        if country.is_empty() {
            if name.is_empty() {
                "Ubicación desconocida".to_owned()
            } else {
                name.to_owned()
            }
        } else if name.is_empty() {
            country.to_owned()
        } else {
            format!("{name}, {country}")
        }
    }
}

/// Pronostico completo de una ciudad: actual + hasta siete dias.
#[derive(Debug, Clone, PartialEq)]
pub struct Forecast {
    pub timezone: String,
    pub current: CurrentWeather,
    pub daily: Vec<DailyForecast>,
}

/// Condiciones observadas en este momento.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurrentWeather {
    pub temperature_c: f64,
    pub apparent_c: f64,
    pub code: u8,
    pub is_day: bool,
}

/// Un dia del pronostico.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DailyForecast {
    pub date: SimpleDate,
    pub code: u8,
    pub temp_min_c: f64,
    pub temp_max_c: f64,
}

/// Resultado del geocoding que puede convertirse en ciudad.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoPlace {
    pub name: String,
    pub country: String,
    pub admin1: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
}

impl GeoPlace {
    /// Texto secundario de un resultado: pais y, si existe, region administrativa.
    pub fn subtitle(&self) -> String {
        match (&self.admin1, self.country.is_empty()) {
            (Some(admin1), false) => format!("{}, {admin1}", self.country),
            (Some(admin1), true) => admin1.clone(),
            (None, false) => self.country.clone(),
            (None, true) => String::new(),
        }
    }

    /// Convierte el resultado en la ciudad persistible.
    pub fn to_city(&self) -> City {
        City {
            name: self.name.clone(),
            country: self.country.clone(),
            latitude: self.latitude,
            longitude: self.longitude,
        }
    }
}

/// Fecha sin zona horaria ni dependencias externas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SimpleDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl SimpleDate {
    /// Construye la fecha validando meses, dias por mes y bisiestos.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1..=12).contains(&month) {
            return None;
        }
        if day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Parsea el formato "YYYY-MM-DD" que devuelve Open-Meteo.
    pub fn parse(input: &str) -> Option<Self> {
        let mut parts = input.trim().split('-');
        let year = parts.next()?.parse::<i32>().ok()?;
        let month = parts.next()?.parse::<u32>().ok()?;
        let day = parts.next()?.parse::<u32>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Self::new(year, month, day)
    }

    /// Dia de la semana mediante el algoritmo de Sakamoto.
    pub fn weekday(self) -> Weekday {
        const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let year = if self.month < 3 {
            self.year - 1
        } else {
            self.year
        };
        let offset = OFFSETS[(self.month - 1) as usize];
        let index =
            (year + year / 4 - year / 100 + year / 400 + offset + self.day as i32).rem_euclid(7);
        match index {
            0 => Weekday::Sunday,
            1 => Weekday::Monday,
            2 => Weekday::Tuesday,
            3 => Weekday::Wednesday,
            4 => Weekday::Thursday,
            5 => Weekday::Friday,
            _ => Weekday::Saturday,
        }
    }
}

/// Devuelve cuantos dias tiene un mes concreto.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Regla gregoriana de los anos bisiestos.
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Dias de la semana con su abreviatura espanola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// Abreviatura de tres letras usada en la lista de siete dias.
    pub fn short_es(self) -> &'static str {
        match self {
            Self::Monday => "Lun",
            Self::Tuesday => "Mar",
            Self::Wednesday => "Mié",
            Self::Thursday => "Jue",
            Self::Friday => "Vie",
            Self::Saturday => "Sáb",
            Self::Sunday => "Dom",
        }
    }
}

/// Unidad mostrada en la interfaz; el dato de red siempre es Celsius.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TemperatureUnit {
    #[default]
    Celsius,
    Fahrenheit,
}

impl TemperatureUnit {
    /// Alterna entre Celsius y Fahrenheit.
    pub fn toggle(self) -> Self {
        match self {
            Self::Celsius => Self::Fahrenheit,
            Self::Fahrenheit => Self::Celsius,
        }
    }

    /// Simbolo mostrado en el pie.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Celsius => "\u{00b0}C",
            Self::Fahrenheit => "\u{00b0}F",
        }
    }

    /// Conversion lineal local, sin nueva peticion de red.
    pub fn convert_from_celsius(self, celsius: f64) -> f64 {
        match self {
            Self::Celsius => celsius,
            Self::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        }
    }
}

/// Descripcion textual en espanol de cada codigo WMO.
pub fn condition_es(code: u8) -> &'static str {
    match code {
        0 => "Despejado",
        1 => "Mayormente despejado",
        2 => "Parcialmente nublado",
        3 => "Nublado",
        45 => "Niebla",
        48 => "Niebla con escarcha",
        51 => "Llovizna ligera",
        53 => "Llovizna",
        55 => "Llovizna intensa",
        56 => "Llovizna helada ligera",
        57 => "Llovizna helada",
        61 => "Lluvia ligera",
        63 => "Lluvia",
        65 => "Lluvia intensa",
        66 => "Lluvia helada ligera",
        67 => "Lluvia helada",
        71 => "Nieve ligera",
        73 => "Nieve",
        75 => "Nieve intensa",
        77 => "Granos de nieve",
        80 => "Chubascos ligeros",
        81 => "Chubascos",
        82 => "Chubascos intensos",
        85 => "Chubascos de nieve ligeros",
        86 => "Chubascos de nieve",
        95 => "Tormenta",
        96 => "Tormenta con granizo",
        99 => "Tormenta con granizo intenso",
        _ => "Condición desconocida",
    }
}

/// Icono vectorial asociado a cada codigo WMO.
pub fn weather_icon(code: u8) -> WeatherIcon {
    match code {
        0 => WeatherIcon::Sun,
        1 | 2 => WeatherIcon::PartlyCloudy,
        3 => WeatherIcon::Cloud,
        45 | 48 => WeatherIcon::Fog,
        51..=67 | 80..=82 => WeatherIcon::Rain,
        71..=77 | 85 | 86 => WeatherIcon::Snow,
        95..=99 => WeatherIcon::Thunderstorm,
        _ => WeatherIcon::Cloud,
    }
}

/// Temperatura observada con un decimal y sin "-0" (requisito de AC-2).
///
/// La interfaz esta en espanol: el separador decimal es la coma.
pub fn format_temperature_precise(celsius: f64, unit: TemperatureUnit) -> String {
    let value = unit.convert_from_celsius(celsius);
    let rounded = (value * 10.0).round() / 10.0;
    let normalized = if rounded == 0.0 { 0.0 } else { rounded };
    format!("{normalized:.1}\u{00b0}").replace('.', ",")
}

/// Temperatura redondeada sin decimales y sin "-0" para barras y filas.
pub fn format_temperature(celsius: f64, unit: TemperatureUnit) -> String {
    let value = unit.convert_from_celsius(celsius);
    let rounded = value.round();
    let normalized = if rounded == 0.0 { 0.0 } else { rounded };
    format!("{normalized:.0}\u{00b0}")
}

/// Etiqueta del dia: el primero es "Hoy" y el resto usa la abreviatura.
pub fn day_label(index: usize, date: SimpleDate) -> String {
    if index == 0 {
        "Hoy".to_owned()
    } else {
        date.weekday().short_es().to_owned()
    }
}

/// Texto de la ultima actualizacion con granularidad de minutos y horas.
pub fn updated_label(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    if seconds < 60 {
        return "Actualizado ahora".to_owned();
    }
    let minutes = seconds / 60;
    if minutes == 1 {
        return "Actualizado hace 1 min".to_owned();
    }
    if minutes < 60 {
        return format!("Actualizado hace {minutes} min");
    }
    let hours = minutes / 60;
    if hours == 1 {
        "Actualizado hace 1 h".to_owned()
    } else {
        format!("Actualizado hace {hours} h")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wmo_condition_and_icon() {
        assert_eq!(condition_es(0), "Despejado");
        assert_eq!(condition_es(3), "Nublado");
        assert_eq!(condition_es(45), "Niebla");
        assert_eq!(condition_es(48), "Niebla con escarcha");
        assert_eq!(condition_es(55), "Llovizna intensa");
        assert_eq!(condition_es(57), "Llovizna helada");
        assert_eq!(condition_es(65), "Lluvia intensa");
        assert_eq!(condition_es(67), "Lluvia helada");
        assert_eq!(condition_es(75), "Nieve intensa");
        assert_eq!(condition_es(77), "Granos de nieve");
        assert_eq!(condition_es(82), "Chubascos intensos");
        assert_eq!(condition_es(86), "Chubascos de nieve");
        assert_eq!(condition_es(96), "Tormenta con granizo");
        assert_eq!(condition_es(99), "Tormenta con granizo intenso");
        assert_eq!(condition_es(200), "Condición desconocida");

        assert_eq!(weather_icon(0), WeatherIcon::Sun);
        assert_eq!(weather_icon(1), WeatherIcon::PartlyCloudy);
        assert_eq!(weather_icon(2), WeatherIcon::PartlyCloudy);
        assert_eq!(weather_icon(3), WeatherIcon::Cloud);
        assert_eq!(weather_icon(45), WeatherIcon::Fog);
        assert_eq!(weather_icon(51), WeatherIcon::Rain);
        assert_eq!(weather_icon(67), WeatherIcon::Rain);
        assert_eq!(weather_icon(80), WeatherIcon::Rain);
        assert_eq!(weather_icon(82), WeatherIcon::Rain);
        assert_eq!(weather_icon(71), WeatherIcon::Snow);
        assert_eq!(weather_icon(85), WeatherIcon::Snow);
        assert_eq!(weather_icon(95), WeatherIcon::Thunderstorm);
        assert_eq!(weather_icon(99), WeatherIcon::Thunderstorm);
        assert_eq!(weather_icon(123), WeatherIcon::Cloud);
    }

    #[test]
    fn temperature_formatting() {
        assert_eq!(
            format_temperature(20.9, TemperatureUnit::Celsius),
            "21\u{00b0}"
        );
        assert_eq!(
            format_temperature(20.4, TemperatureUnit::Celsius),
            "20\u{00b0}"
        );
        assert_eq!(
            format_temperature(-0.4, TemperatureUnit::Celsius),
            "0\u{00b0}"
        );
        assert_eq!(
            format_temperature(-3.6, TemperatureUnit::Celsius),
            "-4\u{00b0}"
        );
        assert_eq!(
            format_temperature(0.0, TemperatureUnit::Fahrenheit),
            "32\u{00b0}"
        );
        assert_eq!(
            format_temperature(100.0, TemperatureUnit::Fahrenheit),
            "212\u{00b0}"
        );
        assert_eq!(
            format_temperature(-40.0, TemperatureUnit::Fahrenheit),
            "-40\u{00b0}"
        );
        assert_eq!(
            TemperatureUnit::Celsius.toggle(),
            TemperatureUnit::Fahrenheit
        );
        assert_eq!(
            TemperatureUnit::Fahrenheit.toggle(),
            TemperatureUnit::Celsius
        );
        assert_eq!(TemperatureUnit::Celsius.symbol(), "\u{00b0}C");
        assert_eq!(TemperatureUnit::default(), TemperatureUnit::Celsius);
    }

    #[test]
    fn precise_temperature_formatting_keeps_one_decimal() {
        assert_eq!(
            format_temperature_precise(21.34, TemperatureUnit::Celsius),
            "21,3\u{00b0}"
        );
        assert_eq!(
            format_temperature_precise(21.0, TemperatureUnit::Celsius),
            "21,0\u{00b0}"
        );
        assert_eq!(
            format_temperature_precise(20.94, TemperatureUnit::Celsius),
            "20,9\u{00b0}"
        );
        assert_eq!(
            format_temperature_precise(-0.04, TemperatureUnit::Celsius),
            "0,0\u{00b0}"
        );
        assert_eq!(
            format_temperature_precise(-3.64, TemperatureUnit::Celsius),
            "-3,6\u{00b0}"
        );
        assert_eq!(
            format_temperature_precise(20.0, TemperatureUnit::Fahrenheit),
            "68,0\u{00b0}"
        );
        assert_eq!(
            format_temperature_precise(-40.0, TemperatureUnit::Fahrenheit),
            "-40,0\u{00b0}"
        );
        // La lista diaria mantiene el entero: las dos funciones conviven.
        assert_eq!(
            format_temperature(21.34, TemperatureUnit::Celsius),
            "21\u{00b0}"
        );
    }

    #[test]
    fn simple_date_and_spanish_weekday() {
        let date = SimpleDate::parse("2026-12-15").expect("fecha valida");
        assert_eq!(
            date,
            SimpleDate {
                year: 2026,
                month: 12,
                day: 15
            }
        );
        assert_eq!(date.weekday(), Weekday::Tuesday);
        assert_eq!(date.weekday().short_es(), "Mar");

        let first = SimpleDate::parse("2026-12-14").expect("fecha valida");
        assert_eq!(day_label(0, first), "Hoy");
        assert_eq!(day_label(3, date), "Mar");
        assert!(SimpleDate::parse("2024-02-29").is_some());
        assert!(SimpleDate::parse("2023-02-29").is_none());
        assert!(SimpleDate::parse("2026-13-01").is_none());
        assert!(SimpleDate::parse("2026-04-31").is_none());
        assert!(SimpleDate::parse("2026-12-15-01").is_none());
        assert!(SimpleDate::parse("hola").is_none());
        assert_eq!(
            SimpleDate::parse("2026-01-01")
                .expect("valida")
                .weekday()
                .short_es(),
            "Jue"
        );
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
    }

    #[test]
    fn updated_label_text() {
        assert_eq!(updated_label(Duration::from_secs(0)), "Actualizado ahora");
        assert_eq!(updated_label(Duration::from_secs(59)), "Actualizado ahora");
        assert_eq!(
            updated_label(Duration::from_secs(60)),
            "Actualizado hace 1 min"
        );
        assert_eq!(
            updated_label(Duration::from_secs(119)),
            "Actualizado hace 1 min"
        );
        assert_eq!(
            updated_label(Duration::from_secs(120)),
            "Actualizado hace 2 min"
        );
        assert_eq!(
            updated_label(Duration::from_secs(3540)),
            "Actualizado hace 59 min"
        );
        assert_eq!(
            updated_label(Duration::from_secs(3600)),
            "Actualizado hace 1 h"
        );
        assert_eq!(
            updated_label(Duration::from_secs(7199)),
            "Actualizado hace 1 h"
        );
        assert_eq!(
            updated_label(Duration::from_secs(7200)),
            "Actualizado hace 2 h"
        );
    }

    #[test]
    fn city_and_place_labels() {
        let city = City::default();
        assert_eq!(city.name, "Santiago");
        assert_eq!(city.country, "Chile");
        assert_eq!(city.display_name(), "Santiago, Chile");

        let bare = City {
            country: String::new(),
            ..City::default()
        };
        assert_eq!(bare.display_name(), "Santiago");

        let place = GeoPlace {
            name: "Madrid".to_owned(),
            country: "Espana".to_owned(),
            admin1: Some("Comunidad de Madrid".to_owned()),
            latitude: 40.4168,
            longitude: -3.7038,
        };
        assert_eq!(place.subtitle(), "Espana, Comunidad de Madrid");
        assert_eq!(place.to_city().country, "Espana");
    }
}
