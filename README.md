# NeoReader

- **Estado:** UI funcional `v0.2.0` desplegada y verificada en Kindle
- **Base:** KOReader `v2026.07.1` en Kindle PaperWhite 5 (`KindlePaperWhite5`)
- **Estrategia:** plugin de KOReader con arquitectura modular propia
- **Alcance actual:** Home, Biblioteca, Colecciones, Progreso, Marcadores y Ajustes; sin NeoServer, backend ni sincronización

NeoReader es la interfaz de usuario propia que se construye sobre el motor de
lectura de KOReader. La v0.2.0 sustituye la navegación periférica de KOReader
por pantallas propias en blanco y negro, reutilizando su motor, sus datos y sus
widgets.

## Vistas de la v0.2.0

### Home

![Home de NeoReader v0.2.0](docs/assets/neoreader-home.png)

Home en 1236 × 1648 con datos reales de KOReader: última lectura y progreso
(`ReadHistory` + `DocSettings`), contadores de historial y colecciones
(`ReadCollection`) y accesos a todas las secciones.

### Biblioteca

![Biblioteca de NeoReader v0.2.0](docs/assets/neoreader-library.png)

Reutiliza `FileChooser`/`BookList` de KOReader con filtro de documentos
soportados. Si `home_dir` está vacía, abre `/mnt/us/documents`.

### Colecciones

![Colecciones de NeoReader v0.2.0](docs/assets/neoreader-collections.png)

Lista las colecciones de `ReadCollection`; al pulsar una se abre su detalle con
los libros y se puede abrir cualquiera en el lector.

### Progreso

![Progreso de NeoReader v0.2.0](docs/assets/neoreader-progress.png)

Muestra el historial reciente con el porcentaje leído de cada libro desde
`DocSettings`; pulsar un libro lo abre.

### Marcadores

![Marcadores de NeoReader v0.2.0](docs/assets/neoreader-bookmarks.png)

Resume las anotaciones guardadas en `DocSettings` para los libros del
historial; pulsar un libro con anotaciones lo abre.

### Ajustes

![Ajustes de NeoReader v0.2.0](docs/assets/neoreader-settings.png)

Información del dispositivo, pantalla, motor y tema, con controles funcionales
para activar/desactivar el autoarranque de NeoReader y el modo noche, además
del botón Volver.

La UI inglesa se puede ver en `docs/assets/neoreader-home-en.png`; por defecto
sigue el ajuste `language` de KOReader.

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
| [ADR 0001: motor de lectura](docs/decisions/0001-motor-de-lectura.md) | Por qué no escribir un motor desde cero y cuándo reconsiderarlo |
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

## Instalación en el Kindle (desarrollo)

El plugin se copia en `/mnt/us/koreader/plugins/NeoReader.koplugin`. En la demo
se usa `start_with = "filemanager"` y `simpleui` desactivado en
`plugins_disabled`. El arranque de la Home se hace en `onShow` de `FileManager`
y la apertura de un libro delega en `ReaderUI:showReader`.

La configuración modificada se respalda antes de cambiar en
`/mnt/us/koreader/settings.reader.lua.pre-neoreader`.

## Reglas y licencia

Las reglas de trabajo están en [AGENTS.md](AGENTS.md); los cambios en
[CHANGELOG.md](CHANGELOG.md). Licencia pendiente de decisión: KOReader es
AGPLv3 (`reader.lua`) y este repositorio no incorpora código de KOReader.
