# NeoReader

<p align="center">
  <img src="docs/assets/logo.svg" alt="NeoReader" width="600">
</p>

[![CI](https://github.com/alexis900/NeoReader/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alexis900/NeoReader/actions/workflows/ci.yml)

- **Estado:** NeoReader autónomo `0.12.0` + motor Rust `0.12.0`; sin KOReader
- **Objetivo:** aplicación Rust standalone para Kindle, sin complementos ni datos de KOReader
- **Alcance actual:** Home, Biblioteca, Lector y persistencia propios; motor TXT/HTML/EPUB con TOC, búsqueda, paginación y render E-Ink; sin NeoServer, backend ni sincronización

NeoReader es una aplicación de lectura autónoma para Kindle escrita en Rust.
No es compatible con KOReader: no usa `UIManager`, widgets Lua, ajustes,
sidecars, plugins ni el motor de KOReader. Toda la lectura la realiza
`neoreader-engine 0.12.0` y la interfaz se pinta directamente sobre un bitmap
de 8 bits y el framebuffer del dispositivo.

> El plugin `NeoReader.koplugin` que existió en las fases 0–1 se conserva como
> código histórico del repositorio, pero no forma parte de la arquitectura
> objetivo actual.

## Capturas

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/home.png" width="340" alt="Home"><br><sub><b>Home</b></sub></td>
    <td align="center"><img src="docs/screenshots/library.png" width="340" alt="Biblioteca"><br><sub><b>Biblioteca</b></sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/reader.png" width="340" alt="Lector"><br><sub><b>Lector</b></sub></td>
    <td align="center"><img src="docs/screenshots/quick-settings.png" width="340" alt="Ajustes rápidos"><br><sub><b>Ajustes rápidos</b></sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/wifi-networks.png" width="340" alt="Redes Wi-Fi"><br><sub><b>Redes Wi-Fi</b></sub></td>
    <td align="center"><img src="docs/screenshots/airplane-mode.png" width="340" alt="Modo avión"><br><sub><b>Modo avión</b></sub></td>
  </tr>
</table>

Capturas E-Ink de ejemplo en 1236 × 1648 generadas con NeoReader 0.12.0. Las
capturas históricas del plugin y ficheros PGM de verificación quedan en local
fuera de Git.

## Aplicación autónoma 0.12.0

- Crate `app/` (`neoreader-app 0.12.0`), binario estático `neoreader` ARMv7.
- Pantallas propias: **Home** (con **carrusel de libros y portadas**, batería e indicadores de **Wi-Fi/Modo avión** solo con icono, también visibles en el resto de pantallas con batería), **Biblioteca**, **Lector** (con **Índice/TOC**, **búsqueda**, **marcadores**, **subrayados**, **barra de progreso con salto por porcentaje** y ajustes de texto) y **Ajustes** (4 apartados grandes con subapartados, ajustes de texto y **refresco E-Ink Auto/Completo/Parcial**).
- **Rendimiento:** caché LRU de 8 páginas renderizadas, marcas incrementales de búsqueda/subrayado, escaneo rápido de metadatos EPUB y CLI `neoreader-engine bench`.
- **EPUB/HTML rico y tipografía:** imágenes PNG/JPEG, cursiva/negrita, citas y alineación; fuentes **Sans/Serif/Mono**, perfiles de lectura, justificación, sangría y espacio entre párrafos.
- **Biblioteca completa:** orden por título/autor/progreso/fecha, filtro en vivo con teclado, vista lista/rejilla y **portada real del EPUB** (EPUB3/EPUB2) con caché perezosa.
- **Ajustes rápidos en el lector:** panel de engranaje con **slider táctil de luz frontal** (tocar/arrastrar), modo noche, refresco E-Ink, perfil/tamaño de letra, Wi-Fi, **Modo avión**, SSH y suspensión.
- **Selección libre y notas:** subrayado por palabra/rango arrastrando sobre el texto, lista de **Notas**, editor de notas con teclado móvil, salto y eliminación.
- **Wi-Fi propio:** escaneo de redes, SSID/señal/estado, conexión de redes abiertas o guardadas, listado de **redes guardadas** aunque no estén en el escaneo, **Olvidar** perfiles guardados (`deleteProfile`) y pantalla de contraseña con teclado móvil integrada en Ajustes → Red → Wi-Fi.
- **i18n ES/EN** con catálogos JSON en `app/locale/` y cambio de idioma en Ajustes → Sistema.
- Biblioteca propia: escanea TXT, HTML/XHTML y EPUB sin usar KOReader.
- Datos propios en `/mnt/us/neoreader/data/`: progreso (`progress.tsv`),
  último libro (`last_read.txt`), ajustes (`settings.tsv`), marcadores
  (`bookmarks.tsv`) y subrayados (`highlights.tsv`).
- Framebuffer directo `/dev/fb0` (mxcfb MTK) y entrada táctil evdev; sin
  `fbink` ni módulos de KOReader.
- CLI de pruebas: `--snapshot`, `--open`, `--page`, `--tap`, `--list`, `--once`.
- Documentación: [docs/app.md](docs/app.md) y
  [ADR 0003](docs/decisions/0003-aplicacion-autonoma-rust.md).

## Motor de lectura Rust 0.12.0

- Crate `engine/` (`neoreader-engine 0.12.0`).
- Formatos: TXT, HTML/XHTML y EPUB sin DRM.
- Propio: parser TXT/HTML/EPUB/OPF/spine/NCX, extracción de portada EPUB,
  índice TOC, búsqueda
  insensible a mayúsculas, layout con imágenes/estilos/tipografía, paginación,
  composición de glifos en bitmap de 8 bits, primitivas de UI, resaltado de
  búsqueda/subrayados y salida PGM.
- Dependencias mínimas: `fontdue` (rasterizado TrueType), `zip` (ZIP/DEFLATE)
  e `image` (solo PNG/JPEG).
- CLI: `info`, `pages`, `toc`, `search`, `text`, `render`, `bench`.
- Verificado en Kindle (binario estático ARMv7) con el EPUB de ejemplo:
  3 entradas de índice, búsqueda, 14 bloques, 299 palabras, 2 páginas
  1236×1648.
- Documentación: [docs/engine.md](docs/engine.md) y
  [ADR 0002](docs/decisions/0002-motor-rust-desde-cero.md).

```bash
cargo test --workspace
cargo run --release -p neoreader-app -- --library engine/examples \
  --data-dir /tmp/neoreader-data --snapshot /tmp/home.pgm
cargo run --release -p neoreader-engine -- info engine/examples/sample.epub
cargo run --release -p neoreader-engine -- toc engine/examples/sample.epub
cargo run --release -p neoreader-engine -- search engine/examples/sample.epub rust
```

## Vistas históricas de la UI plugin

Las capturas de verificación de la UI plugin se conservan en local en
`docs/assets/` y no se suben al repositorio; las capturas de ejemplo de la app
actual están en `docs/screenshots/`.

### Home

Home en 1236 × 1648 con datos reales de KOReader: última lectura y progreso
(`ReadHistory` + `DocSettings`), contadores de historial y colecciones
(`ReadCollection`) y accesos a todas las secciones.

### Biblioteca

Reutiliza `FileChooser`/`BookList` de KOReader con filtro de documentos
soportados. Si `home_dir` está vacía, abre `/mnt/us/documents`.

### Colecciones

Lista las colecciones de `ReadCollection`; al pulsar una se abre su detalle con
los libros y se puede abrir cualquiera en el lector.

### Progreso

Muestra el historial reciente con el porcentaje leído de cada libro desde
`DocSettings`; pulsar un libro lo abre.

### Marcadores

Resume las anotaciones guardadas en `DocSettings` para los libros del
historial; pulsar un libro con anotaciones lo abre.

### Ajustes

Información del dispositivo, pantalla, motor y tema, con controles funcionales
para activar/desactivar el autoarranque de NeoReader y el modo noche, además
del botón Volver.

La UI inglesa se puede ver en local en `docs/assets/neoreader-home-en.png`; por
defecto sigue el ajuste `language` de KOReader. Las imágenes no se versionan
en GitHub de momento.

## Hallazgos históricos de la auditoría KOReader

- La build instalada es **`v2026.07.1`** (`/mnt/us/koreader/version.log`,
  `/mnt/us/koreader/git-rev`).
- El equipo auditado se identifica como **`KindlePaperWhite5`** y su framebuffer
  es **1236 × 1648**. La resolución de referencia 1072 × 1448 no corresponde a
  este equipo; la UI usa `Screen:getWidth()/getHeight()` y `scaleBySize`.
- KOReader no tiene una pantalla Home nativa ni un router de pantallas: la
  navegación es una pila de widgets gestionada por `UIManager`.
- El motor de lectura está en `frontend/document/` y en
  `frontend/apps/reader/modules/`; NeoReader lo reutiliza sin sustituirlo.
- `simpleui.koplugin` 3.2.0 estaba activo en el entorno original; se documenta
  como precedente y riesgo. Para la demo se desactiva para evitar que ambas
  interfaces compitan por el arranque.

## Documentación

| Documento | Contenido |
|---|---|
| [Entorno auditado](docs/environment.md) | Dispositivo, versión, evidencia, discrepancias y límites |
| [Arquitectura de KOReader](docs/architecture.md) | Arranque, directorios, ventanas, widgets, eventos, refresco, plugins, biblioteca y lector |
| [Opciones de integración](docs/integration-options.md) | Comparativa plugin / app independiente / fork; recomendación |
| [Frontera de motor](docs/engine-port.md) | Cómo dejar abierta la opción de cambiar de motor |
| [Motor Rust 0.12.0](docs/engine.md) | Arquitectura, formatos, TOC, búsqueda, layout, render, CLI, verificación y build ARMv7 |
| [Aplicación autónoma 0.12.0](docs/app.md) | UI Rust propia, pantallas, persistencia, framebuffer/evdev y CLI de pruebas |
| [ADR 0001: motor de lectura](docs/decisions/0001-motor-de-lectura.md) | Evaluación histórica anterior a la decisión de motor propio |
| [ADR 0002: motor Rust](docs/decisions/0002-motor-rust-desde-cero.md) | Decisión de crear el motor propio Rust |
| [ADR 0003: app autónoma](docs/decisions/0003-aplicacion-autonoma-rust.md) | Decisión de aplicación Rust independiente, sin compatibilidad KOReader |
| [Reutilización de interfaz](docs/ui-reuse.md) | Home, biblioteca, explorador, colecciones, lector, marcadores, estadísticas y ajustes |
| [Diseño de NeoReader](docs/neoreader-design.md) | Estructura modular propuesta, servicios y router |
| [E-Ink](docs/eink.md) | Refresco parcial, memoria, animaciones y navegación rápida |
| [Identidad visual](docs/visual-identity.md) | Tema Neo minimalista, geometría, tipografía e iconografía B/N |
| [i18n](docs/i18n.md) | Catálogos ES/EN, detección desde KOReader y cómo añadir idiomas |
| [Riesgos técnicos](docs/risks.md) | Riesgos de versión, parcheo, plugins, memoria, licencia y seguridad |
| [Roadmap](docs/roadmap.md) | Plan incremental y estado de la v0.12.0 |
| [Seguridad](docs/security.md) | Restricciones, hallazgos y cambios de la demo |
| [Auditoría completa](docs/audits/koreader-2026.07.1.md) | Informe técnico y verificación histórica del plugin |
| [Verificación 0.2.0 en Kindle](docs/audits/entrega-0.2.0.md) | App autónoma y motor 0.2.0 ejecutados en PaperWhite 5 sin KOReader activo |
| [Integración Kindle](docs/audits/integracion-kindle-0.2.0.md) | Autoarranque real, luz frontal, reposo, Wi-Fi, SSH, zonas táctiles, E-Ink y verificación 0.4.0 |
| [ADR 0004: versionado y release](docs/decisions/0004-versionado-y-release.md) | Versión única de workspace, SemVer, tags `vX.Y.Z` y flujo de release |

## Estructura del workspace

```text
app/                     # neoreader-app 0.12.0 (binario neoreader)
├── src/lib.rs           # fachada pública de la app
├── src/app/             # estado, tipos, ciclo de vida, entrada, render, storage y tests
├── src/icons/           # renderizador de iconos (datos + dibujo)
├── src/main.rs          # CLI y bucle framebuffer/evdev
└── src/platform/        # framebuffer, evdev, WiFi, luz, SSH, diagnóstico
engine/                  # neoreader-engine 0.12.0
├── assets/              # Droid Sans + Liberation Serif/Mono y licencias
├── examples/            # sample.txt y sample.epub
├── src/                 # book/, layout/, markup, render, error, lib, main
└── tests/
```

## Estructura histórica del plugin

```text
NeoReader.koplugin/
├── _meta.lua
├── main.lua
├── app.lua
├── i18n.lua
├── locale/
│   ├── es.json
│   └── en.json
├── components/
│   └── layout.lua
├── screens/
│   ├── home.lua
│   ├── library.lua
│   ├── collections.lua
│   ├── collection.lua
│   ├── progress.lua
│   ├── bookmarks.lua
│   └── settings.lua
├── services/
│   ├── home.lua
│   ├── progress.lua
│   └── bookmarks.lua
└── theme/
    └── tokens.lua
```

```text
engine/
├── Cargo.toml
├── assets/            # DroidSans + licencia Apache-2.0
├── examples/          # sample.txt y sample.epub
├── src/               # book/, layout/, markup, render, error, lib, main
└── tests/
```

## Instalación histórica del plugin KOReader (fases 0–1)

Esta sección describe el despliegue histórico del plugin y no aplica a la
aplicación autónoma 0.12.0.

El plugin se copia en `/mnt/us/koreader/plugins/NeoReader.koplugin`. En la demo
se usa `start_with = "filemanager"` y `simpleui` desactivado en
`plugins_disabled`. El arranque de la Home se hace en `onShow` de `FileManager`
y la apertura de un libro delega en `ReaderUI:showReader`.

La configuración modificada se respalda antes de cambiar en
`/mnt/us/koreader/settings.reader.lua.pre-neoreader`.

## Reglas y licencia

Las reglas de trabajo están en [AGENTS.md](AGENTS.md); los cambios en
[CHANGELOG.md](CHANGELOG.md). Licencia del proyecto pendiente de decisión:
KOReader es AGPLv3 (`reader.lua`) y este repositorio no incorpora código de
KOReader. Las fuentes Droid Sans embebidas conservan su licencia Apache-2.0 en
`engine/assets/DROID_FONT_LICENSE.txt`.
