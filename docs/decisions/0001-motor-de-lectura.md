# ADR 0001 — Motor de lectura: reutilizar KOReader o escribir uno desde cero

- **Estado:** superada por ADR 0002 (decisión explícita de motor propio Rust)
  para la evolución del motor; se conserva como evaluación histórica
- **Fecha:** 2026-12-16
- **Contexto:** NeoReader v0.1.0 sobre KOReader `v2026.07.1` en Kindle PaperWhite 5
- **Relacionado:** `docs/engine-port.md`, `docs/risks.md`, `docs/roadmap.md`

## Contexto

NeoReader ya tiene una primera versión funcional como plugin de KOReader:
Home en blanco y negro, apertura de libro mediante `ReaderUI:showReader`,
datos de `ReadHistory`/`DocSettings`/`ReadCollection` y Ajustes.

La pregunta abierta es si conviene **escribir un motor de lectura desde cero**
en lugar de seguir usando el motor de KOReader. Hay que distinguir dos cosas:

1. **Interfaz propia:** es lo que ya se está construyendo. Sustituye la capa de
   presentación y navegación, no el motor.
2. **Motor propio:** implicaría implementar o integrar de nuevo todo lo que hay
   debajo de la interfaz: apertura de formatos, maquetación, render, paginación,
   entrada, caché, anotaciones, etc.

## Evidencia del alcance actual

En KOReader `v2026.07.1`, el motor y su soporte no son un único archivo:

- `frontend/document/` contiene `document.lua`, `documentregistry.lua`,
  `credocument.lua`, `pdfdocument.lua`, `djvudocument.lua`, `canvascontext.lua`,
  `doccache.lua`, `koptinterface.lua`, entre otros.
- `frontend/apps/reader/modules/` contiene la lógica de lectura y su interfaz:
  `readerview.lua`, `readerrolling.lua`, `readerpaging.lua`, `readerzooming.lua`,
  `readerbookmark.lua`, `readerhighlight.lua`, `readertoc.lua`,
  `readersearch.lua`, `readerstatus.lua`, `readerfooter.lua`, etc.
- `ffi/` contiene la integración con framebuffer/BlitBuffer/entrada y las
  librerías nativas (`framebuffer_mxcfb.lua`, `blitbuffer.lua`, `mupdf.lua`,
  entre otras).
- `UIManager`, `Device.input` y `GestureDetector` resuelven ventanas, eventos,
  zonas táctiles, suspensión y refresco E-Ink.
- La persistencia de lectura ya existe: `DocSettings`, `ReadHistory`,
  `ReadCollection`, `statistics.sqlite3` y anotaciones.

La Home v0.1.0 ya demuestra que se puede reemplazar la capa de UI sin tocar
`credocument.lua`, `pdfdocument.lua`, `ReaderView`, `ReaderRolling` ni
`ReaderPaging`.

## Opciones evaluadas

### A. Mantener KOReader como motor (recomendada)

NeoReader sigue siendo plugin y usa `ReaderUI`/`DocumentRegistry` detrás de
`services/reader.lua`.

- **Ventajas:** funcionalidad de lectura ya resuelta, formatos y ajustes
  existentes, integración con el Kindle ya probada, entrega rápida, menos
  riesgo de regresiones, se conserva el ecosistema de datos.
- **Costes:** dependencia de APIs internas de KOReader, licencia AGPLv3,
  evolución ligada a upstream y necesidad de una frontera para no acoplar las
  pantallas.
- **Esfuerzo:** bajo/medio para continuar; el trabajo está en la UI, no en el
  motor.

### B. Integrar otro motor existente detrás de un adaptador

No sería un motor “de 0”: se encapsularía otro motor o conjunto de librerías
detrás de `services/reader.lua`.

- **Ventajas:** permite salir de KOReader sin reescribir desde cero; la UI,
  tema y navegación pueden sobrevivir; se puede evaluar calidad de render,
  formatos y licencia por separado.
- **Costes:** alto; hay que implementar el adaptador, el render en
  `BlitBuffer`, paginación/gestión de páginas, selección, anotaciones, TOC,
  búsqueda, caché, persistencia y pruebas en el PaperWhite 5.
- **Esfuerzo:** alto y acotado; solo tiene sentido si NO se quiere seguir
  usando KOReader como dependencia.

### C. Escribir un motor propio desde cero

Implicaría decidir e implementar, como mínimo:

| Capa | Qué habría que construir |
|---|---|
| Formatos | Apertura y parsing de EPUB, PDF, DjVu, TXT/HTML y formatos adicionales que se quieran soportar |
| Maquetación | CSS/EPUB, fuentes, shaping, kerning, ligaduras, guiones, márgenes, columnas, imágenes |
| Render | Pintado en `BlitBuffer`/framebuffer, escalado, rotación, zoom, selección de texto |
| Navegación | Paginación, scroll, cambios de tamaño/rotación, TOC, búsqueda, enlaces |
| Interacción | Zonas táctiles, gestos, resaltados, notas, diccionario, copiar texto |
| Persistencia | Posición, progreso, marcadores, anotaciones, ajustes por libro, historial |
| Rendimiento | Caché de páginas, carga diferida, memoria en un equipo de ~485 MB |
| E-Ink | Waveforms, refresco parcial/completo, ghosting, sincronización con el driver |
| Integración | Entrada táctil, suspensión/reanudación, rotación, batería, frontlight |
| Calidad | Compatibilidad de libros reales, casos límite, regresiones, pruebas de dispositivo |

- **Ventajas:** control total, independencia de KOReader y de su licencia,
  posibilidad de optimizar para una única UI y dispositivo.
- **Costes:** muy altos; es un producto de lectura completo, no una pantalla.
  Los casos límite de EPUB/PDF/CSS/fuentes y el rendimiento E-Ink consumen
  mucho más esfuerzo que la interfaz; además hay que mantenerlo y asegurarlo.
- **Esfuerzo:** muy alto; no es compatible con el objetivo de una primera
  versión funcional en el corto plazo.

## Decisión

**No escribir un motor de lectura desde cero para el MVP de NeoReader.**

La dirección recomendada es:

1. Mantener KOReader como motor y host en el corto/medio plazo.
2. Poner toda dependencia del lector detrás de `services/reader.lua` y su
   adaptador, tal como define `docs/engine-port.md`.
3. No filtrar tipos de `Document`, `ReaderUI` o `ReaderView` a las pantallas de
   NeoReader.
4. Si en el futuro se quiere independencia del motor, evaluar primero **un
   adaptador a otro motor existente** (opción B) antes de comprometerse con un
   motor propio (opción C).
5. Un motor propio solo se reconsidera con una decisión explícita y un equipo
   dedicado; no debe ser una optimización prematura de la UI.

## Cuándo se reconsideraría

Solo si aparecen uno o varios de estos disparadores:

- requisito legal/de licencia que impida distribuir con KOReader/AGPLv3;
- necesidad de un formato o función que ningún motor disponible cubra;
- objetivo de producto de un lector completamente independiente de KOReader;
- equipo y calendario suficientes para mantener un motor de formato/render;
- medición real de que el motor actual impide alcanzar el rendimiento o la
  experiencia E-Ink objetivo.

## Consecuencias

- El roadmap mantiene el lector sobre KOReader en las fases inmediatas.
- La frontera `services/reader.lua` es obligatoria antes de añadir la pantalla
  de lectura propia.
- Las tareas de UI (Home, biblioteca, colecciones, ajustes, tema) no dependen
  del debate sobre el motor.
- El repositorio no incorpora código de motor propio en esta iteración.
