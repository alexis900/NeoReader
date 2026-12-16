# Auditoría técnica de KOReader 2026.07.1 para NeoReader

| Campo | Valor |
|---|---|
| Proyecto | NeoReader |
| Fecha de auditoría | 2026-12-16 |
| Base auditada | KOReader `v2026.07.1` en `/mnt/us/koreader` |
| Dispositivo | Kindle PaperWhite 5 (`KindlePaperWhite5`), 1236 × 1648, 300 dpi |
| Método | Lectura remota por SSH en modo solo lectura; despliegue posterior de demo v0.1.0 con autorización |
| Alcance | Interfaz y reutilización del motor de lectura; sin NeoServer, backend ni sincronización |

## 1. Resumen ejecutivo

- **Se puede sustituir la interfaz de KOReader** manteniendo KOReader como
  host y motor.
- **No se sustituye el motor** en esta estrategia: `frontend/document/` y los
  módulos de lectura siguen siendo los de KOReader.
- **No hace falta un fork completo.** La opción más mantenible es un plugin
  (`NeoReader.koplugin`) con arquitectura modular propia y un punto de
  integración mínimo para el arranque en la Home.
- La propia instalación demuestra que es viable: `simpleui.koplugin` 3.2.0
  reemplaza la UI sin reemplazar el motor, aunque con un coste alto de
  monkeypatches que no conviene imitar.
- Se ha implementado y desplegado una **primera versión v0.1.0** visible en el
  Kindle: Home Neo B/N con datos reales de KOReader y pantalla de ajustes.

## 2. Hallazgos del entorno

- Versión real: `v2026.07.1` (`version.log`, `git-rev`).
- Dispositivo: `KindlePaperWhite5`, Linux 4.9.77-lab126, `armv7l`, MT8110.
- Framebuffer de KOReader: 1236 × 1648; `virtual_size` 1248 × 3296 por doble
  buffer/alineación. La referencia 1072 × 1448 no corresponde al espécimen.
- 38 plugins `*.koplugin`; `simpleui.koplugin` 3.2.0 activo inicialmente con
  `start_with = "homescreen_simpleui"` (210 Lua, 111 382 líneas, 14,8 MB).
- `settings.reader.lua` con `SSH_allow_no_password = true`.
- Memoria observada: `MemTotal: 485604 kB`, `MemAvailable: 187140 kB`.

## 3. Arquitectura real de KOReader

### Arranque

`reader.lua` carga `setupkoenv`, versión, ajustes globales, `Device`,
`CanvasContext`, `Bidi`, `UIManager` y decide entre `ReaderUI:showReader(file)`
o `FileManager:showFiles(...)` según argumentos, `lastfile` y `start_with`.
Después entra en `UIManager:run()`. Ver `docs/architecture.md`.

### Ventanas y navegación

No hay router: `UIManager` mantiene una pila de widgets (`show` línea 156,
`close` línea 215), despacha eventos (`sendEvent` 884, `broadcastEvent` 964),
fusiona regiones y refresca (`_refresh` 1122, `_repaint` 1220). `ReaderUI` y
`FileManager` son las apps de nivel superior. `Dispatcher` es un registro de
acciones, no un router.

### Widgets

Base `Widget` → `WidgetContainer` → `InputContainer`. Widgets reutilizables:
`Menu`, `BookList`, `FileChooser`, `TouchMenu`, `KeyValuePage`, `ConfigDialog`,
`TitleBar`, `ListView`, `Button`, `IconButton`, `TextBoxWidget`,
`InfoMessage`, `ConfirmBox`. Jerarquía y métodos en `docs/architecture.md`.

### Eventos

`Device.input` lee eventos y alimenta `GestureDetector`; `InputContainer`
resuelve zonas táctiles (`registerTouchZones`) y `ges_events`/`key_events`.
`UIManager` entrega `Event:new("Gesture", ...)` a la pila. Las zonas táctiles
se definen con proporciones de pantalla.

### Refresco E-Ink

`KindlePaperWhite5:init()` usa `ffi/framebuffer_mxcfb.lua` y
`_MTK_ToggleFastMode(true)`. `UIManager:_refresh` ordena modos
`a2 < fast < ui < partial < [ui] < [partial] < flashui < flashpartial < full`;
`partial` puede promoverse cada `FULL_REFRESH_COUNT`; `avoid_flashing_ui`
rebaja modos con flash.

### Plugins

`PluginLoader` descubre `*.koplugin`, carga `main.lua` (obligatorio) y `_meta.lua`
(convencional), añade el directorio al `package.path`, instancia el plugin con
`{ ui = self }` y envuelve handlers en `HandlerSandbox`.

### Biblioteca y lector

- Datos: `ReadCollection`, `ReadHistory`, `DocSettings`, `BookList`,
  `CoverBrowser`/`BookInfoManager`, `statistics.koplugin`.
- Lector: `ReaderUI` registra `ReaderView`, `ReaderRolling`/`ReaderPaging`,
  `ReaderBookmark`, `ReaderMenu`, etc.; `doShowReader()` abre con
  `DocumentRegistry:openDocument(file, provider)` y muestra el lector con
  `UIManager:show`.

## 4. Estrategia de integración

| Alternativa | Complejidad | Mantenibilidad | Compatibilidad | Acceso a internals | Actualizaciones | Veredicto |
|---|---|---|---|---|---|---|
| A. Plugin | Media / alta si se parchea core | Alta con hooks mínimos | Alta | Total, sin contrato | Media | **Recomendada** |
| B. App Lua independiente | Alta | Media-baja | Baja-media | Total con bootstrap propio | Media-baja | No ahora |
| C. Fork | Alta | Media-baja | Alta a corto plazo | Total | Baja | Solo si se toca el motor/ciclo de vida |

Recomendación: **plugin** con arquitectura modular, mínimo parcheo y una
frontera `services/reader.lua` (`docs/engine-port.md`) para no cerrar la puerta
a cambiar de motor en el futuro.

## 5. Auditoría de reutilización de interfaz

| Área | Reutilizar | Desarrollar |
|---|---|---|
| Home | `ReadHistory`, `ReadCollection`, `DocSettings`, `BookList`, widgets base | `screens/home.lua` |
| Biblioteca | `FileChooser`, `BookList`, `CoverBrowser`/`BookInfoManager` | Fachada/servicio y presentación Neo |
| Explorador | `FileManager`, `FileChooser`, `PathChooser`, `SortWidget` | Solo tema/retorno a Home |
| Colecciones | `ReadCollection`, lógica de `FileManagerCollection` | `screens/collections.lua` |
| Lector | `ReaderUI`, `ReaderView`, `ReaderRolling`/`ReaderPaging`, `ReaderBookmark`, `ReaderToc`, `ReaderStatus` | Chrome/tema y adaptador |
| Marcadores | `ReaderBookmark`, `BookmarkBrowser`, `DocSettings` | `screens/bookmarks.lua` |
| Estadísticas | `ReaderStatistics`, `readerprogress.lua`, `calendarview.lua` | `screens/progress.lua` |
| Ajustes | `TouchMenu`, `ConfigDialog`, `KeyValuePage` | Superficie Neo |

## 6. Arquitectura propuesta

```text
NeoReader.koplugin/
├── _meta.lua
├── main.lua
├── app.lua
├── navigation.lua
├── screens/{home,library,collections,reader,progress,bookmarks,settings}.lua
├── components/
├── theme/
├── services/{library,history,collections,docsettings,statistics,reader,refresh}.lua
└── utils/{logger,compat,geometry}.lua
```

Reglas: pantallas como widgets de `UIManager`; servicios sin UI; tema
centralizado; sin filtraciones de tipos de KOReader en la frontera del motor;
sin almacenes paralelos. Detalle en `docs/neoreader-design.md`.

## 7. E-Ink e identidad visual

- Sin animaciones ni transiciones decorativas.
- `ui`/`partial` por defecto; `full` explícito y justificado.
- Botones con `Screen:scaleBySize()` y proporciones de pantalla.
- Blanco/negro puro en chrome; grises y dithering solo en portadas/imágenes.
- Memoria: carga perezosa, `free()`, reutilizar cachés existentes.
- Identidad Neo: geometría simple, tipografía legible, jerarquía clara,
  iconografía consistente, sin apariencia de app móvil genérica.

## 8. Riesgos y seguridad

Riesgos principales: resolución/modelo discrepante, APIs internas sin contrato,
monkeypatches, ciclo de vida del lector, conflictos entre 38 plugins, refresco
E-Ink, memoria limitada, datos persistentes, licencia AGPLv3 de KOReader y
suspensión de red. Detalle en `docs/risks.md`.

Seguridad: SSH root sin contraseña es solo de desarrollo; no se versionan
secretos; sin backend/red en esta fase. Detalle en `docs/security.md`.

## 9. Plan incremental

- Fase 0: auditoría y documentación (completada).
- Fase 1: plugin, Home, ajustes y demo visible (completada en v0.1.0).
- Fase 2: biblioteca y colecciones propias.
- Fase 3: lector con chrome Neo y adaptador de motor.
- Fase 4: estadísticas, marcadores y ajustes editables.
- Fase 5: endurecimiento E-Ink/memoria/compatibilidad.
- Fase 6: opcional, cambio de motor si el producto lo decide.

Detalle en `docs/roadmap.md`.

## 10. Recomendación final

**Construir NeoReader como plugin de KOReader, con arquitectura modular propia,
reutilizando widgets y datos existentes y manteniendo intacto el motor de
lectura.** No se necesita un fork para sustituir la interfaz. Si más adelante
se decide cambiar de motor, la frontera `services/reader.lua` permite contener
el cambio en el adaptador y la pantalla de lectura, a costa de reimplementar la
experiencia de lectura.

## 11. Verificación de la primera versión v0.1.0

Implementación desplegada en `/mnt/us/koreader/plugins/NeoReader.koplugin` y
captura de pantalla en `docs/assets/neoreader-home.png`.

Evidencia del dispositivo:

```text
12/16/26-14:29:36 INFO  NeoReader: plugin initialized
12/16/26-14:29:39 INFO  NeoReader: home shown
12/16/26-14:29:42 INFO  NeoReader: screenshot /mnt/us/koreader/screenshots/neoreader-home.png ok
12/16/26-14:41:20 INFO  NeoReader: open settings
12/16/26-14:41:21 INFO  NeoReader: autostart toggled off
12/16/26-14:41:22 INFO  NeoReader: close settings
```

La captura muestra la Home NeoRenderer en 1236 × 1648 con:

- título y subtítulo;
- tarjeta “Continuar leyendo” con el último libro real de `ReadHistory` y su
  progreso desde `DocSettings`;
- botones “Abrir libro”, “Biblioteca” y “Ajustes”;
- contadores reales de historial y colecciones;
- pie con versión y resolución.

La pantalla de Ajustes (`docs/assets/neoreader-settings.png`) muestra
dispositivo, pantalla, versión del motor, tema y controles funcionales de
autoarranque y modo noche, además del botón “Volver”. El flujo Home → Ajustes →
toggle → Home se verificó con un tap sintético enviado con
`UIManager:sendEvent`, que atraviesa el mismo `Button`/`InputContainer` que un
toque real.

En la v0.2.0 se añadieron y capturaron las pantallas Biblioteca (con
`FileChooser`), Colecciones, Progreso y Marcadores en `docs/assets/`. La prueba
de apertura por SSH (`NEOREADER_OPEN_SCREEN`) confirmó que todas construyen y
se pintan sin errores en 1236 × 1648.
