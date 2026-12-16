# Arquitectura real de KOReader 2026.07.1

Base: KOReader `v2026.07.1` instalado en `/mnt/us/koreader`.

## 1. Estructura de directorios

```text
/mnt/us/koreader/
├── reader.lua                 # entrada Lua; shebang #!./luajit
├── setupkoenv.lua             # package.path/cpath y loadlib
├── datastorage.lua            # rutas de datos: settings, cache, plugins...
├── version.lua / version.log  # versión y modelo
├── koreader.sh                # lanzador de dispositivo
├── luajit                     # intérprete
├── frontend/
│   ├── device.lua
│   ├── device/                # Kindle, Kobo, Android, input, powerd...
│   ├── document/              # document.lua, credocument.lua,
│   │                          # pdfdocument.lua, djvudocument.lua,
│   │                          # documentregistry.lua, canvascontext.lua
│   ├── ui/
│   │   ├── uimanager.lua
│   │   ├── event.lua
│   │   ├── geometry.lua
│   │   ├── font.lua
│   │   ├── trapper.lua
│   │   ├── widget/            # Button, Menu, BookList, TouchMenu...
│   │   └── widget/container/  # WidgetContainer, InputContainer...
│   ├── apps/
│   │   ├── filemanager/       # FileManager y módulos de biblioteca
│   │   └── reader/            # ReaderUI y módulos del lector
│   ├── readcollection.lua
│   ├── readhistory.lua
│   ├── docsettings.lua
│   ├── pluginloader.lua
│   └── dispatcher.lua
├── plugins/                   # 38 directorios *.koplugin
├── settings.reader.lua        # ajustes globales
├── settings/                  # ajustes por plugin, SQLite de stats/covers
└── ffi/                       # framebuffer, blitbuffer, input, mxcfb...
```

`setupkoenv.lua` fija:

```lua
package.path =
    "common/?.lua;frontend/?.lua;plugins/exporter.koplugin/?.lua;" ..
    package.path
```

y añade `common/?.so` y `common/?.dll` a `package.cpath`.

## 2. Punto de entrada e inicialización

El punto de entrada Lua es `/mnt/us/koreader/reader.lua`. El proceso observado
en el dispositivo es `./luajit ./reader.lua`.

Secuencia de `reader.lua`:

1. `require("setupkoenv")`.
2. Aplica parches de usuario tempranos con `userpatch`.
3. Carga versión con `require("version")`.
4. Abre los ajustes globales:
   - `G_defaults = require("luadefaults"):open()`
   - `G_reader_settings = require("luasettings"):open(DataStorage:getDataDir().."/settings.reader.lua")`
5. Inicializa el dispositivo con `require("device")`.
6. Inicializa `CanvasContext` (`document/canvascontext`) con `Device`.
7. Configura `Bidi` y fuentes.
8. Carga `UIManager`.
9. Decide qué aplicación mostrar:
   - archivo: `ReaderUI:showReader(file)`
   - directorio: `FileManager:showFiles(directory)`
   - sin argumentos: lee `lastfile` y `start_with`.
10. Ejecuta `UIManager:run()`.
11. Al salir, aplica parches de salida y llama a `Device:exit()`.

Valores nativos de `start_with` que entiende `reader.lua`: `last`, `history`,
`favorites`, `folder_shortcuts`; por defecto, `filemanager`. Un valor como
`homescreen_simpleui` solo funciona porque el plugin `simpleui` parchea
`FileManager`/`FileChooser` para abrir su propia pantalla.

### `datastorage.lua`

Define las carpetas de datos (`DataStorage:getDataDir()`):

- `cache`
- `clipboard`
- `data`
- `history` (legado)
- `ota`
- `plugins`
- `screenshots`
- `settings`
- `styletweaks`
- `docsettings` / `hashdocsettings` (bajo demanda)

En este Kindle el directorio efectivo de datos es `/mnt/us/koreader`.

## 3. Gestión de ventanas y pantallas

El gestor central es `frontend/ui/uimanager.lua`.

| Método | Línea | Responsabilidad |
|---|---:|---|
| `UIManager:show(widget, ...)` | 156 | Apila el widget en `_window_stack`, lo marca sucio y lo muestra |
| `UIManager:close(widget, ...)` | 215 | Emite `FlushSettings` y `CloseWidget`, lo quita de la pila y repinta lo descubierto |
| `UIManager:setDirty(...)` | 581 | Encola repintado/refresco |
| `UIManager:sendEvent(event)` | 884 | Propaga un evento de arriba abajo; los `toast` no cortan la propagación |
| `UIManager:broadcastEvent(event)` | 964 | Entrega a todos los widgets de la pila |
| `UIManager:_refresh(...)` | 1122 | Fusiona regiones y decide el modo de refresco |
| `UIManager:_repaint()` | 1220 | Pinta widgets sucios y ejecuta refrescos |
| `UIManager:handleInput()` | 1459 | Bucle de espera de eventos, tareas programadas y ZMQ |
| `UIManager:run()` | 1579 | Bucle principal |

No existe un router de pantallas en KOReader. La navegación nativa es una pila
de widgets:

- `ReaderUI` y `FileManager` son las dos aplicaciones/widgets de nivel superior.
- `ReaderUI:showReader(file)` abre el lector (`readerui.lua:616`).
- `ReaderUI:showFileManager(...)` vuelve al gestor de archivos (`readerui.lua:581`).
- `FileManager:openFile(file)` abre un documento (`filemanager.lua:1614`).
- `UIManager` mantiene la pila, pero no define rutas, historial de navegación ni
  transiciones.

`frontend/dispatcher.lua` no es un router: es un registro de acciones y
perfiles que despacha eventos (`Dispatcher:registerAction`,
`Dispatcher:execute`). Sirve para atajos y gestos, no para gestionar pantallas.

## 4. Sistema de widgets

Clases base:

- `frontend/ui/widget/widget.lua`: `Widget`, `Widget:extend`, `Widget:new`,
  `paintTo`, `getSize`.
- `frontend/ui/widget/container/widgetcontainer.lua`: `WidgetContainer`;
  contiene hijos, propaga eventos, pinta y libera con `free`.
- `frontend/ui/widget/container/inputcontainer.lua`: `InputContainer`; añade
  teclado, zonas táctiles y gestos.
- `frontend/ui/event.lua`: un `Event` se despacha al método
  `"on" .. event.name`.

Jerarquía relevante:

```text
Widget
└── WidgetContainer
    ├── InputContainer
    │   ├── Button
    │   ├── IconButton
    │   ├── ListView
    │   ├── TextBoxWidget
    │   └── MenuItem / TouchMenuItem / KeyValueItem
    ├── FocusManager
    │   ├── Menu (menu.lua:583)
    │   │   └── BookList (booklist.lua:11)
    │   │       └── FileChooser (filechooser.lua:18)
    │   ├── TouchMenu (touchmenu.lua:457)
    │   ├── KeyValuePage (keyvaluepage.lua:284)
    │   └── ConfigDialog (configdialog.lua:863)
    ├── TitleBar (titlebar.lua:20; OverlapGroup)
    └── FrameContainer, HorizontalGroup, VerticalGroup, etc.
```

Widgets reutilizables:

| Widget | Archivo | Uso |
|---|---|---|
| `Menu` | `frontend/ui/widget/menu.lua` | Listas paginadas con ítems, hold, búsqueda y menú contextual |
| `BookList` | `frontend/ui/widget/booklist.lua` | Extiende `Menu`; caché de libros y estados |
| `FileChooser` | `frontend/ui/widget/filechooser.lua` | Extiende `BookList`; navegación de archivos/carpetas |
| `TouchMenu` | `frontend/ui/widget/touchmenu.lua` | Menús jerárquicos táctiles |
| `KeyValuePage` | `frontend/ui/widget/keyvaluepage.lua` | Listas clave/valor multipágina |
| `ConfigDialog` | `frontend/ui/widget/configdialog.lua` | Ajustes por pestañas/paneles |
| `TitleBar` | `frontend/ui/widget/titlebar.lua` | Barra superior con título, subtítulo e iconos |
| `ListView` | `frontend/ui/widget/listview.lua` | Lista paginada reutilizable |
| `Button` / `IconButton` | `frontend/ui/widget/button.lua`, `iconbutton.lua` | Botones táctiles |
| `TextBoxWidget` | `frontend/ui/widget/textboxwidget.lua` | Texto con ajuste de línea |
| `InfoMessage` / `ConfirmBox` | `frontend/ui/widget/infomessage.lua`, `confirmbox.lua` | Mensajes y confirmaciones |

## 5. Eventos táctiles, gestos y teclado

Flujo:

1. `frontend/device/input.lua` lee los eventos de entrada y alimenta
   `GestureDetector` (`Input:waitEvent`, `handleTouchEv`, etc.).
2. `frontend/device/gesturedetector.lua` implementa la máquina de estados:
   `tap`, `hold`, `pan`, `swipe`, `pinch`, `spread`, `double_tap`,
   `two_finger_tap`, `two_finger_swipe`, etc.
3. `InputContainer:onGesture` recorre primero las zonas táctiles de
   `_ordered_touch_zones` y después `ges_events`.
4. Si un handler devuelve `true`, el evento se considera consumido.
5. `UIManager:handleInput` convierte los eventos en
   `Event:new("Gesture", ...)` y los entrega a los widgets de la pila.

`InputContainer` ofrece:

- `registerTouchZones(zones)` con `screen_zone` en proporciones (`ratio_x`,
  `ratio_y`, `ratio_w`, `ratio_h`).
- `updateTouchZonesOnScreenResize(new_screen_dimen)`.
- `key_events` y `ges_events`.
- `setIgnoreTouchInput`.

## 6. Gestión del refresco E-Ink

En `KindlePaperWhite5:init()` (`device/kindle/device.lua:1756-1771`) se instancia
`ffi/framebuffer_mxcfb.lua` y se activa:

```lua
self.screen:_MTK_ToggleFastMode(true)
```

para evitar que el driver promueva refrescos a modos más lentos.

Modos de `UIManager:_refresh` por prioridad:

```text
a2 < fast < ui < partial < [ui] < [partial] < flashui < flashpartial < full
```

Comportamiento verificado:

- Las regiones que se solapan se combinan; gana el modo de mayor prioridad.
- `partial` puede promoverse automáticamente cada `FULL_REFRESH_COUNT` a
  `flashui` (si hay región) o `full` (sin región).
- `avoid_flashing_ui` rebaja `flashui`/`flashpartial` a `ui`/`partial`.
- `ffi/framebuffer.lua` expone la API (`refreshFull`, `refreshPartial`,
  `refreshUI`, `refreshFast`, `refreshA2`, etc.).
- `ffi/framebuffer_mxcfb.lua` implementa las variantes MTK/Kindle
  (`refreshPartialImp`, `refreshUIImp`, `refreshFullImp`, `refreshFastImp`,
  `refreshA2Imp`; líneas 779-810 y 586-661).

## 7. Plugins

`frontend/pluginloader.lua`:

| Función | Línea | Responsabilidad |
|---|---:|---|
| `PluginLoader:_discover()` | 174 | Busca directorios `*.koplugin` en `plugins/` y rutas extra |
| `PluginLoader:_load(t)` | 231 | Ejecuta `main.lua` con `dofile` y carga `_meta.lua` opcional |
| `PluginLoader:loadPlugins()` | 273 | Carga y ordena plugins por ruta |
| `PluginLoader:createPluginInstance(plugin, attr)` | 479 | Instancia el plugin con `{ ui = self }` |
| `PluginLoader:getPluginInstance(name)` | 573 | Obtiene la instancia ya cargada |

Detalles verificados:

- Un plugin debe tener `main.lua`; `_meta.lua` es convencional/opcional.
- El directorio del plugin se añade a `package.path` y `package.cpath`
  (`_load` líneas 242-243; `loadPlugins` líneas 284-285).
- Los handlers de eventos se envuelven con `HandlerSandbox` para aislar errores
  (`sandboxPluginEventHandlers`, línea 158).
- El plugin se instancia desde `FileManager` o `ReaderUI` con `{ ui = self }`.
- Puede registrarse en el menú con `self.ui.menu:registerToMainMenu(self)` y
  registrar acciones con `Dispatcher:registerAction(...)`.

Plugins observados (38): `SSH`, `archiveviewer`, `autodim`, `autostandby`,
`autosuspend`, `autoturn`, `autowarmth`, `batterystat`, `bookshortcuts`,
`calibre`, `cloudstorage`, `coverbrowser`, `coverimage`, `docsettingtweak`,
`exporter`, `externalkeyboard`, `gestures`, `hello`, `hotkeys`,
`httpinspector`, `japanese`, `keepalive`, `kosync`, `movetoarchive`,
`newsdownloader`, `opds`, `perceptionexpander`, `profiles`, `qrclipboard`,
`readtimer`, `simpleui`, `statistics`, `systemstat`, `terminal`, `texteditor`,
`timesync`, `vocabbuilder`, `wallabag`.

## 8. Biblioteca, colecciones y metadatos

### FileManager

`frontend/apps/filemanager/filemanager.lua`:

- `FileManager:init()` línea 396: registra módulos internos (`screenshot`,
  `menu`, `history`, `bookinfo`, `collections`, `filesearcher`,
  `folder_shortcuts`, `languagesupport`, `dictionary`, `wikipedia`,
  `devicestatus`, `devicelistener`, `networklistener`) y carga plugins no
  `is_doc_only`.
- `FileManager:setupLayout()` línea 116: crea `TitleBar` y `FileChooser`
  (`FileChooser:new` línea 138).
- `FileManager:showFiles()` línea 1311.
- `FileManager:openFile()` línea 1614.

### Datos

| Módulo | Archivo | Responsabilidad |
|---|---|---|
| `ReadCollection` | `frontend/readcollection.lua` | Persistencia de colecciones; `_read` 37, `write` 73, `addItem` 149, `removeItem` 188, `getOrderedCollection` 344, `addCollection` 362, `renameCollection` 373, `removeCollection` 383 |
| `ReadHistory` | `frontend/readhistory.lua` | Historial de lectura; `_read` 103, `addItem` 313, `updateLastBookTime` 343, `removeItem` 302 |
| `DocSettings` | `frontend/docsettings.lua` | Sidecars por documento; `getSidecarDir` 118, `open` 221, `flush` 317, `getCustomCoverFile` 530, `getCustomMetadataFile` 567; soporta `doc`, `dir` y `hash` |
| `BookList` | `frontend/ui/widget/booklist.lua` | Caché de metadatos: `init` 270, `getBookInfo` 331, `hasBookBeenOpened` 342, `getDocSettings` 352, `getBookStatus` 360 |

UI de biblioteca:

- `frontend/apps/filemanager/filemanagercollection.lua`:
  - `init` 32, `onShowColl` 77, `updateItemTable` 126,
  - `showCollDialog` 483, `onShowCollList` 837,
  - `addBooksFromFolder` 801, `addCollection` 1404,
  - `renameCollection` 1426, `removeCollection` 1437,
  - `onShowBookmarkBrowser` 1696.
- `frontend/apps/filemanager/filemanagerhistory.lua`:
  - `init` 19, `onShowHist` 59, `updateItemTable` 100,
  - `showHistDialog` 294, `onSearchHistory` 375.
- `plugins/coverbrowser.koplugin/`:
  - modos `mosaic_image`, `mosaic_text`, `list_image_meta`, `list_only_meta`,
    `list_image_filename` (`main.lua:43-47`);
  - reemplaza métodos de `BookList`/`FileChooser` (`setupFileManagerDisplayMode`
    línea 637, `setupWidgetDisplayMode` línea 709);
  - usa `bookinfomanager.lua` para caché y extracción de portadas/metadatos;
  - datos observados: `/mnt/us/koreader/settings/bookinfo_cache.sqlite3`.
- `plugins/calibre.koplugin/main.lua`:
  - integración con calibre y búsqueda de metadatos (`onCalibreSearch` 28;
    opciones de búsqueda 126).

## 9. Lector de documentos

`frontend/apps/reader/readerui.lua`:

- `ReaderUI:init()` línea 114: registra módulos de vista y lectura.
- `ReaderUI:registerModule()` línea 94.
- Módulos registrados en `init`: `view` (`ReaderView`), `link`, `highlight`,
  `menu` (`ReaderMenu`), `handmade`, `toc`, `bookmark` (`ReaderBookmark`),
  `annotation`, `goto`, `dictionary`, `wikipedia`, etc.
- `ReaderUI:showReader(file, provider, seamless, ...)` línea 616.
- `ReaderUI:doShowReader()` línea 739: abre con
  `DocumentRegistry:openDocument(file, provider)` y muestra el lector con
  `UIManager:show(reader, ...)`.
- `ReaderUI:switchDocument` línea 962, `reloadDocument` línea 940,
  `showFileManager` línea 581.

Motores en `frontend/document/`:

- `document.lua`
- `credocument.lua`
- `pdfdocument.lua`
- `djvudocument.lua`
- `documentregistry.lua`
- `canvascontext.lua`

Módulos destacados en `frontend/apps/reader/modules/`:

- `readerview.lua` (render, zoom, rotación, highlights)
- `readerrolling.lua`, `readerpaging.lua`, `readerzooming.lua`,
  `readerpanning.lua`
- `readerstatus.lua`, `readerbookmark.lua`, `readerannotation.lua`,
  `readertoc.lua`, `readerhighlight.lua`
- `readermenu.lua`, `readerfooter.lua`, `readerconfig.lua`, `readerfont.lua`,
  `readertypeset.lua`

## 10. Diagrama de componentes y dependencias

```mermaid
flowchart TD
    RL["reader.lua"] --> SETUP["setupkoenv.lua"]
    RL --> VER["version"]
    RL --> DS["datastorage.lua"]
    RL --> GS["G_reader_settings (luasettings)"]
    RL --> DEV["device"]
    RL --> CC["document/canvascontext"]
    RL --> BIDI["ui/bidi"]
    RL --> UIM["ui/uimanager"]

    DEV --> KDEV["device/kindle/device.lua"]
    KDEV --> MXC["ffi/framebuffer_mxcfb.lua"]
    KDEV --> INP["device/input.lua"]
    INP --> GD["device/gesturedetector.lua"]
    KDEV --> POW["device/kindle/powerd.lua"]

    UIM --> SCR["Screen / framebuffer"]
    UIM --> INP
    UIM --> WID["ui/widget/*"]
    WID --> IC["InputContainer"]
    WID --> WC["WidgetContainer"]
    WID --> MENU["Menu / BookList / FileChooser"]
    WID --> TM["TouchMenu / ConfigDialog / KeyValuePage"]

    RL --> FM["apps/filemanager/filemanager.lua"]
    RL --> RUI["apps/reader/readerui.lua"]

    FM --> FC["ui/widget/filechooser.lua"]
    FM --> FMC["filemanagercollection.lua"]
    FM --> FMH["filemanagerhistory.lua"]
    FM --> FMB["filemanagerbookinfo.lua"]
    FM --> PL["pluginloader.lua"]

    FMC --> RC["readcollection.lua"]
    FMH --> RH["readhistory.lua"]
    FMB --> BL["booklist.lua"]
    FMB --> DOCS["docsettings.lua"]
    FC --> BL

    RUI --> DR["document/documentregistry.lua"]
    DR --> DOC["document.lua / credocument.lua / pdfdocument.lua / djvudocument.lua"]
    RUI --> RV["reader/modules/readerview.lua"]
    RUI --> RR["readerrolling.lua / readerpaging.lua"]
    RUI --> RB["readerbookmark.lua"]
    RUI --> RM["readermenu.lua"]
    RUI --> DOCS
    RUI --> RH
    RUI --> RC

    PL --> PLG["plugins/*.koplugin"]
    PLG --> COVER["coverbrowser: BookInfoManager / MosaicMenu / ListMenu"]
    PLG --> STATS["statistics: ReaderStatistics / ReaderProgress / CalendarView"]
    PLG --> SUI["simpleui: parches de UIManager / FileManager / ReaderUI"]
```
