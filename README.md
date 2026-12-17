# NeoReader

<p align="center">
  <img src="docs/assets/logo.svg" alt="NeoReader" width="600">
</p>

[![CI](https://github.com/alexis900/NeoReader/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alexis900/NeoReader/actions/workflows/ci.yml)

- **Estado:** NeoReader autónomo `0.13.0` + motor Rust `0.13.0`; sin KOReader
- **Objetivo:** aplicación Rust standalone para Kindle, sin complementos ni datos de KOReader
- **Alcance actual:** Home, Biblioteca, Lector y persistencia propios; motor TXT/HTML/EPUB con TOC, búsqueda, paginación y render E-Ink; sin NeoServer, backend ni sincronización

NeoReader es una aplicación de lectura autónoma para Kindle escrita en Rust.
No es compatible con KOReader: no usa `UIManager`, widgets Lua, ajustes,
sidecars ni el motor de KOReader. Toda la lectura la realiza
`neoreader-engine 0.13.0` y la interfaz se pinta directamente sobre un bitmap
de 8 bits y el framebuffer del dispositivo.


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

Capturas E-Ink de ejemplo en 1236 × 1648 generadas con NeoReader 0.13.0. Los
ficheros PGM de verificación quedan en local fuera de Git.

## Aplicación autónoma 0.13.0

- Crate `app/` (`neoreader-app 0.13.0`), binario estático `neoreader` ARMv7.
- Pantallas propias: **Home** (con **carrusel de libros y portadas**, batería e indicadores de **Wi-Fi/Modo avión** solo con icono, también visibles en el resto de pantallas con batería), **Biblioteca**, **Lector** (con **Índice/TOC**, **búsqueda**, **marcadores**, **subrayados**, **barra de progreso con salto por porcentaje** y ajustes de texto) y **Ajustes** (4 apartados grandes con subapartados, ajustes de texto y **refresco E-Ink Auto/Completo/Parcial**).
- **Rendimiento:** caché LRU de 8 páginas renderizadas, marcas incrementales de búsqueda/subrayado, escaneo rápido de metadatos EPUB y CLI `neoreader-engine bench`.
- **EPUB/HTML rico y tipografía:** imágenes PNG/JPEG, cursiva/negrita, citas y alineación; fuentes **Sans/Serif/Mono**, perfiles de lectura, justificación, sangría y espacio entre párrafos.
- **Biblioteca completa:** orden por título/autor/progreso/fecha, filtro en vivo con teclado, vista lista/rejilla y **portada real del EPUB** (EPUB3/EPUB2) con caché perezosa.
- **Endurecimiento:** límites configurables de EPUB/ZIP/imágenes (`EngineLimits`), escrituras atómicas con fsync/rename, validación de framebuffer y autodetección táctil por capacidades evdev (`--input-dev` para override).
- **Ajustes rápidos en el lector:** panel de engranaje con **slider táctil de luz frontal** (tocar/arrastrar), modo noche, refresco E-Ink, perfil/tamaño de letra, Wi-Fi, **Modo avión**, SSH y suspensión.
- **SSH con tres modalidades explícitas:** desactivado por defecto, **clave pública** (`authorized_keys`, Dropbear `-s`) o **sin contraseña** solo si se activa a mano (Dropbear `-n`, advertencia visible); firewall y estado real del puerto 2222. CLI: `--ssh-mode disabled|public-key|no-password`.
- **Selección libre y notas:** subrayado por palabra/rango arrastrando sobre el texto, lista de **Notas**, editor de notas con teclado móvil, salto y eliminación.
- **Wi-Fi propio:** escaneo de redes, SSID/señal/estado, conexión de redes abiertas o guardadas, listado de **redes guardadas** aunque no estén en el escaneo, **Olvidar** perfiles guardados (`deleteProfile`) y pantalla de contraseña con teclado móvil integrada en Ajustes → Red → Wi-Fi; PSK derivada en proceso (PBKDF2) sin exponer contraseñas en argv.
- **i18n ES/EN** con catálogos JSON en `app/locale/` y cambio de idioma en Ajustes → Sistema.
- Biblioteca propia: escanea TXT, HTML/XHTML y EPUB sin usar KOReader.
- Datos propios en `/mnt/us/neoreader/data/`: progreso (`progress.tsv`),
  último libro (`last_read.txt`), ajustes (`settings.tsv`), marcadores
  (`bookmarks.tsv`) y subrayados (`highlights.tsv`).
- Framebuffer directo `/dev/fb0` (mxcfb MTK) y entrada táctil evdev con
  autodetección por capacidades; sin `fbink` ni módulos de KOReader.
- CLI de pruebas: `--snapshot`, `--open`, `--page`, `--tap`, `--list`, `--once`,
  `--ssh-mode` y `--input-dev` (override manual).
- Documentación: [docs/app.md](docs/app.md) y
  [ADR 0003](docs/decisions/0003-aplicacion-autonoma-rust.md).

## Motor de lectura Rust 0.13.0

- Crate `engine/` (`neoreader-engine 0.13.0`).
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

## Documentación

| Documento | Contenido |
|---|---|
| [Motor Rust 0.13.0](docs/engine.md) | Arquitectura, formatos, TOC, búsqueda, layout, render, CLI, verificación y build ARMv7 |
| [Aplicación autónoma 0.13.0](docs/app.md) | UI Rust propia, pantallas, persistencia, framebuffer/evdev y CLI de pruebas |
| [ADR 0002: motor Rust](docs/decisions/0002-motor-rust-desde-cero.md) | Decisión de crear el motor propio Rust |
| [ADR 0003: app autónoma](docs/decisions/0003-aplicacion-autonoma-rust.md) | Decisión de aplicación Rust independiente, sin compatibilidad KOReader |
| [E-Ink](docs/eink.md) | Refresco parcial, memoria, animaciones y navegación rápida |
| [Identidad visual](docs/visual-identity.md) | Tema Neo minimalista, geometría, tipografía e iconografía B/N |
| [i18n](docs/i18n.md) | Catálogos ES/EN en JSON y cómo añadir idiomas |
| [Roadmap](docs/roadmap.md) | Plan incremental y estado de la v0.13.0 |
| [Seguridad](docs/security.md) | Restricciones, hallazgos y principios de seguridad |
| [Verificación 0.2.0 en Kindle](docs/audits/entrega-0.2.0.md) | App autónoma y motor 0.2.0 ejecutados en PaperWhite 5 sin KOReader activo |
| [Integración Kindle](docs/audits/integracion-kindle-0.2.0.md) | Autoarranque real, luz frontal, reposo, Wi-Fi, SSH, zonas táctiles, E-Ink y verificación 0.4.0 |
| [ADR 0004: versionado y release](docs/decisions/0004-versionado-y-release.md) | Versión única de workspace, SemVer, tags `vX.Y.Z` y flujo de release |
| [ADR 0005: hardening 0.13.0](docs/decisions/0005-hardening-0.13.0.md) | SSH en tres modos, PSK Wi-Fi en proceso, escrituras atómicas, límites EPUB y validación de dispositivo |

## Estructura del workspace

```text
app/                     # neoreader-app 0.13.0 (binario neoreader)
├── src/lib.rs           # fachada pública de la app
├── src/app/             # estado, tipos, ciclo de vida, entrada, render, storage y tests
├── src/icons/           # renderizador de iconos (datos + dibujo)
├── src/main.rs          # CLI y bucle framebuffer/evdev
└── src/platform/        # framebuffer, evdev, WiFi, luz, SSH, diagnóstico
engine/                  # neoreader-engine 0.13.0
├── assets/              # Droid Sans + Liberation Serif/Mono y licencias
├── examples/            # sample.txt y sample.epub
├── src/                 # book/, layout/, markup, render, error, lib, main
└── tests/
```

## Reglas y licencia

Las reglas de trabajo están en [AGENTS.md](AGENTS.md); los cambios en
[CHANGELOG.md](CHANGELOG.md). Licencia del proyecto pendiente de decisión:
KOReader es AGPLv3 (`reader.lua`) y este repositorio no incorpora código de
KOReader. Las fuentes Droid Sans embebidas conservan su licencia Apache-2.0 en
`engine/assets/DROID_FONT_LICENSE.txt`.
