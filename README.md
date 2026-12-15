# Ductile Weather

Widget meteorológico de escritorio para Windows, escrito en Rust y publicado como
ejecutable portable en GitHub Releases. Muestra un pronóstico real de siete días de
Open‑Meteo en una tarjeta flotante de 380×560, sin ventanas decoradas, sin
instalador, sin cuenta y sin clave de API.

![Ventana principal de Ductile Weather](docs/screenshots/main.png)

## Qué es

- Un **único ejecutable** (`ductile-weather.exe`) que se abre con doble clic: no
  necesita instalador, ni permisos de administrador, ni runtime adicional.
- Una tarjeta flotante **siempre visible** por defecto, con esquinas redondeadas y
  una paleta pastel sobre tinta nocturna.
- Datos **reales** de [Open‑Meteo](https://open-meteo.com/): temperatura actual,
  sensación térmica, condición, y siete días con mínima, máxima y barra de rango.
- Interfaz completamente en español.

## Capturas

| Pronóstico de 7 días | Buscador de ciudades |
| --- | --- |
| ![Pronóstico](docs/screenshots/main.png) | ![Buscador](docs/screenshots/search.png) |

## Descarga

1. Entra en la sección **Releases** del repositorio.
2. Descarga `ductile-weather-<versión>-windows-x64.zip`.
3. Descomprime el zip en cualquier carpeta y ejecuta `ductile-weather.exe`.

El zip contiene el ejecutable, este README y la licencia. No hay instalador, no se
crean accesos directos y no se escribe nada fuera de la carpeta de configuración
descrita más abajo.

## Uso

### Mover el widget

Arrastra desde la cabecera (la zona del nombre de la ciudad). La ventana no tiene
decoraciones del sistema: se mueve y se cierra con los controles del propio widget.

### Siempre visible

El icono de chincheta alterna entre «siempre encima» y «nivel normal». El estado se
guarda y se restaura en el siguiente arranque.

### Cambiar de ciudad

Pulsa la lupa del pie para abrir el buscador dentro de la misma tarjeta:

- Escribe al menos **dos letras**; la búsqueda se lanza automáticamente tras una
  pausa de 350 ms, o de inmediato al pulsar **Intro**.
- Se muestran hasta **8 resultados** con ciudad, país y región administrativa.
- Al elegir un resultado se guarda la ciudad y se descarga su pronóstico.
- **Escape** cierra el buscador sin cambiar de ciudad.

Ejemplo: buscar `Madrid` y seleccionar `Madrid — España, Comunidad Autónoma de Madrid`.

### Unidades

El botón del pie alterna entre **°C** y **°F**. La conversión se hace en local sobre
los valores en Celsius: no se repite la petición de red. La preferencia se guarda.

### Refresco

- El pronóstico se actualiza **automáticamente cada 10 minutos**.
- El icono de refresco fuerza una actualización inmediata.
- El texto «Actualizado hace X min» se recalcula cada minuto.
- Si la descarga falla, **nunca se borra el último pronóstico válido**: aparece un
  aviso con el botón **Reintentar** y los datos anteriores siguen a la vista. Si el
  fallo ocurre al arrancar, se muestra una tarjeta de error con el mismo botón.

### Atajos y detalles

- `Intro`: buscar de inmediato (con dos o más caracteres).
- `Escape`: cerrar el buscador.
- Rueda del ratón: desplazar el contenido del pronóstico.

## Privacidad

- **Sin telemetría**, sin analítica, sin cuentas y sin claves de API.
- Las únicas conexiones de red son las peticiones a los dos endpoints públicos de
  Open‑Meteo (`api.open-meteo.com` y `geocoding-api.open-meteo.com`), siempre por
  HTTPS con verificación de certificados.
- El único dato persistente es el archivo de configuración:

  ```
  %APPDATA%\ductile-weather\config.json
  ```

  ```json
  {
    "city": {
      "name": "Santiago",
      "country": "Chile",
      "latitude": -33.4489,
      "longitude": -70.6693
    },
    "always_on_top": true,
    "unit": "celsius"
  }
  ```

- No se guardan la posición ni el tamaño de la ventana, ni historiales, ni
  identificadores de usuario. Si borras ese archivo, la aplicación vuelve a
  Santiago de Chile en el siguiente arranque.
- La escritura es atómica (`config.json.tmp` y renombrado) para no dejar archivos
  truncados si el proceso se interrumpe.

## Compilar desde el código

Requisitos: Windows 10/11, [Rust](https://rustup.rs/) estable con el toolchain
`x86_64-pc-windows-msvc` y el componente `clippy`.

```bash
cargo build                 # compilación de desarrollo
cargo build --release --locked
```

El ejecutable queda en `target\debug\ductile-weather.exe` o
`target\release\ductile-weather.exe`. En release se compila con
`windows_subsystem = "windows"`, así que no aparece ninguna consola.

### Verificación

El mismo chequeo que ejecuta la integración continua:

```bat
scripts\verify.cmd
```

o, equivalente a mano:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Los tests son completamente offline: no abren sockets ni leen `APPDATA`. Usan
fixtures reales guardadas en `tests/fixtures/`.

### Publicar una versión

El flujo de trabajo de GitHub Actions se dispara al crear una etiqueta `v*`:

```bash
git tag v0.1.0
git push origin v0.1.0
```

El trabajo compila con `cargo build --release --locked`, empaqueta el ejecutable, el
README y la licencia en un zip y lo publica como asset del release.

## Estructura del proyecto

```
src/main.rs      arranque, ventana y tema
src/app.rs       estado, layout, eventos y temporizadores
src/api.rs       cliente Open-Meteo, parseo y hilo de red
src/weather.rs   dominio: ciudad, pronóstico, fechas, WMO y formato
src/config.rs    configuración en %APPDATA%
src/theme.rs     paleta, tipografía Inter y helpers de pintado
src/icons.rs     iconos vectoriales (sin emoji ni fuentes de iconos)
```

Dependencias: `eframe` 0.38 (interfaz y OpenGL), `ureq` 3.6 (HTTP bloqueante con
rustls), `serde` y `serde_json` (configuración y JSON de la API). No hay runtime
asíncrono. Las versiones están fijadas y `Cargo.lock` se versiona para que el
release sea reproducible con `--locked`.

## Licencia

Código publicado bajo licencia **MIT**. Consulta [LICENSE](LICENSE).

## Atribución

- **Datos meteorológicos:** [Open‑Meteo](https://open-meteo.com/), datos bajo
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). La aplicación no está
  afiliada ni patrocinada por Open‑Meteo.
- **Geocodificación:** API de geocodificación de Open‑Meteo (también Open‑Meteo,
  CC BY 4.0).
- **Tipografía:** [Inter](https://rsms.me/inter/) de Rasmus Andersson, distribuida
  bajo la [SIL Open Font License 1.1](assets/fonts/OFL.txt). Los archivos
  `Inter-Light.ttf`, `Inter-Regular.ttf`, `Inter-Medium.ttf` e
  `Inter-SemiBold.ttf` se empaquetan con el binario.
- **Iconos:** dibujados con las primitivas de `egui::Painter`; no se usan emojis,
  fuentes de iconos ni imágenes externas.
