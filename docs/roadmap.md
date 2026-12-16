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
- [x] `neoreader-app 0.2.0` (`neoreader`): Home, Biblioteca, Lector y Ajustes propios.
- [x] Biblioteca que escanea TXT, HTML/XHTML y EPUB.
- [x] Persistencia propia en `/mnt/us/neoreader/data/`.
- [x] Framebuffer `/dev/fb0` con ioctls mxcfb MTK y entrada táctil evdev.
- [x] CLI de snapshots y pruebas; 2 tests de flujo de la aplicación.
- [x] Binario estático ARMv7 `neoreader` compilado para Kindle PaperWhite 5.

## Próximos pasos (post-0.12.0)

- [ ] Verificación en Kindle despierto: ejecutar `neoreader --once` y capturar
  evidencia del framebuffer/evdev reales.
- [x] TOC y búsqueda de texto con teclado virtual en el lector.
- [x] Ajustes propios de texto (tamaño, márgenes, interlineado).
- [x] Imágenes PNG/JPEG, estilos básicos y tipografía rica en EPUB/HTML.
- [x] Arranque automático real vía hook KMC, luz frontal, salida al sistema
  Kindle y gestión de Wi-Fi/SSH desde Ajustes.
- [x] Pantalla de reposo propia con reposo automático configurable y zonas
  táctiles intercambiables.
- [x] Refresco parcial configurable (Auto/Completo/Parcial) para el lector y
  la interfaz.
- [ ] Suspensión profunda del kernel y despertar programado.
- [x] Caché LRU de páginas y marcas incrementales de búsqueda/subrayado.
- [x] Escaneo rápido de metadatos EPUB y benchmark con EPUB reales
  (`neoreader-engine bench`).
- [ ] Endurecimiento con corpus más amplio de EPUB reales.

## Biblioteca completa (completada)

- [x] Ordenación por título, autor, progreso y fecha con persistencia.
- [x] Filtro/búsqueda en vivo con teclado móvil ES/EN.
- [x] Vista Lista (5/página) y Rejilla 3×3 (9/página).
- [x] Portada real EPUB3/EPUB2 con `read_book_cover`, caché perezosa y
  visualización en Biblioteca y carrusel de Home.
- [x] 49 tests en el workspace.

## Lector avanzado (completado)

- [x] Carrusel de portadas en Home, 3 libros por página con flechas y apertura
  directa.
- [x] Marcadores propios por página con lista, salto, eliminación y
  persistencia en `bookmarks.tsv`.
- [x] Subrayados de párrafo con modo táctil y persistencia en `highlights.tsv`.
- [x] Barra de progreso visual con porcentaje y salto por tramos.
- [x] Búsqueda con salto exacto y resaltado de coincidencias en la página.
- [x] Motor con `PlacedGlyph.source_index`, `HighlightRange` y
  `render_page_marked`; 35 tests en el workspace.
- [x] Release **0.3.0** con versión única de workspace, tags `vX.Y.Z`,
  `CHANGELOG.md` fechado y ADR 0004 de versionado y release.
- [x] Release **0.4.0**: EPUB/HTML rico, imágenes, estilos básicos, familias
  Sans/Serif/Mono, perfiles de lectura, justificación, sangría y espaciado.
- [x] Release **0.5.0**: Biblioteca completa con orden (título/autor/progreso/
  fecha), filtro en vivo, vista lista/rejilla y portada real EPUB con caché.
- [x] Release **0.5.1**: CI en GitHub Actions (fmt, clippy, tests, smoke CLI,
  build ARMv7 y Conventional Commits), `rust-toolchain.toml` y badge de CI.
- [x] Release **0.6.0**: menú de ajustes rápidos desde el lector (luz, noche,
  refresco E-Ink, perfil/tamaño, Wi-Fi, SSH, suspender).
- [x] Release **0.7.0**: slider táctil de luz frontal con arrastre real
  (`TouchEvent::Move`) y refresco parcial durante el arrastre.
- [x] Release **0.7.1**: corrección del estado táctil evdev para que pulsar,
  arrastrar y soltar conserven el `Tap` de liberación; test de regresión.
- [x] Release **0.8.0**: selección libre por palabra/rango arrastrando,
  subrayados por rango, notas editables con teclado y lista de Notas.
- [x] Release **0.9.0**: selector de redes Wi-Fi con escaneo, conexión de redes
  abiertas/guardadas y pantalla de contraseña con teclado móvil.
- [x] Release **0.9.1**: `smethod` Wi-Fi según `key_mgmt`, verificación real de
  `cmConnect`/`createProfile` en Kindle y refactorización total en módulos
  pequeños (ningún `.rs` supera 600 líneas).
- [x] Release **0.10.0**: botón **Olvidar** en redes Wi-Fi guardadas
  (`deleteProfile <netid>`) y estado de Wi-Fi/SSID/**Modo avión** en la
  cabecera de Home junto a la batería.
- [x] Release **0.11.0**: indicador Wi-Fi/**Modo avión** en todas las pantallas
  con batería y opción explícita **Modo avión** en Ajustes → Red y Ajustes
  rápidos.
- [x] Release **0.11.1**: icono de **avión** propio para Modo avión y
  indicadores de red solo con icono (sin texto) junto a la batería.
- [x] Release **0.12.0**: redes Wi-Fi guardadas visibles aunque no estén en el
  escaneo (`Sin señal · Guardada`) con opción de olvidar.

Ver `docs/engine.md`, `docs/app.md`,
`docs/decisions/0002-motor-rust-desde-cero.md` y
`docs/decisions/0003-aplicacion-autonoma-rust.md`.
