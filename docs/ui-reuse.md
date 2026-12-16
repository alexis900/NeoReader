# Auditoría de reutilización de interfaz

Tabla de qué existe en KOReader `v2026.07.1`, qué se reutiliza y qué debería
desarrollar NeoReader. Regla: no reinventar componentes que KOReader ya
implementa correctamente.

| Elemento NeoReader | Estado real en KOReader | Módulos/widgets reutilizables | Qué desarrollar |
|---|---|---|---|
| **Home** | No existe como pantalla nativa. `reader.lua` elige entre `lastfile` y `FileManager`; `FileManager` tiene historial, colecciones y accesos directos. `simpleui` demuestra que se puede añadir una home, pero parcheando `FileManager`. | `ReadHistory`, `ReadCollection`, `DocSettings`, `BookList`, `TitleBar`, `Button`, `IconButton`, `ListView`, `Menu` | Pantalla nueva `screens/home.lua`, controlador de navegación y tarjetas de “continuar leyendo”, accesos a biblioteca/colecciones/ajustes |
| **Biblioteca** | Cubierta parcialmente por `FileManager` + `FileChooser` + `CoverBrowser`. | `FileChooser`, `BookList`, `Menu`, `CoverBrowser` (`bookinfomanager.lua`, `mosaicmenu.lua`, `listmenu.lua`), caché de `BookList` | Fachada de biblioteca (`services/library.lua`) y presentación NeoReader; reutilizar datos y vistas existentes antes de crear una rejilla propia |
| **Explorador de archivos** | Implementado y reutilizable casi directamente en `FileManager`/`FileChooser`. | `FileChooser`, `FileManager`, `PathChooser`, `SortWidget`, `InputDialog`, `ConfirmBox` | Solo estilo/tema y navegación NeoReader; no reescribir carpetas, ordenación ni selección |
| **Colecciones** | Implementadas en `ReadCollection` con UI en `FileManagerCollection`. | `ReadCollection`, `FileManagerCollection`, `Menu`, `BookList`, `PathChooser`, `ButtonDialog` | Pantalla `screens/collections.lua` y servicios de colecciones; reutilizar persistencia y operaciones de `ReadCollection` |
| **Pantalla de lectura** | Implementada por `ReaderUI` + `ReaderView` + `ReaderRolling`/`ReaderPaging` + módulos de lector. | `ReaderUI`, `ReaderView`, `ReaderRolling`, `ReaderPaging`, `ReaderZooming`, `ReaderStatus`, `ReaderToc`, `ReaderHighlight`, `ReaderFont`, `ReaderTypeset`, `ReaderMenu`, `ReaderFooter` | Tema y chrome propio (barra superior/inferior/menús) sobre el lector; no duplicar render, paginación, zoom, selección ni tipografía |
| **Marcadores** | Implementados en `ReaderBookmark` y `BookmarkBrowser`; las anotaciones se guardan vía `DocSettings`. | `ReaderBookmark`, `ui/widget/bookmarkbrowser.lua`, `DocSettings`, `BookList`, `Menu`, `InputDialog` | Pantalla `screens/bookmarks.lua` si se quiere presentación propia; reutilizar almacenamiento y acciones (`onShowBookmark`, `setBookmarkNote`, `onSearchBookmark`, etc.) |
| **Estadísticas** | Implementadas en `plugins/statistics.koplugin`. | `ReaderStatistics`, `readerprogress.lua`, `calendarview.lua`, `KeyValuePage`, `SpinWidget`, `DateTimeWidget`; base `settings/statistics.sqlite3` | Pantalla `screens/progress.lua`/estadísticas propia o envoltorio visual; reutilizar consultas y DB de `ReaderStatistics` (`getTodayBookStats`, `getCurrentBookStats`, `onShowReaderProgress`, `onShowBookStats`, `onShowTimeRange`, calendario) |
| **Ajustes** | Menús nativos de `FileManagerMenu`, `ReaderMenu`, `TouchMenu`, `ConfigDialog`. | `TouchMenu`, `ConfigDialog`, `KeyValuePage`, `ButtonSelector`, `SpinWidget`, `DoubleSpinWidget`, `CheckButton`, `ToggleSwitch`, `InputDialog`, `InfoMessage`, `ConfirmBox` | Pantalla `screens/settings.lua` con estilos NeoReader que invoque ajustes existentes; no duplicar almacenamiento de ajustes |

## Detalle por área

### Home

- `reader.lua` sin argumentos lee `start_with` y `lastfile`; los caminos
  nativos son `last`, `history`, `favorites`, `folder_shortcuts` y
  `filemanager`.
- `FileManager` registra módulos `history`, `collections`, `bookinfo`,
  `filesearcher`, `folder_shortcuts`, `menu`, etc. (`filemanager.lua:396`).
- `simpleui.koplugin` mantiene `start_with = "homescreen_simpleui"` y debe
  parchear `FileManager` para hacerlo funcionar.
- NeoReader debe crear una Home propia como widget de `UIManager`, alimentada
  por `ReadHistory` y `ReadCollection`.

### Biblioteca y explorador

- `FileChooser` extiende `BookList` (`filechooser.lua:18`) y `BookList` extiende
  `Menu` (`booklist.lua:11`).
- `CoverBrowser` sustituye métodos de `BookList`/`FileChooser` para modos
  mosaico/lista y usa `bookinfomanager.lua`.
- La caché de metadatos y portadas ya existe; no crear un índice paralelo.

### Colecciones e historial

- `ReadCollection` (`readcollection.lua`) y `ReadHistory` (`readhistory.lua`)
  son las fuentes de verdad.
- `FileManagerCollection` y `FileManagerHistory` contienen la lógica de UI y
  operaciones; puede reutilizarse su lógica o inspirarse en ella, pero está
  acoplada a `FileManager` como `ui`.
- `DocSettings` gestiona sidecars por documento (`doc`, `dir`, `hash`).

### Lector

- `ReaderUI:init()` (`readerui.lua:114`) registra módulos de vista, menú, TOC,
  bookmark, annotation, dictionary, etc.
- `ReaderUI:doShowReader()` (`readerui.lua:739`) abre el documento con
  `DocumentRegistry:openDocument(file, provider)` y lo muestra con
  `UIManager:show(reader, ...)`.
- El motor está en `frontend/document/` (`credocument.lua`, `pdfdocument.lua`,
  `djvudocument.lua`) y en los módulos de `apps/reader/modules/`.
- NeoReader debe conservar el motor y limitarse a envolver/estilizar.

### Marcadores y anotaciones

- `ReaderBookmark` (`readerbookmark.lua`) concentra la lógica: `init` línea 45,
  `onShowBookmark` línea 675, `setBookmarkNote` línea 1375,
  `onSearchBookmark` línea 1525.
- `BookmarkBrowser` (`ui/widget/bookmarkbrowser.lua`) ofrece `show` línea 231,
  `showBookmarkList` línea 624, `showSearchDialog` línea 979.
- Los datos viven en `DocSettings`; no crear un formato paralelo.

### Estadísticas

- `plugins/statistics.koplugin/main.lua`:
  - `ReaderStatistics:init` 118
  - `onShowTimeRange` 1304
  - `getTodayBookStats` 1452
  - `getCurrentBookStats` 1482
  - `onShowReaderProgress` 2952
  - `onShowBookStats` 2977
  - `onShowCalendarView` 2745
- `readerprogress.lua` y `calendarview.lua` contienen vistas/consultas.
- Base observada: `/mnt/us/koreader/settings/statistics.sqlite3`.

### Ajustes

- Widgets nativos para ajustes: `ConfigDialog`, `TouchMenu`, `KeyValuePage`,
  `ButtonSelector`, `SpinWidget`, `DoubleSpinWidget`, `CheckButton`,
  `ToggleSwitch`, `InputDialog`.
- Los menús de `FileManagerMenu` y `ReaderMenu` construyen submenús con
  `addToMainMenu`; NeoReader puede ofrecer una pantalla propia que invoque las
  mismas acciones/ajustes.

## No reinventar

Renderizado de documentos, paginación/scroll, zoom, selección de texto,
diccionarios, TOC, portadas, caché de metadatos, persistencia de
colecciones/historial, base de estadísticas, file chooser, listas paginadas,
confirmaciones, teclado virtual y mensajes.
