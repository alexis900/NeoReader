# Estrategia de integración

Se evalúan tres alternativas para construir NeoReader sobre KOReader:
plugin, aplicación Lua independiente que reutiliza módulos y fork propio.

## A. NeoReader como plugin de KOReader

El plugin se instala como `*.koplugin` con `main.lua`, `_meta.lua` y módulos
internos. `PluginLoader` lo instancia desde `FileManager`/`ReaderUI` y añade su
directorio a `package.path`, por lo que puede usar `require` para sus propios
módulos y para módulos de KOReader.

| Criterio | Valoración |
|---|---|
| Complejidad | Media si solo se usan widgets y hooks de evento; alta si se reemplaza el arranque y se parchean clases internas |
| Mantenibilidad | Alta con arquitectura limpia; baja si se abusa del monkeypatching |
| Compatibilidad | Alta con KOReader y su ecosistema de plugins; ejecuta en el ciclo de vida real |
| Acceso a funcionalidades internas | Total mediante `require` y hooks, pero sin contrato estable |
| Dependencia del código original | Alta |
| Facilidad de actualización | Media si los puntos de integración son mínimos; baja si se parchean clases |

### Evidencia empírica

En el propio Kindle está instalado `simpleui.koplugin` 3.2.0, activo con
`start_with = "homescreen_simpleui"`. Demuestra que un plugin puede reemplazar
la pantalla de inicio y buena parte de la UI manteniendo el motor de lectura.

También muestra el coste: 210 archivos Lua, 111 382 líneas y 14,8 MB, con
parches de clase en:

- `UIManager.show/close` (`infra/sui_window_hooks.lua`)
- `FileManager.setupLayout`, `FileChooser.init/changeToPath`
  (`infra/patches/sui_filemanager_patches.lua`)
- cierre/recarga de `ReaderUI` (`infra/patches/sui_reader_return_patches.lua`)
- `BookList`, `FileChooser`, `FileSearcher`, `ReaderStatistics`, etc.

`reader.lua` no reconoce `start_with = "homescreen_simpleui"`; el plugin debe
intervenir `FileManager`/`FileChooser` para que su home se muestre al arrancar.
Es viable, pero ese nivel de parcheo es el principal coste de mantenimiento.

## B. Aplicación Lua independiente que reutiliza módulos de KOReader

Consistiría en un entrypoint Lua propio ejecutado con el LuaJIT de KOReader y
`package.path` apuntando a `frontend/`. Tendría que inicializar por su cuenta:

- `setupkoenv`/rutas de carga
- `Device`, `CanvasContext`, `Bidi`
- `G_defaults`/`G_reader_settings`
- `UIManager`
- ciclo de vida de la app, entrada/salida, suspensión y tareas programadas
- lanzamiento desde el Kindle y ubicación de datos

| Criterio | Valoración |
|---|---|
| Complejidad | Alta: reproduce el bootstrap y el ciclo de vida de KOReader |
| Mantenibilidad | Media-baja: el glue de inicialización depende de internals no públicos |
| Compatibilidad | Baja-media: no usa el host de KOReader; puede romper si cambia la inicialización o el launcher |
| Acceso a funcionalidades internas | Total si se ejecuta en el mismo LuaJIT y se añaden las rutas; exige inicializar bien los globales |
| Dependencia del código original | Alta en módulos internos; menor en la capa de UI |
| Facilidad de actualización | Media-baja: hay que adaptar el bootstrap y los módulos requeridos |

No está soportado como API pública: KOReader no se distribuye como librería
Lua; `reader.lua` y `setupkoenv.lua` inicializan el entorno global y los módulos
asumen singletons (`Device`, `Screen`, `UIManager`, ajustes globales).

## C. Fork propio de KOReader con modificaciones controladas

Permite un punto de entrada limpio y control total del arranque, a cambio de
mantener una bifurcación completa.

| Criterio | Valoración |
|---|---|
| Complejidad | Alta: mantenimiento de fork, fusión de upstream y empaquetado |
| Mantenibilidad | Media-baja: código propio, pero cada actualización upstream genera conflictos |
| Compatibilidad | Alta a corto plazo; se aleja de upstream y de plugins de terceros |
| Acceso a funcionalidades internas | Total |
| Dependencia del código original | Total en el fork |
| Facilidad de actualización | Baja: merge continuo de upstream, correcciones de seguridad y releases |

Solo se justifica si hay que cambiar el motor o el ciclo de vida profundo. Para
sustituir la interfaz de usuario, un fork completo añade coste sin ventaja
proporcional.

## Comparativa resumida

| Criterio | A. Plugin | B. App independiente | C. Fork |
|---|---|---|---|
| Complejidad | Media / alta si se parchea el core | Alta | Alta |
| Mantenibilidad | Alta con hooks mínimos; baja con monkeypatches | Media-baja | Media-baja |
| Compatibilidad | Alta | Baja-media | Alta a corto plazo |
| Acceso a internals | Total, sin contrato estable | Total, con bootstrap propio | Total |
| Dependencia de KOReader | Alta | Alta en módulos; menor en UI | Total |
| Actualizaciones | Media | Media-baja | Baja |

## Recomendación

**Alternativa A: plugin de KOReader con arquitectura modular y el mínimo
parcheo posible del core.**

Matices:

- No adoptar el modelo de `simpleui` de parchear masivamente clases de
  KOReader.
- `reader.lua` no tiene hoy un punto de extensión nativo para arrancar en una
  Home propia. Hará falta un único punto de integración mínimo (hook de
  arranque o parche muy pequeño y aislado en `FileManager`/`reader.lua`,
  idealmente upstreamable).
- Si se comprueba que ese punto mínimo no es suficiente, la evolución
  razonable es un **fork mínimo** que solo toque entrypoint/navegación,
  manteniendo el resto sincronizado con upstream; no una aplicación Lua
  independiente ni un fork completo.
- No se necesita fork para esta fase de auditoría ni para empezar la
  implementación.
