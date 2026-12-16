# Changelog

Todas las versiones notables se documentan aquí. El formato sigue
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[versionado semántico](https://semver.org/lang/es/).

## [Unreleased]

### Added

- Motor de lectura propio en Rust `neoreader-engine 0.1.0` (`engine/`):
  - lectura de TXT (UTF-8/Windows-1252), HTML/XHTML y EPUB sin DRM;
  - tokenizador XML/HTML, contenedor/OPF/spine y decodificación de entidades
    propios;
  - layout, ajuste de palabras, estilos de encabezado y paginación determinista;
  - render propio a bitmap de 8 bits en gris y salida PGM;
  - fuentes Droid Sans regular/bold embebidas (Apache-2.0);
  - CLI `neoreader-engine` (`info`, `pages`, `text`, `render`);
  - 16 tests OK, `cargo clippy -D warnings` y `cargo fmt --check` limpios;
  - binario estático ARMv7 (`armv7-unknown-linux-musleabihf`) ejecutado en el
    Kindle PaperWhite 5: EPUB de ejemplo, 14 bloques, 306 palabras, 2 páginas
    1236×1648 renderizadas a PGM;
  - ADR 0002 y `docs/engine.md`. Las imágenes de verificación quedan en local
    y no se suben a GitHub de momento.
- Corrección de sombreado de `_` en bucles de Progreso/Marcadores y arnés
  `tests/buttons.lua` para auditoría de botones.

- Internacionalización de la UI con `i18n.lua` y catálogos JSON externos en
  `locale/es.json` y `locale/en.json`: detección automática desde el ajuste
  `language` de KOReader y override de desarrollo `NEOREADER_LANGUAGE`. Todas
  las pantallas, menús y servicios usan claves traducibles. Captura inglesa en
  `docs/assets/neoreader-home-en.png`.

- ADR 0001 de motor de lectura: recomendación de no escribir un motor desde
  cero para el MVP, mantener KOReader detrás de `services/reader.lua` y
  evaluar primero adaptadores a motores existentes si se busca independencia.

## [0.2.0] - 2026-12-16

### Added

- UI funcional de NeoReader con navegación entre Home, Biblioteca, Colecciones,
  Progreso, Marcadores y Ajustes.
- `components/layout.lua` con helpers visuales compartidos.
- `screens/library.lua`: explorador basado en `FileChooser`/`BookList` con
  filtro de documentos soportados y fallback a `/mnt/us/documents` si
  `home_dir` está vacía.
- `screens/collections.lua` y `screens/collection.lua`: listado de colecciones
  de `ReadCollection` y detalle de libros, con apertura en el lector.
- `screens/progress.lua` y `services/progress.lua`: historial reciente con
  porcentaje leído desde `DocSettings`.
- `screens/bookmarks.lua` y `services/bookmarks.lua`: resumen de anotaciones
  guardadas por libro.
- Ajustes con toggle funcional de modo noche, además del autoarranque y Volver.
- Home reorganizada en rejilla de acciones 2×2 + Ajustes.
- Capturas de todas las vistas en `docs/assets/`.
- Hook de desarrollo `NEOREADER_OPEN_SCREEN` para abrir una pantalla concreta y
  capturarla en pruebas por SSH.

- Auditoría técnica inicial de KOReader `v2026.07.1` en Kindle PaperWhite 5:
  arquitectura, módulos, widgets, navegación, refresco E-Ink, plugins,
  biblioteca y lector.
- Diagnóstico del entorno auditado: versión real `v2026.07.1`, modelo
  `KindlePaperWhite5`, framebuffer 1236 × 1648 y presencia de
  `simpleui.koplugin` 3.2.0 activo.
- Comparativa de alternativas de integración (plugin, aplicación Lua
  independiente y fork) con recomendación de plugin.
- Auditoría de reutilización de interfaz para Home, biblioteca, explorador,
  colecciones, lector, marcadores, estadísticas y ajustes.
- Diseño modular propuesto para `NeoReader.koplugin`, frontera de motor
  (`services/reader.lua`) y plan de implementación incremental.
- Requisitos E-Ink, identidad visual Neo minimalista, riesgos técnicos y
  documento de seguridad.
- Reglas del repositorio en `AGENTS.md`.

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
