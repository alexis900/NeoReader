# Roadmap

## Fase 0 — Auditoría y documentación (completada)

- [x] Auditoría de KOReader `v2026.07.1` en Kindle PaperWhite 5.
- [x] Inventario de arquitectura, módulos, widgets, navegación, refresco,
  plugins, biblioteca y lector.
- [x] Comparativa de alternativas de integración y recomendación de plugin.
- [x] Auditoría de reutilización de interfaz.
- [x] Arquitectura modular de NeoReader y frontera de motor.
- [x] Requisitos E-Ink, identidad visual, riesgos y seguridad.
- [x] Plan incremental.

## Fase 1 — Primera versión visible (v0.1.0, completada para demo)

- [x] Estructura `NeoReader.koplugin` con `_meta.lua`, `main.lua`, `app.lua`,
  `screens/`, `theme/` y `services/`.
- [x] Home Neo minimalista en blanco y negro con datos reales de KOReader:
  historial, última lectura, progreso y número de colecciones.
- [x] Pantalla de ajustes con información del dispositivo/motor y toggle
  funcional de autoarranque, más botón “Volver”.
- [x] Autoarranque de la Home desde `FileManager` y acción de menú
  “Abrir NeoReader”.
- [x] Integración de apertura de libro mediante `ReaderUI:showReader`.
- [x] Despliegue en Kindle por SSH y captura de pantalla de verificación.
- [x] Navegación Home → Ajustes → Home y toggle de autoarranque verificados con
  tap sintético (mismo flujo de eventos que el toque real).
- [x] `simpleui` desactivado temporalmente y `start_with = "filemanager"` para
  evitar conflicto de arranque durante la demo.

## Fase 2 — Biblioteca y colecciones propias (v0.2.0)

- [x] `screens/library.lua` con `FileChooser`/`BookList` reutilizados.
- [x] `screens/collections.lua` y `screens/collection.lua` sobre
  `ReadCollection`.
- [x] Navegación de vuelta a Home desde las pantallas NeoReader.
- [x] Servicios `progress.lua` y `bookmarks.lua` con datos de KOReader.
- [ ] `screens/library.lua` con vistas mosaico/list propias y CoverBrowser
  integrado.

## Fase 3 — Lector NeoReader

- [ ] Chrome propio sobre `ReaderUI` o adaptador `services/reader.lua`.
- [ ] Barra superior/inferior mínima y sin animaciones.
- [ ] Progreso y marcadores con `ReaderStatus`/`ReaderBookmark`.
- [ ] Pruebas de cierre/reapertura, suspensión y persistencia de `DocSettings`.

## Fase 4 — Estadísticas, ajustes y tema completo

- [x] `screens/progress.lua` con historial y progreso desde `DocSettings`.
- [x] `screens/bookmarks.lua` como resumen de anotaciones del historial.
- [x] `screens/settings.lua` con autoarranque y modo noche funcionales.
- [x] i18n ES/EN con detección desde KOReader y override de desarrollo.
- [ ] Estadísticas agregadas de `ReaderStatistics`/`readerprogress.lua`.
- [ ] `screens/bookmarks.lua` con detalle y salto a la anotación.
- [ ] Tokens de tema completos y componentes reutilizables.

## Fase 5 — Endurecimiento

- [ ] Medición de refrescos, tiempos y memoria en el PW5 real.
- [ ] Pruebas con `simpleui` desactivado y con otros plugins habituales.
- [ ] Adaptador de compatibilidad por versión de KOReader.
- [ ] Documentación de instalación, actualización y vuelta atrás.

## Fase 6 — Motor de lectura propio Rust (v0.1.0, en curso)

- [x] ADR 0002: decisión explícita de crear motor propio en Rust.
- [x] `neoreader-engine 0.1.0`: TXT, HTML/XHTML y EPUB sin DRM.
- [x] Parser EPUB/HTML, layout, paginación y render de 8 bits propios.
- [x] CLI y pruebas; binario estático ARMv7 ejecutado en el Kindle.
- [ ] Adaptador C ABI/LuaJIT y pantalla de lectura NeoReader con el motor.
- [ ] Imágenes/CSS, selección, búsqueda, TOC y anotaciones.
- [ ] Caché incremental y optimización de memoria en el PaperWhite 5.

Ver `docs/engine.md` y `docs/decisions/0002-motor-rust-desde-cero.md`.
