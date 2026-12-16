# NeoReader

- **Estado:** UI funcional `v0.2.0` en Kindle + motor propio Rust `0.1.0`
- **Base:** KOReader `v2026.07.1` en Kindle PaperWhite 5 (`KindlePaperWhite5`)
- **Estrategia:** plugin de KOReader para la UI; motor de lectura Rust propio en `engine/`
- **Alcance actual:** Home, Biblioteca, Colecciones, Progreso, Marcadores y Ajustes; motor TXT/HTML/EPUB con paginación y render E-Ink propio; sin NeoServer, backend ni sincronización

NeoReader es una interfaz de usuario propia para Kindle con un motor de lectura
propio en Rust. La UI v0.2.0 sustituye la navegación periférica de KOReader por
pantallas en blanco y negro, reutilizando sus datos y widgets. El motor
`neoreader-engine 0.1.0` ya lee TXT/HTML/EPUB, pagina y renderiza páginas de
8 bits sin usar KOReader, crengine ni MuPDF.

## Motor de lectura Rust 0.1.0

- Ruta: `engine/` (workspace Cargo).
- Formatos: TXT, HTML/XHTML y EPUB sin DRM.
- Propio: parser TXT/HTML/EPUB, layout, paginación, composición de glifos en
  bitmap de 8 bits y salida PGM.
- Dependencias mínimas: `fontdue` (rasterizado TrueType) y `zip` (ZIP/DEFLATE).
- Verificado en el Kindle con binario estático ARMv7 (`musleabihf`):
  `El motor propio de NeoReader`, 306 palabras, 14 bloques, 2 páginas de
  1236×1648 (21 y 15 líneas), renderizadas a PGM en el dispositivo.
- Documentación: [docs/engine.md](docs/engine.md) y
  [ADR 0002](docs/decisions/0002-motor-rust-desde-cero.md).

```bash
cargo test --workspace
cargo run --release -p neoreader-engine -- info engine/examples/sample.epub
cargo run --release -p neoreader-engine -- render engine/examples/sample.epub --page 1 --out page-001.pgm
```

## Vistas de la v0.2.0

Las capturas de verificación se conservan en local en `docs/assets/` y no se
suben al repositorio por el momento.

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

## Hallazgos que condicionan el diseño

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
| [Motor Rust 0.1.0](docs/engine.md) | Arquitectura, formatos, layout, render, CLI, verificación y build ARMv7 |
| [ADR 0001: motor de lectura](docs/decisions/0001-motor-de-lectura.md) | Evaluación histórica anterior a la decisión de motor propio |
| [ADR 0002: motor Rust](docs/decisions/0002-motor-rust-desde-cero.md) | Decisión de crear el motor propio Rust 0.1.0 |
| [Reutilización de interfaz](docs/ui-reuse.md) | Home, biblioteca, explorador, colecciones, lector, marcadores, estadísticas y ajustes |
| [Diseño de NeoReader](docs/neoreader-design.md) | Estructura modular propuesta, servicios y router |
| [E-Ink](docs/eink.md) | Refresco parcial, memoria, animaciones y navegación rápida |
| [Identidad visual](docs/visual-identity.md) | Tema Neo minimalista, geometría, tipografía e iconografía B/N |
| [i18n](docs/i18n.md) | Catálogos ES/EN, detección desde KOReader y cómo añadir idiomas |
| [Riesgos técnicos](docs/risks.md) | Riesgos de versión, parcheo, plugins, memoria, licencia y seguridad |
| [Roadmap](docs/roadmap.md) | Plan incremental y estado de la v0.2.0 |
| [Seguridad](docs/security.md) | Restricciones, hallazgos y cambios de la demo |
| [Auditoría completa](docs/audits/koreader-2026.07.1.md) | Informe técnico y verificación |

## Estructura del plugin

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
├── src/               # book, markup, layout, render, error, lib, main
└── tests/
```

## Instalación en el Kindle (desarrollo)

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
