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

## Fase 2 — Biblioteca y colecciones propias

- [ ] `screens/library.lua` con `FileChooser`/`BookList`/`CoverBrowser`
  reutilizados.
- [ ] `screens/collections.lua` sobre `ReadCollection`.
- [ ] Navegación de vuelta a Home desde el explorador y el lector.
- [ ] Servicios `library.lua`, `history.lua`, `collections.lua` con pruebas.

## Fase 3 — Lector NeoReader

- [ ] Chrome propio sobre `ReaderUI` o adaptador `services/reader.lua`.
- [ ] Barra superior/inferior mínima y sin animaciones.
- [ ] Progreso y marcadores con `ReaderStatus`/`ReaderBookmark`.
- [ ] Pruebas de cierre/reapertura, suspensión y persistencia de `DocSettings`.

## Fase 4 — Estadísticas, ajustes y tema completo

- [ ] `screens/progress.lua` sobre `ReaderStatistics`/`readerprogress.lua`.
- [ ] `screens/bookmarks.lua` sobre `ReaderBookmark`/`BookmarkBrowser`.
- [ ] `screens/settings.lua` editable sobre `TouchMenu`/`ConfigDialog`.
- [ ] Tokens de tema completos y componentes reutilizables.

## Fase 5 — Endurecimiento

- [ ] Medición de refrescos, tiempos y memoria en el PW5 real.
- [ ] Pruebas con `simpleui` desactivado y con otros plugins habituales.
- [ ] Adaptador de compatibilidad por versión de KOReader.
- [ ] Documentación de instalación, actualización y vuelta atrás.

## Fase 6 — Opcional: cambio de motor

Solo si el producto lo decide. La frontera `services/reader.lua` y el
adaptador actual permiten sustituir el motor sin reescribir toda la aplicación,
pero el coste real es alto (render, paginación, selección, anotaciones, caché,
E-Ink y migración de datos). Ver `docs/engine-port.md`.

**Decisión vigente:** no escribir un motor desde cero para el MVP. Si se busca
independencia, evaluar primero un adaptador a otro motor existente; ver
`docs/decisions/0001-motor-de-lectura.md`.
