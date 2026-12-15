# Auditoría AC-1..AC-13 — Ductile Weather

Auditoría independiente del árbol de `main` contra los criterios de aceptación de la
Issue #1. Método: lectura completa de `src/`, `Cargo.toml`, `Cargo.lock`, `.gitignore`,
`.github/workflows/`, `README.md` y `docs/`; ejecución de `cargo fmt --all -- --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets` y
`cargo build --locked`; y ejecución del binario real para comprobar arrastre de la
cabecera, botones de la cabecera y capturas.

Los datos de las capturas son reales (Open-Meteo, Santiago de Chile).

## Defectos encontrados y corregidos

| # | Ubicación (antes) | AC | Defecto | Corrección |
|---|---|---|---|---|
| 1 | `src/weather.rs:293`, `src/app.rs:584` y `src/app.rs:606` | AC-2 | La temperatura actual y la sensación térmica se pintaban redondeadas al entero (`format!("{value:.0}°")`), pero AC-2 pide la temperatura actual en °C **con un decimal**. | Nueva `format_temperature_precise` (`{value:.1}°`, normaliza `-0`) usada por el héroe y por «Sensación de». Las mínimas/máximas de las filas diarias conservan el entero. Test: `weather::tests::precise_temperature_formatting_keeps_one_decimal`. |
| 2 | `src/app.rs:316` | AC-7 | La cabecera se sensaba con `Sense::drag()`; AC-7 especifica `Sense::click_and_drag` sobre la cabecera. | `Sense::click_and_drag()`. Verificado en el binario: arrastrar la cabecera mueve la ventana (810,350 → 850,380) y los botones de chincheta y cerrar siguen recibiendo clics (la chincheta alternó y persistió `always_on_top` en `%APPDATA%\ductile-weather\config.json`). |

Las dos capturas (`docs/screenshots/main.png`, `docs/screenshots/search.png`) se
regeneraron desde el binario ya corregido.

## Hallazgos revisados y descartados (no son defectos)

| Ubicación | Motivo del descarte |
|---|---|
| `src/api.rs:170` `.expect("no se pudo iniciar el hilo de red")` | Solo falla si el SO no puede crear el hilo (agotamiento de recursos del sistema). No depende de red, disco ni de datos de la API, que son los caminos que cubre el criterio. |
| `src/weather.rs:151` `OFFSETS[(self.month - 1) as usize]` (tabla en `:145`) | `SimpleDate` solo se construye a través de `new`/`parse`, que validan `1..=12`; el índice no puede salirse con datos de la API ni de la configuración. |
| `src/config.rs:41-58` `sanitized` corrige latitud, longitud y nombre por separado | Solo actúa sobre un `config.json` corrupto editado a mano; el resultado sigue siendo una ciudad usable y el resto de valores se conserva. |
| `src/icons.rs:237` `points.last().copied().unwrap_or(center)` | `unwrap_or` con valor por defecto; no puede entrar en pánico. |
| `README.md` ejemplo `Madrid — España, Comunidad Autónoma de Madrid` | Comprobado contra el geocoding real (`name=Madrid`, `country=España`, `admin1=Comunidad Autónoma de Madrid`): el buscador pinta exactamente ese nombre y ese subtítulo. |
| `.gitignore` | No ignora `*.png` (las capturas de `docs/screenshots/` se versionan) e ignora `/target`, `/dist`, `*.exe`, `*.zip`. Correcto para AC-13. |
| `Cargo.toml` / `Cargo.lock` | Únicas dependencias `eframe`, `ureq`, `serde` y `serde_json`, con versiones `=`; el lock está coherente (`cargo build --locked` en verde). Sin cambios. |
| `%APPDATA%\ductile-weather\config.json` | Ruta exacta, escritura atómica (`config.json.tmp` + `rename`) y lectura tolerante a JSON corrupto. Sin cambios. |

## Tabla AC → evidencia

| AC | Estado | Evidencia |
|---|---|---|
| AC-1 | Cumple | `src/main.rs:7` (`windows_subsystem = "windows"` en release), `src/main.rs:30-57` (`ViewportBuilder`, `NativeOptions` y `run_native`); un solo crate binario, sin instalador ni elevación. |
| AC-2 | Cumple (corregido) | `src/weather.rs:294` `format_temperature_precise`; héroe en `src/app.rs:588` y sensación en `src/app.rs:610`. Ver captura `main.png` («18.9°» / «Sensación de 20.3°»). |
| AC-3 | Cumple | `src/weather.rs:245` `condition_es` (28 códigos WMO en español) e `src/weather.rs:280` `weather_icon`; `src/icons.rs:80` `paint_weather_icon` dibuja sol, nube+sol, nube, niebla, lluvia, nieve y tormenta con `egui::Painter`. Sin emoji ni fuentes de iconos. |
| AC-4 | Cumple | `forecast_days=7` en `src/api.rs:74`; parseo en `src/api.rs:260`; filas con día localizado (`src/weather.rs:310` `day_label` → Hoy/Lun/Mar/Mié/Jue/Vie/Sáb/Dom), icono, mínima y máxima en `src/app.rs:640-697`. |
| AC-5 | Cumple | Ciudad por defecto Santiago de Chile (`src/weather.rs:23-34`); buscador contra geocoding (`src/api.rs:81`, `src/app.rs:414-502`), hasta 8 resultados con ciudad, país y región (`src/weather.rs:91` `subtitle`), selección persistida (`src/app.rs:307` `select_city` + `src/config.rs:113` `save`). |
| AC-6 | Cumple | Datos reales de Open-Meteo (`src/api.rs:16`, `:129`); refresco automático de 600 s (`src/app.rs:23`, `:229-272`); refresco manual (`src/app.rs:378`); texto «Actualizado hace X min» (`src/weather.rs:319`, `src/app.rs:389-394`). |
| AC-7 | Cumple (corregido) | Ventana sin decoraciones, transparente, no redimensionable y con nivel de ventana persistido (`src/main.rs:35-38`, `src/config.rs`); cabecera arrastrable con `Sense::click_and_drag` + `ViewportCommand::StartDrag` (`src/app.rs:315-323`); cierre (`src/app.rs:327`); chincheta persistida (`src/app.rs:275-284`); `ScrollArea::vertical` (`src/app.rs:793`); esquinas redondeadas (`src/theme.rs:213`). |
| AC-8 | Cumple | Paleta exacta en `src/theme.rs:19-33`, Inter embebida (`src/theme.rs:87-127`), temperatura 68 px con tracking negativo (`src/theme.rs:36-38`), halo (`src/theme.rs:241`), tarjetas y separadores suaves. |
| AC-9 | Cumple | No hay `request_repaint()` incondicional en la UI: solo `request_repaint_after` (`src/app.rs:271`, `:444`) y el despertar del hilo de red al entregar cada respuesta (`src/api.rs:167`). |
| AC-10 | Cumple | `ApiError`/`ApiErrorKind` con mensajes en español y timeout global de 12 s (`src/api.rs:20`, `:30-70`, `:129-146` y `:189-232`); una respuesta errónea conserva `data`/`fetched_at` (`src/app.rs:75-91`); aviso con «Reintentar» sobre el último dato válido (`src/app.rs:523-546`) y tarjeta de error con reintento si no hay datos (`src/app.rs:504-521`). |
| AC-11 | Cumple | `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test --all-targets`: 24 tests, todos offline (fixtures en `tests/fixtures/`), cubriendo WMO→condición/icono, formato de temperatura, fechas, parseo de forecast y de geocoding, configuración y transiciones de estado. |
| AC-12 | Cumple | `README.md` en español con qué es, capturas reales (`docs/screenshots/`), descarga desde Releases, uso, privacidad, compilación desde fuente, licencia MIT y atribución. Capturas regeneradas en esta auditoría. |
| AC-13 | Cumple | `git ls-files` sin `target/` ni binarios; `.gitignore` con `/target`, `/dist`, `*.exe`, `*.zip`, `*.tmp`, `*.pdb`, `*.log` y sin `*.png`; sin secretos. |

## Verificación ejecutada en esta auditoría

```console
$ cargo fmt --all -- --check
(exit 0, sin diferencias)

$ cargo clippy --all-targets -- -D warnings
    Checking ductile-weather v0.1.0
    Finished `dev` profile [unoptimized + debuginfo] target(s)
(exit 0)

$ cargo test --all-targets
running 24 tests
...
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
(exit 0)

$ cargo build --locked
(exit 0: el lockfile está en fase con Cargo.toml)
```
