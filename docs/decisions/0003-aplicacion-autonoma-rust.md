# ADR 0003 — Aplicación autónoma Rust 0.2.0 sin KOReader

- **Estado:** aceptada por decisión explícita del usuario
- **Fecha:** 2026-12-16
- **Ámbito:** `app/` (`neoreader-app` 0.2.0) + `engine/` (`neoreader-engine` 0.2.0)
- **Relacionado:** `docs/app.md`, `docs/engine.md`,
  `docs/decisions/0002-motor-rust-desde-cero.md`

## Decisión

NeoReader deja de ser compatible con KOReader. La aplicación objetivo es un
binario Rust autónomo que no carga Lua, no usa `UIManager`, widgets, ajustes,
sidecars ni plugins de KOReader y no necesita que `/mnt/us/koreader` exista.

La UI plugin `NeoReader.koplugin` queda como artefacto histórico en el
repositorio y no forma parte de la arquitectura objetivo de la 0.2.0.

## Consecuencias

- **Pantallas propias en Rust** pintadas sobre `Bitmap` del motor.
- **Biblioteca y persistencia propias** (`progress.tsv`, `last_read.txt`) en
  `/mnt/us/neoreader/data`; sin `DocSettings`, `ReadHistory` ni
  `ReadCollection`.
- **Plataforma propia:** framebuffer directo `/dev/fb0` con ioctls MTK mxcfb y
  entrada evdev; sin `fbink`, `UIManager` ni `Device` de KOReader.
- **Motor 0.2.0:** añade TOC EPUB/HTML, búsqueda de texto y primitivas de
  dibujo de texto/rectángulos para la UI.
- La 0.2.0 prioriza una app standalone mínima y verificable (Home, Biblioteca,
  Lector, progreso e input táctil) sobre la paridad completa con KOReader.
- Suspensión, energía, frontlight, imágenes/CSS, anotaciones y demás funciones
  avanzadas se añaden en versiones posteriores sin reintroducir KOReader.
