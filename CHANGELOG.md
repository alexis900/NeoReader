# Changelog

Todas las versiones notables se documentan aquí. El formato sigue
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[versionado semántico](https://semver.org/lang/es/).

## [Unreleased]

## [0.2.0] - 2026-12-16

### Added

- **Aplicación autónoma Rust `neoreader-app 0.2.0`** (`app/`, binario
  `neoreader`), sin dependencia ni compatibilidad con KOReader:
  - pantallas propias Home, Biblioteca y Lector;
  - biblioteca propia que escanea TXT, HTML/XHTML y EPUB;
  - persistencia propia en `/mnt/us/neoreader/data/` (`progress.tsv` y
    `last_read.txt`), sin `DocSettings`, `ReadHistory` ni `ReadCollection`;
  - framebuffer directo `/dev/fb0` mediante ioctls mxcfb MTK y entrada táctil
    evdev, sin `fbink` ni módulos Lua;
  - CLI de pruebas con `--snapshot`, `--open`, `--page`, `--tap`, `--list`,
    `--once`, `--library`, `--data-dir`, `--fb-dev` e `--input-dev`;
  - binario estático ARMv7 para Kindle PaperWhite 5.
- **Motor Rust `neoreader-engine 0.2.0`** (`engine/`):
  - lectura de TXT (UTF-8/Windows-1252), HTML/XHTML y EPUB sin DRM;
  - tokenizador XML/HTML, contenedor/OPF/spine/NCX y decodificación de
    entidades propios;
  - índice TOC desde NCX o desde encabezados;
  - búsqueda de texto insensible a mayúsculas con bloque, offsets y extracto;
  - primitivas de UI `Bitmap::fill_rect`, `Engine::measure_text` y
    `Engine::draw_text`;
  - layout, ajuste de palabras, estilos de encabezado, paginación determinista
    y render propio a bitmap de 8 bits/PGM;
  - fuentes Droid Sans regular/bold embebidas (Apache-2.0);
  - CLI `neoreader-engine` (`info`, `pages`, `toc`, `search`, `text`, `render`);
  - ejemplo EPUB de tres capítulos con NCX y dos páginas de lectura;
  - ADR 0002 actualizado, ADR 0003 y documentos `docs/engine.md` y
    `docs/app.md`;
  - 21 tests del motor + 2 tests de la aplicación = 23 tests OK; clippy
    `-D warnings` y formato limpios; binarios estáticos ARMv7 compilados y
    ejecutados en Kindle PaperWhite 5 con KOReader fuera de sus rutas activas
    (`docs/audits/entrega-0.2.0.md`).
- **Plugin histórico KOReader `NeoReader.koplugin` v0.2.0** (fases 0–1, no
  forma parte de la arquitectura objetivo):
  - Home, Biblioteca, Colecciones, Progreso, Marcadores y Ajustes;
  - i18n con catálogos JSON `es`/`en` y detección del ajuste de KOReader;
  - corrección de sombreado de `_` en bucles y arnés `tests/buttons.lua`;
  - auditoría técnica de KOReader `v2026.07.1` en Kindle PaperWhite 5;
  - ADR 0001 sobre evaluación de motores; queda como registro histórico.

## [0.1.0] - 2026-12-16

### Added

- Primera versión visible de `NeoReader.koplugin` para KOReader `v2026.07.1`.
- `_meta.lua`, `main.lua`, `app.lua`, `theme/tokens.lua`,
  `services/home.lua`, `screens/home.lua` y `screens/settings.lua`.
- Home Neo minimalista en blanco y negro con:
  - última lectura y progreso desde `ReadHistory` y `DocSettings`;
  - contadores de historial y colecciones desde `ReadCollection`;
  - acciones “Abrir libro”, “Biblioteca” y “Ajustes”.
- Apertura de libro mediante `ReaderUI:showReader` conservando el motor de
  KOReader.
- Autoarranque de la Home desde `FileManager::onShow` y acción de menú
  “Abrir NeoReader”.
- Pantalla de Ajustes/Acerca de con dispositivo, resolución, versión de
  KOReader, tema y botón funcional para activar/desactivar el autoarranque.
- Botón “Volver” y navegación Home → Ajustes → Home verificada con tap
  sintético mediante `UIManager:sendEvent`.
- Capturas de pantalla de Home y Ajustes en `docs/assets/`.
- Despliegue y prueba en Kindle PaperWhite 5 por SSH; log de verificación en
  `docs/audits/koreader-2026.07.1.md`.
