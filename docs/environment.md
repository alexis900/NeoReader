# Entorno auditado

## 1. Identificación

| Campo | Valor verificado |
|---|---|
| Dispositivo | Kindle Paperwhite 5 / `KindlePaperWhite5` |
| Plataforma | Linux `4.9.77-lab126`, `armv7l`, SoC MT8110 |
| Firmware indicado por el usuario | Kindle 5.17.1.0.3 |
| Identificador indicado | G001PX |
| KOReader instalado | `v2026.07.1` |
| Ruta de instalación | `/mnt/us/koreader` |
| Proceso observado | `./luajit ./reader.lua` |
| DPI declarado por KOReader | 300 (`device/kindle/device.lua:1109`) |
| Resolución informada por KOReader | 1236 × 1648 en el arranque |
| Resolución de referencia del usuario | 1072 × 1448 |
| Memoria observada | `MemTotal: 485604 kB`; `MemAvailable: 187140 kB` |
| Acceso SSH | `root@10.0.1.22:2222` (Dropbear del plugin SSH de KOReader) |

### Evidencia de versión y modelo

`/mnt/us/koreader/version.log`:

```text
2026-12-12, 16:03:58, v2026.07.1, KindlePaperWhite5
```

`/mnt/us/koreader/git-rev`:

```text
v2026.07.1
```

`/mnt/us/koreader/crash.log` (log de arranque, no traceback de fallo) muestra:

```text
initializing for device KindlePaperWhite5
framebuffer resolution: { h = 1648, w = 1236 }
```

`/sys/class/graphics/fb0/virtual_size` devuelve `1248,3296`, coherente con dos
buffers de 1236 × 1648 con alineación. `/proc/device-tree/model` informa
`MT8110 Bellatrix device`.

### Consecuencia para NeoReader

La resolución de referencia 1072 × 1448 no describe este espécimen. Si el
objetivo comercial es otro modelo (por ejemplo un Paperwhite 4), hace falta un
equipo de referencia distinto o una matriz de dispositivos. La UI debe usar:

- `Screen:getWidth()` / `Screen:getHeight()`
- `Screen:scaleBySize()`
- `ui/size.lua` y proporciones de pantalla para zonas táctiles

Nunca coordenadas o tamaños fijos de 1072 × 1448.

## 2. Estado del software instalado

- 38 directorios `*.koplugin` en `/mnt/us/koreader/plugins`.
- El plugin de UI de terceros `simpleui.koplugin` 3.2.0 está activo:
  - `settings.reader.lua:180`: `start_with = "homescreen_simpleui"`
  - `settings.reader.lua:158`: `plugins_disabled = {}`
  - `simpleui.koplugin`: 210 archivos Lua, 111 382 líneas, 14,8 MB.
- `settings.reader.lua:146`: `home_dir = "/mnt/us/Books"`.
- `settings.reader.lua:154`: `lastdir = "/mnt/us"`.
- Ajustes observados en `/mnt/us/koreader/settings/`:
  - `settings.reader.lua` (global)
  - `statistics.sqlite3`
  - `bookinfo_cache.sqlite3`
  - `settings/simpleui/` (datos del plugin de UI)
- El menú de plugins y su carga se documentan en `docs/architecture.md`.

> `simpleui.koplugin` no es KOReader core ni es NeoReader. Se estudia como
> precedente de que un plugin puede sustituir la capa de UI; su enfoque de
> parchear clases internas se documenta como riesgo en `docs/risks.md`.

## 3. Metodología y límites

- Todas las comprobaciones fueron de solo lectura por SSH: `ls`, `find`,
  `cat`, `sed`, `grep`, `ps`, `wc`, `du`, `tr`.
- No se modificaron archivos del Kindle, no se instalaron paquetes, no se
  actualizó KOReader, no se cambiaron ajustes ni se crearon archivos en el
  dispositivo.
- No se ejecutó código Lua en el dispositivo ni se abrió un documento.
- La sesión SSH cayó cuando el Kindle suspendió la red. Por ello, algunos
  módulos internos se documentan por inventario de archivos y por las llamadas
  verificadas desde los puntos de entrada y módulos superiores; no se
  inspeccionó línea a línea su implementación completa. Las conclusiones no
  dependen de APIs no verificadas.
- El repo no contiene secretos ni credenciales del dispositivo.

## 4. Seguridad observada en el entorno

`settings.reader.lua:3-4` contiene:

```lua
["SSH_allow_no_password"] = true,
["SSH_force_kill_clients"] = true,
```

El plugin `plugins/SSH.koplugin/main.lua` arranca Dropbear con `-n` cuando
`allow_no_password` está activo. Es una configuración de desarrollo cómoda para
auditoría, pero no debe permanecer en un dispositivo expuesto ni trasladarse a
producción. No se cambió ningún ajuste; el detalle está en `docs/security.md`.
