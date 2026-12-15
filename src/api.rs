//! Cliente de Open-Meteo (sin API key), DTOs de serde y canal hacia el hilo de red.
//!
//! Todas las peticiones son bloqueantes y ocurren en un unico hilo auxiliar
//! (`ductile-net`), que despierta a egui con `request_repaint` al entregar cada
//! respuesta. Los parsers son funciones puras y se prueban con fixtures locales.

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use serde::Deserialize;

use crate::egui;
use crate::weather::{City, CurrentWeather, DailyForecast, Forecast, GeoPlace, SimpleDate};

/// Endpoint de pronostico.
pub const FORECAST_ENDPOINT: &str = "https://api.open-meteo.com/v1/forecast";
/// Endpoint de geocoding.
pub const GEOCODING_ENDPOINT: &str = "https://geocoding-api.open-meteo.com/v1/search";
/// Timeout global de cualquier peticion HTTP.
pub const HTTP_TIMEOUT: Duration = Duration::from_secs(12);
/// Numero de resultados solicitados al geocoding.
pub const GEOCODING_COUNT: usize = 8;
/// Idioma solicitado al geocoding.
pub const GEOCODING_LANGUAGE: &str = "es";
/// Dias maximos aceptados en el pronostico.
pub const MAX_FORECAST_DAYS: usize = 7;

/// Tipo de fallo, suficiente para elegir el mensaje mostrado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiErrorKind {
    Timeout,
    Network,
    HttpStatus(u16),
    Decode,
    InvalidResponse,
}

/// Fallo de red o de formato con mensaje ya redactado en espanol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub kind: ApiErrorKind,
    pub message: String,
}

impl ApiError {
    fn new(kind: ApiErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    fn decode() -> Self {
        Self::new(
            ApiErrorKind::Decode,
            "El servicio devolvió datos que no se pudieron leer.",
        )
    }

    fn invalid() -> Self {
        Self::new(
            ApiErrorKind::InvalidResponse,
            "El servicio devolvió un pronóstico incompleto.",
        )
    }
}

/// URL exacta del pronostico para unas coordenadas.
pub fn forecast_url(latitude: f64, longitude: f64) -> String {
    format!(
        "{FORECAST_ENDPOINT}?latitude={latitude:.6}&longitude={longitude:.6}\
         &current=temperature_2m,apparent_temperature,weather_code,is_day\
         &daily=weather_code,temperature_2m_max,temperature_2m_min\
         &timezone=auto&forecast_days={MAX_FORECAST_DAYS}"
    )
}

/// URL exacta del geocoding para una consulta ya escapada.
pub fn geocoding_url(query: &str) -> String {
    format!(
        "{GEOCODING_ENDPOINT}?name={}&count={GEOCODING_COUNT}&language={GEOCODING_LANGUAGE}&format=json",
        url_encode(query)
    )
}

/// Percent-encoding UTF-8 dejando intactos `A-Z a-z 0-9 - _ . ~`.
pub fn url_encode(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        let plain = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if plain {
            encoded.push(*byte as char);
        } else {
            encoded.push('%');
            encoded.push_str(&format!("{byte:02X}"));
        }
    }
    encoded
}

/// Peticion enviada al hilo de red.
#[derive(Debug, Clone, PartialEq)]
pub enum NetRequest {
    Forecast {
        request_id: u64,
        latitude: f64,
        longitude: f64,
    },
    Geocode {
        request_id: u64,
        query: String,
    },
}

/// Respuesta que el hilo de red devuelve a la interfaz.
#[derive(Debug)]
pub enum NetResponse {
    Forecast {
        request_id: u64,
        result: Result<Forecast, ApiError>,
    },
    Geocode {
        request_id: u64,
        result: Result<Vec<GeoPlace>, ApiError>,
    },
}

/// Crea el agente con timeout global y arranca el hilo `ductile-net`.
pub fn spawn_worker(ctx: egui::Context) -> (Sender<NetRequest>, Receiver<NetResponse>) {
    let (request_tx, request_rx) = mpsc::channel::<NetRequest>();
    let (response_tx, response_rx) = mpsc::channel::<NetResponse>();

    std::thread::Builder::new()
        .name("ductile-net".to_owned())
        .spawn(move || {
            let agent = ureq::Agent::new_with_config(
                ureq::config::Config::builder()
                    .timeout_global(Some(HTTP_TIMEOUT))
                    .build(),
            );
            while let Ok(request) = request_rx.recv() {
                let response = match request {
                    NetRequest::Forecast {
                        request_id,
                        latitude,
                        longitude,
                    } => {
                        let city = City {
                            name: String::new(),
                            country: String::new(),
                            latitude,
                            longitude,
                        };
                        NetResponse::Forecast {
                            request_id,
                            result: fetch_forecast(&agent, &city),
                        }
                    }
                    NetRequest::Geocode { request_id, query } => NetResponse::Geocode {
                        request_id,
                        result: fetch_geocoding(&agent, &query),
                    },
                };
                if response_tx.send(response).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        })
        .expect("no se pudo iniciar el hilo de red");

    (request_tx, response_rx)
}

/// Descarga y parsea el pronostico de una ciudad.
pub fn fetch_forecast(agent: &ureq::Agent, city: &City) -> Result<Forecast, ApiError> {
    let url = forecast_url(city.latitude, city.longitude);
    let body = get_text(agent, &url)?;
    parse_forecast(&body)
}

/// Descarga y parsea los resultados de geocoding.
pub fn fetch_geocoding(agent: &ureq::Agent, query: &str) -> Result<Vec<GeoPlace>, ApiError> {
    let url = geocoding_url(query);
    let body = get_text(agent, &url)?;
    parse_geocoding(&body)
}

fn get_text(agent: &ureq::Agent, url: &str) -> Result<String, ApiError> {
    let mut response = agent
        .get(url)
        .header("Accept", "application/json")
        .call()
        .map_err(map_transport_error)?;
    response.body_mut().read_to_string().map_err(|error| {
        if matches!(error, ureq::Error::Timeout(_)) {
            timeout_error()
        } else {
            ApiError::new(
                ApiErrorKind::Network,
                "No se pudo conectar con Open-Meteo. Revisa tu conexión.",
            )
        }
    })
}

fn timeout_error() -> ApiError {
    ApiError::new(ApiErrorKind::Timeout, "La solicitud tardó demasiado.")
}

fn map_transport_error(error: ureq::Error) -> ApiError {
    match error {
        ureq::Error::StatusCode(status) => match status {
            429 => ApiError::new(
                ApiErrorKind::HttpStatus(status),
                "Demasiadas solicitudes a Open-Meteo. Espera un momento e inténtalo de nuevo.",
            ),
            500..=599 => ApiError::new(
                ApiErrorKind::HttpStatus(status),
                "El servicio meteorológico no está disponible.",
            ),
            _ => ApiError::new(
                ApiErrorKind::HttpStatus(status),
                format!("Open-Meteo respondió con un error {status}."),
            ),
        },
        ureq::Error::Timeout(_) => timeout_error(),
        _ => ApiError::new(
            ApiErrorKind::Network,
            "No se pudo conectar con Open-Meteo. Revisa tu conexión.",
        ),
    }
}

#[derive(Debug, Deserialize)]
struct ForecastDto {
    #[serde(default)]
    timezone: String,
    current: CurrentDto,
    daily: DailyDto,
}

#[derive(Debug, Deserialize)]
struct CurrentDto {
    temperature_2m: f64,
    apparent_temperature: f64,
    weather_code: u8,
    is_day: u8,
}

#[derive(Debug, Deserialize)]
struct DailyDto {
    time: Vec<String>,
    weather_code: Vec<u8>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
}

/// Convierte el JSON de Open-Meteo en el dominio, validando longitudes y fechas.
pub fn parse_forecast(body: &str) -> Result<Forecast, ApiError> {
    let dto: ForecastDto = serde_json::from_str(body).map_err(|_| ApiError::decode())?;
    let count = dto.daily.time.len();
    if count == 0
        || dto.daily.weather_code.len() != count
        || dto.daily.temperature_2m_max.len() != count
        || dto.daily.temperature_2m_min.len() != count
    {
        return Err(ApiError::invalid());
    }
    if !dto.current.temperature_2m.is_finite() || !dto.current.apparent_temperature.is_finite() {
        return Err(ApiError::invalid());
    }

    let mut daily = Vec::with_capacity(count.min(MAX_FORECAST_DAYS));
    for (index, date_text) in dto.daily.time.iter().take(MAX_FORECAST_DAYS).enumerate() {
        let date = SimpleDate::parse(date_text).ok_or_else(ApiError::invalid)?;
        let maximum = dto.daily.temperature_2m_max[index];
        let minimum = dto.daily.temperature_2m_min[index];
        if !maximum.is_finite() || !minimum.is_finite() {
            return Err(ApiError::invalid());
        }
        daily.push(DailyForecast {
            date,
            code: dto.daily.weather_code[index],
            temp_min_c: minimum,
            temp_max_c: maximum,
        });
    }

    Ok(Forecast {
        timezone: dto.timezone,
        current: CurrentWeather {
            temperature_c: dto.current.temperature_2m,
            apparent_c: dto.current.apparent_temperature,
            code: dto.current.weather_code,
            is_day: dto.current.is_day != 0,
        },
        daily,
    })
}

#[derive(Debug, Deserialize)]
struct GeocodingDto {
    #[serde(default)]
    results: Vec<GeocodeResultDto>,
}

#[derive(Debug, Deserialize)]
struct GeocodeResultDto {
    #[serde(default)]
    name: String,
    #[serde(default)]
    country: Option<String>,
    #[serde(default)]
    country_code: Option<String>,
    #[serde(default)]
    admin1: Option<String>,
    latitude: f64,
    longitude: f64,
}

/// Convierte el JSON de geocoding descartando resultados inservibles.
pub fn parse_geocoding(body: &str) -> Result<Vec<GeoPlace>, ApiError> {
    let dto: GeocodingDto = serde_json::from_str(body).map_err(|_| ApiError::decode())?;
    let mut places = Vec::new();
    for item in dto.results {
        let name = item.name.trim();
        if name.is_empty()
            || !item.latitude.is_finite()
            || !item.longitude.is_finite()
            || !(-90.0..=90.0).contains(&item.latitude)
            || !(-180.0..=180.0).contains(&item.longitude)
        {
            continue;
        }
        let country = item
            .country
            .filter(|value| !value.trim().is_empty())
            .or_else(|| item.country_code.filter(|value| !value.trim().is_empty()))
            .unwrap_or_default();
        let admin1 = item.admin1.filter(|value| !value.trim().is_empty());
        places.push(GeoPlace {
            name: name.to_owned(),
            country,
            admin1,
            latitude: item.latitude,
            longitude: item.longitude,
        });
        if places.len() >= GEOCODING_COUNT {
            break;
        }
    }
    Ok(places)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORECAST_FIXTURE: &str = include_str!("../tests/fixtures/forecast_santiago.json");
    const GEOCODING_FIXTURE: &str = include_str!("../tests/fixtures/geocoding_santiago.json");

    #[test]
    fn forecast_fixture_seven_days() {
        let forecast = parse_forecast(FORECAST_FIXTURE).expect("fixture valido");
        assert_eq!(forecast.daily.len(), 7);
        assert_eq!(forecast.timezone, "America/Santiago");
        assert!(forecast.current.temperature_c.is_finite());
        assert!(forecast.current.apparent_c.is_finite());
        for day in &forecast.daily {
            assert!(day.temp_max_c >= day.temp_min_c);
            assert!(SimpleDate::parse(&format!(
                "{:04}-{:02}-{:02}",
                day.date.year, day.date.month, day.date.day
            ))
            .is_some());
        }
        let first = forecast.daily[0].date;
        assert_eq!(forecast.daily[6].date.year, first.year);
        assert!(forecast.daily[6].date.day != first.day);
    }

    #[test]
    fn forecast_rejects_mismatched_arrays() {
        let mismatched = r#"{
            "timezone": "UTC",
            "current": {"temperature_2m": 10.0, "apparent_temperature": 9.0, "weather_code": 0, "is_day": 1},
            "daily": {"time": ["2026-12-15", "2026-12-16"], "weather_code": [0], "temperature_2m_max": [12.0, 13.0], "temperature_2m_min": [4.0, 5.0]}
        }"#;
        let error = parse_forecast(mismatched).expect_err("longitudes distintas");
        assert_eq!(error.kind, ApiErrorKind::InvalidResponse);

        let empty = r#"{
            "current": {"temperature_2m": 10.0, "apparent_temperature": 9.0, "weather_code": 0, "is_day": 1},
            "daily": {"time": [], "weather_code": [], "temperature_2m_max": [], "temperature_2m_min": []}
        }"#;
        assert_eq!(
            parse_forecast(empty).expect_err("sin dias").kind,
            ApiErrorKind::InvalidResponse
        );

        let bad_date = r#"{
            "current": {"temperature_2m": 10.0, "apparent_temperature": 9.0, "weather_code": 0, "is_day": 1},
            "daily": {"time": ["2026-02-30"], "weather_code": [0], "temperature_2m_max": [12.0], "temperature_2m_min": [4.0]}
        }"#;
        assert_eq!(
            parse_forecast(bad_date).expect_err("fecha invalida").kind,
            ApiErrorKind::InvalidResponse
        );

        assert_eq!(
            parse_forecast("{}").expect_err("json incompleto").kind,
            ApiErrorKind::Decode
        );
    }

    #[test]
    fn geocoding_fixture_maps_country_admin1() {
        let places = parse_geocoding(GEOCODING_FIXTURE).expect("fixture valido");
        assert!(!places.is_empty());
        assert!(places.len() <= GEOCODING_COUNT);
        let first = &places[0];
        assert_eq!(first.name, "Santiago de Chile");
        assert_eq!(first.country, "Chile");
        assert!(first.admin1.is_some());
        assert!(first.latitude < 0.0);
        assert!(first.longitude < 0.0);
    }

    #[test]
    fn geocoding_empty_results() {
        let places = parse_geocoding(r#"{"generationtime_ms": 0.2}"#).expect("sin results");
        assert!(places.is_empty());

        let filtered = r#"{"results": [
            {"name": "", "latitude": 1.0, "longitude": 2.0},
            {"name": "Fuera", "latitude": 120.0, "longitude": 2.0},
            {"name": "Ok", "latitude": 10.5, "longitude": -20.5, "country_code": "CO"}
        ]}"#;
        let places = parse_geocoding(filtered).expect("filtra invalidos");
        assert_eq!(places.len(), 1);
        assert_eq!(places[0].country, "CO");
        assert_eq!(places[0].admin1, None);

        assert_eq!(
            parse_geocoding("nada").expect_err("json invalido").kind,
            ApiErrorKind::Decode
        );
    }

    #[test]
    fn url_encoding_and_urls() {
        assert_eq!(url_encode("Santiago"), "Santiago");
        assert_eq!(url_encode("Sao Paulo"), "Sao%20Paulo");
        assert_eq!(url_encode("S\u{00e3}o Paulo"), "S%C3%A3o%20Paulo");
        assert_eq!(url_encode("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(url_encode("A&b=c"), "A%26b%3Dc");

        let forecast = forecast_url(-33.4489, -70.6693);
        assert_eq!(
            forecast,
            "https://api.open-meteo.com/v1/forecast?latitude=-33.448900&longitude=-70.669300\
             &current=temperature_2m,apparent_temperature,weather_code,is_day\
             &daily=weather_code,temperature_2m_max,temperature_2m_min\
             &timezone=auto&forecast_days=7"
        );
        assert!(forecast.contains("forecast_days=7"));

        let geocoding = geocoding_url("S\u{00e3}o Paulo");
        assert_eq!(
            geocoding,
            "https://geocoding-api.open-meteo.com/v1/search?name=S%C3%A3o%20Paulo&count=8&language=es&format=json"
        );
    }
}
