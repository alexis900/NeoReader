# Riesgos técnicos

## 1. Discrepancia de dispositivo y resolución

El objetivo declarado 1072 × 1448 no coincide con el espécimen auditado:
`KindlePaperWhite5`, framebuffer 1236 × 1648 a 300 dpi. Maquetar con píxeles
fijos puede romper el layout. Mitigación: usar `Screen:getWidth()`,
`Screen:getHeight()`, `Screen:scaleBySize()` y proporciones para zonas
táctiles.

## 2. Inestabilidad de APIs internas

KOReader no ofrece una API pública estable para plugins. `simpleui.koplugin`
comprueba una versión mínima y aun así parchea clases internas. Riesgo de rotura
en actualizaciones. Mitigación: `utils/compat.lua`, mínimo monkeypatching y
pruebas de humo por versión.

## 3. Parcheo de `UIManager`/`FileManager`/`ReaderUI`

Parchear clases puede provocar dobles wrappers, estados inconsistentes,
problemas al cerrar/reaperturar el lector, pérdida de ajustes o conflictos con
otros plugins. Evidencia en `simpleui/infra/sui_window_hooks.lua`,
`sui_filemanager_patches.lua` y `sui_reader_return_patches.lua`. Mitigación:
hooks mínimos y aislados; no cadenas de monkeypatches.

## 4. Ciclo de vida del lector

`ReaderUI` registra muchos módulos, guarda ajustes con `FlushSettings`,
actualiza `ReadHistory`/`ReadCollection` y depende de `DocSettings`. Mitigación:
abrir/cerrar con `ReaderUI:showReader` y `UIManager:close`; no saltarse
`onClose`/`FlushSettings`.

## 5. Conflictos entre plugins

Hay 38 plugins instalados y `simpleui` activo en el entorno original. Puede
haber colisión de gestos, acciones `Dispatcher`, menús y hooks. Mitigación: no
asumir un entorno limpio; detectar plugins incompatibles y aislar NeoReader. En
la demostración v0.1.0 se desactiva `simpleui` y se usa `filemanager` como
entrada para evitar que ambas UIs compitan por el arranque.

## 6. Refresco E-Ink

Uso incorrecto de `full`/`flashui` o animaciones produce parpadeo, ghosting y
lentitud. Mitigación: política centralizada en `services/refresh.lua`, con
`ui`/`partial` por defecto y `full` explícito.

## 7. Memoria

En el dispositivo se observaron 485 604 kB totales y 187 140 kB disponibles.
Plugins grandes y cachés de portadas consumen memoria. Mitigación: carga
perezosa, liberar widgets con `free()`, no cachear imágenes propias sin límite
y reutilizar `BookList`/`BookInfoManager`.

## 8. Datos persistentes

`settings.reader.lua`, sidecars de `DocSettings`, colecciones, historial,
`statistics.sqlite3` y `bookinfo_cache.sqlite3` son propiedad del ecosistema
KOReader. Riesgo de corrupción o duplicación si NeoReader crea almacenes
paralelos. Mitigación: usar los módulos de datos de KOReader.

## 9. Licencia

`reader.lua` declara KOReader bajo AGPLv3. Antes de distribuir NeoReader hay
que revisar obligaciones de licencia. No se ha copiado código de KOReader en
este repositorio; el plugin usa sus módulos en tiempo de ejecución.

## 10. Seguridad del entorno de pruebas

El Kindle auditado tenía SSH root sin contraseña en el puerto 2222
(`SSH_allow_no_password = true`). No debe trasladarse a producción. NeoReader
no debe añadir servidores, red ni backend en esta fase.

## 11. Suspensión y conectividad

La sesión SSH cae cuando el Kindle suspende la red; además la IP cambió de
`10.0.1.22` a `10.0.1.28` entre sesiones. Para desarrollo hay que localizar el
dispositivo y prever el ciclo de suspensión.

## 12. Cambio futuro de motor

La opción de cambiar de motor es viable si se respeta `services/reader.lua` y
el puerto descrito en `docs/engine-port.md`, pero reimplementar render,
paginación, selección, anotaciones, caché y datos no es barato. El coste está
en la experiencia de lectura, no en el nombre del motor.
