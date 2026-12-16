# Diseño técnico de NeoReader

Arquitectura modular propuesta para la fase de plugin, adaptada a las
convenciones reales de KOReader. No se implementa todavía.

## 1. Estructura propuesta

```text
/mnt/us/koreader/plugins/NeoReader.koplugin/
├── _meta.lua                  # metadatos del plugin (convencional)
├── main.lua                   # obligatorio: entrada PluginLoader; devuelve WidgetContainer
├── app.lua                    # bootstrap/estado de NeoReader
├── navigation.lua             # router/pila de pantallas sobre UIManager
├── screens/
│   ├── home.lua               # pantalla nueva
│   ├── library.lua            # fachada de biblioteca
│   ├── collections.lua        # colecciones
│   ├── reader.lua             # integración/envoltorio del lector
│   ├── progress.lua           # progreso/estadísticas
│   ├── bookmarks.lua          # marcadores/anotaciones
│   └── settings.lua           # ajustes NeoReader + ajustes nativos
├── components/
│   ├── topbar.lua
│   ├── bottombar.lua
│   ├── listrow.lua
│   ├── covertile.lua
│   └── ...
├── theme/
│   ├── tokens.lua             # colores B/N, tipografía, espaciados, radios, grosores
│   ├── fonts.lua
│   ├── icons.lua
│   └── layout.lua
├── services/
│   ├── library.lua            # adaptador sobre DocumentRegistry/BookList/BookInfoManager
│   ├── history.lua            # adaptador sobre ReadHistory
│   ├── collections.lua        # adaptador sobre ReadCollection
│   ├── docsettings.lua        # adaptador sobre DocSettings
│   ├── statistics.lua         # adaptador sobre ReaderStatistics
│   ├── reader.lua             # puerto de lectura (ver docs/engine-port.md)
│   ├── refresh.lua            # política E-Ink centralizada
│   └── ...                    # adaptadores de motor si se añaden después
└── utils/
    ├── logger.lua
    ├── compat.lua             # comprobación de versión/APIs
    └── geometry.lua
```

### Convenciones de KOReader aplicables

- `PluginLoader` busca directorios terminados en `.koplugin` y exige
  `main.lua`; `_meta.lua` es convencional/opcional.
- El directorio del plugin se añade a `package.path`/`package.cpath`, por lo que
  los módulos internos se cargan con `require("app")`,
  `require("screens/home")`, etc.
- `main.lua` debe devolver un widget/plugin (`WidgetContainer`) que
  `FileManager`/`ReaderUI` instancian con `{ ui = self }`.
- Los handlers de eventos se registran como métodos `on<Evento>` y son
  envueltos por el `HandlerSandbox` del `PluginLoader`.

## 2. Responsabilidades

### `main.lua`

Entrada mínima: registra el plugin, conecta con `app.lua`, añade el menú o la
acción de arranque y delega. No contiene lógica de pantallas.

### `app.lua`

Estado de sesión de NeoReader: inicialización perezosa de servicios, registro
de acciones, punto de entrada a la Home y coordinación de ciclo de vida
(cierre, suspensión, reanudación). Debe tolerar que KOReader cree una instancia
del plugin en contextos distintos (`FileManager`/`ReaderUI`).

### `navigation.lua`

Router/pila propio de pantallas **sobre** `UIManager`:

- abrir/cerrar pantallas con `UIManager:show`/`UIManager:close`;
- back lógico y navegación entre Home/biblioteca/colecciones/ajustes;
- evitar animaciones y transiciones decorativas;
- no duplicar la pila de ventanas de `UIManager`, solo modelar la navegación
  de NeoReader.

### `screens/*`

Cada pantalla es un `InputContainer`/`WidgetContainer` que se muestra con
`UIManager:show`. Consume servicios y componentes; no accede directamente a
SQLite, archivos de settings ni clases internas del motor.

### `components/*`

Solo componentes visuales o de interacción que KOReader no cubra. Envoltorios
finos sobre `Button`, `IconButton`, `TitleBar`, `Menu`, `BookList`,
`FileChooser`, `ListView`, `TouchMenu`, `ConfigDialog`, `KeyValuePage`,
`ConfirmBox` e `InfoMessage` cuando haga falta aplicar el tema NeoReader.

### `theme/*`

Tokens centralizados: colores, fuentes, tamaños, espaciados, bordes, iconos.
Ninguna pantalla hardcodea colores o píxeles.

### `services/*`

- `library.lua`: biblioteca y metadatos sobre `BookList`, `BookInfoManager` y
  portadas; apertura de documentos.
- `history.lua`: historial sobre `ReadHistory`.
- `collections.lua`: colecciones sobre `ReadCollection`.
- `docsettings.lua`: ajustes/metadatos por documento sobre `DocSettings`.
- `statistics.lua`: sobre `ReaderStatistics`, `readerprogress.lua` y
  `calendarview.lua`.
- `reader.lua`: puerto de lectura y adaptador KOReader; ver
  `docs/engine-port.md`.
- `refresh.lua`: encapsula modos y regiones de refresco; `ui`/`partial` por
  defecto, `full` explícito.

### `utils/*`

- `compat.lua`: comprobación de versión de KOReader y disponibilidad de APIs.
- `logger.lua`: logging con prefijo NeoReader.
- `geometry.lua`: cálculos dependientes de `Screen`/`scaleBySize`.

## 3. Integración con KOReader

Fase 1:

1. NeoReader se carga como plugin por `PluginLoader`.
2. Home y pantallas periféricas se muestran con `UIManager`.
3. Biblioteca reutiliza `FileChooser`/`BookList`/`CoverBrowser` y servicios de
   datos.
4. Al abrir un libro, `services/reader.lua` llama a `ReaderUI:showReader(file)`
   (o al adaptador que corresponda) para conservar el motor.
5. Al volver del lector, NeoReader recupera su Home y actualiza historial desde
   los módulos de KOReader.

Para el arranque directo en Home, `reader.lua` no tiene hoy un hook nativo. Se
debe elegir una de estas opciones mínimas y documentarla antes de implementar:

- un hook de arranque upstreamable en `reader.lua`/`FileManager`, o
- un parche pequeño y aislado que muestre la Home de NeoReader al iniciar,
- o un fork mínimo solo si ninguna de las anteriores se mantiene.

No se adoptan cadenas de parches de clases como las de `simpleui.koplugin`.

## 4. Datos y persistencia

- Ajustes globales: `G_reader_settings`/`luasettings` mientras se reutilice
  KOReader.
- Ajustes por libro, marcadores y anotaciones: `DocSettings`.
- Historial: `ReadHistory`.
- Colecciones: `ReadCollection`.
- Estadísticas: `statistics.koplugin`/`statistics.sqlite3`.
- Caché de metadatos y portadas: `BookList`/`BookInfoManager`.
- No se crean almacenes paralelos en la fase 1. Si el adaptador de motor
  cambia, la migración se diseña en `services/`.

## 5. Flujo de navegación propuesto

```text
Arranque KOReader
   └─ hook mínimo de arranque
        └─ NeoReader Home
             ├─ Continuar leyendo → services/reader → ReaderUI/DocumentRegistry
             ├─ Biblioteca       → FileChooser/BookList/CoverBrowser
             ├─ Colecciones      → ReadCollection + UI Neo
             ├─ Progreso         → ReaderStatistics/readerprogress/calendarview
             ├─ Marcadores       → ReaderBookmark/BookmarkBrowser + UI Neo
             └─ Ajustes          → TouchMenu/ConfigDialog/KeyValuePage + tema Neo
```

## 6. Diagrama de componentes de NeoReader

```mermaid
flowchart TD
    MAIN["main.lua"] --> APP["app.lua"]
    APP --> NAV["navigation.lua"]
    NAV --> SCREENS["screens/*"]
    SCREENS --> COMP["components/*"]
    SCREENS --> THEME["theme/*"]
    SCREENS --> SVC["services/*"]
    SVC --> DATA["ReadHistory / ReadCollection / DocSettings / BookList / ReaderStatistics"]
    SVC --> READER["services/reader.lua"]
    READER --> ADP["adaptador KOReader: ReaderUI / DocumentRegistry / ReaderView"]
    ADP --> ENGINE["frontend/document + apps/reader/modules"]
    APP --> UIM["UIManager"]
    SCREENS --> UIM
    SCREENS --> WIDGETS["Widgets KOReader reutilizados"]
    WIDGETS --> UIM
    SVC --> REFRESH["services/refresh.lua"]
    REFRESH --> UIM
```

## 7. Reglas de implementación futuras

- Las pantallas no llaman a `ReaderUI` ni a `DocumentRegistry` directamente;
  solo a `services/reader.lua`.
- Los servicios no conocen widgets ni detalles de layout.
- Los componentes no acceden a disco, SQLite ni ajustes globales.
- Todo acceso a APIs internas pasa por `utils/compat.lua` o por un adaptador.
- Cualquier módulo nuevo debe poder liberar sus widgets con `free()` al cerrarse.
- Sin red, sin backend y sin NeoServer en esta fase.
