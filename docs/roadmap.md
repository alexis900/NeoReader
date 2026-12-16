# Roadmap

## Fase 0 — Auditoría histórica (completada)

- [x] Auditoría de KOReader `v2026.07.1` en Kindle PaperWhite 5.
- [x] Inventario de arquitectura, módulos, widgets, navegación, refresco,
  plugins, biblioteca y lector.
- [x] Comparativa de alternativas de integración y auditoría de reutilización.
- [x] Requisitos E-Ink, identidad visual, riesgos y seguridad.

## Fases 1–5 — Plugin KOReader histórico (v0.1.0/v0.2.0, cerrado)

- [x] `NeoReader.koplugin` con Home, Biblioteca, Colecciones, Progreso,
  Marcadores, Ajustes e i18n ES/EN.
- [x] Verificación del plugin en Kindle y capturas locales.
- [x] Decisión posterior: abandonar la compatibilidad KOReader y construir una
  aplicación Rust autónoma (ADR 0003). Estas fases quedan como registro
  histórico y no tienen trabajo pendiente en la arquitectura actual.

## Fase 6 — Motor Rust propio (0.1.0 → 0.2.0, completada)

- [x] ADR 0002: decisión explícita de crear motor propio en Rust.
- [x] `neoreader-engine 0.1.0`: TXT, HTML/XHTML y EPUB sin DRM.
- [x] Parser EPUB/HTML, layout, paginación y render de 8 bits propios.
- [x] CLI y pruebas; binario estático ARMv7 ejecutado en el Kindle.
- [x] `neoreader-engine 0.2.0`: TOC EPUB/HTML, búsqueda y primitivas de UI.
- [x] 20 tests del motor, clippy `-D warnings` y formato limpios.

## Fase 7 — Aplicación autónoma Rust (0.2.0, completada)

- [x] ADR 0003: aplicación Rust standalone sin KOReader.
- [x] `neoreader-app 0.2.0` (`neoreader`): Home, Biblioteca y Lector propios.
- [x] Biblioteca que escanea TXT, HTML/XHTML y EPUB.
- [x] Persistencia propia en `/mnt/us/neoreader/data/`.
- [x] Framebuffer `/dev/fb0` con ioctls mxcfb MTK y entrada táctil evdev.
- [x] CLI de snapshots y pruebas; 2 tests de flujo de la aplicación.
- [x] Binario estático ARMv7 `neoreader` compilado para Kindle PaperWhite 5.

## Próximos pasos (post-0.2.0)

- [ ] Verificación en Kindle despierto: ejecutar `neoreader --once` y capturar
  evidencia del framebuffer/evdev reales.
- [ ] Búsqueda y TOC del motor en pantallas propias del lector.
- [ ] Ajustes propios (tamaño, márgenes, interlineado, tema).
- [ ] Imágenes y estilos básicos en EPUB/HTML.
- [ ] Gestión de energía/suspensión, arranque automático y refresco parcial.
- [ ] Caché incremental y optimización de memoria en PaperWhite 5.
- [ ] Endurecimiento con corpus de EPUB reales.

Ver `docs/engine.md`, `docs/app.md`,
`docs/decisions/0002-motor-rust-desde-cero.md` y
`docs/decisions/0003-aplicacion-autonoma-rust.md`.
