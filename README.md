# NeoReader

- **Estado:** primera versión visible `v0.1.0` desplegada y verificada en Kindle
- **Base:** KOReader `v2026.07.1` en Kindle PaperWhite 5 (`KindlePaperWhite5`)
- **Estrategia:** plugin de KOReader con arquitectura modular propia
- **Alcance actual:** Home Neo B/N + Ajustes; sin NeoServer, backend ni sincronización

NeoReader es la interfaz de usuario propia que se construye sobre el motor de
lectura de KOReader. La fase 0 documento la arquitectura real y las
alternativas; la fase 1 materializa una primera versión funcional del plugin.

## Vista de la v0.1.0

![Home de NeoReader v0.1.0](docs/assets/neoreader-home.png)

La Home se renderiza en el Kindle PaperWhite 5 (1236 × 1648, 300 dpi) con
datos reales de KOReader: última lectura y progreso (`ReadHistory` +
`DocSettings`), contadores de historial y colecciones (`ReadCollection`).

La pantalla de Ajustes permite consultar dispositivo, pantalla, versión del
motor y tema, además de activar/desactivar el autoarranque de NeoReader:

![Ajustes de NeoReader v0.1.0](docs/assets/neoreader-settings.png)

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
  como precedente y riesgo. Para la demo v0.1.0 se desactiva temporalmente para
  evitar que ambas interfaces compitan por el arranque.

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
| [Riesgos técnicos](docs/risks.md) | Riesgos de versión, parcheo, plugins, memoria, licencia y seguridad |
| [Roadmap](docs/roadmap.md) | Plan incremental y estado de la v0.1.0 |
| [Seguridad](docs/security.md) | Restricciones, hallazgos y cambios de la demo |
| [Auditoría completa](docs/audits/koreader-2026.07.1.md) | Informe técnico y verificación de la v0.1.0 |

## Estructura del plugin

```text
NeoReader.koplugin/
├── _meta.lua
├── main.lua
├── app.lua
├── screens/
│   ├── home.lua
│   └── settings.lua
├── services/
│   └── home.lua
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
