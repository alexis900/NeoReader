# NeoReader autónomo 0.3.0

`neoreader-app` v0.3.0 es la aplicación autónoma de NeoReader para
Kindle: no carga Lua, no usa módulos de KOReader, no lee sus ajustes ni
escribe en sus directorios. Usa el motor Rust `neoreader-engine 0.3.0` y pinta
su propia interfaz directamente en el framebuffer.

## Estructura

```text
app/
├── Cargo.toml
├── src/
│   ├── lib.rs               # App, pantallas, navegación, biblioteca y estado
│   ├── main.rs              # CLI, snapshots y bucle framebuffer/evdev
│   ├── icons.rs             # renderizador monocromo de iconos IconMCP
│   ├── i18n.rs              # carga de catálogos JSON y formateo
│   ├── locale/
│   │   ├── es.json          # textos en español
│   │   └── en.json          # textos en inglés
│   └── platform/
│       ├── autostart.rs     # hook /mnt/us/emergency.sh de KMC
│       ├── diag.rs          # batería, uptime y memoria
│       ├── framebuffer.rs   # /dev/fb0 + ioctl mxcfb MTK (PW5)
│       ├── input.rs         # /dev/input/event* (evdev táctil)
│       ├── light.rs         # luz frontal vía powerd (flIntensity)
│       ├── ssh.rs           # Dropbear propio gestionado por la app
│       └── wifi.rs          # estado/toggle Wi-Fi vía wifid
└── ...
```

## Pantallas propias

- **Home:** título, estado de lectura reciente, accesos a Biblioteca y Ajustes
  y **carrusel de libros** con portadas generadas (3 por página, flechas
  anterior/siguiente, contador `página / total`, fila centrada cuando hay
  menos de 3 libros y apertura directa al tocar una portada).
- **Biblioteca:** escaneo propio de `.txt`, `.html`, `.htm`, `.xhtml` y
  `.epub` con metadatos reales (título/autor/formato) y **miniaturas de portada
  generadas** (lomo, icono, título envuelto y formato); paginación de 5 libros
  por página con autor y progreso.
- **Lector:** página renderizada por `neoreader-engine`, botones Biblioteca,
  **Índice** (TOC con salto a capítulo y paginación), **Buscar** (teclado
  virtual estilo móvil con Mayús, tecla `?123`/`ABC` para símbolos y acentos,
  distribución **ES** y **EN** seleccionable y persistente, Borrar, coma,
  espacio, punto, Buscar/Enter y botón Limpiar dentro del campo; resultados con
  extracto y salto a la página del resultado con la coincidencia resaltada) y
  **Marcar/Marcado**.
  - **Marcadores propios:** botón en la barra superior para marcar o
    desmarcar la página actual; lista **Marcadores** con extracto del bloque,
    página destino, salto, eliminación y paginación. Se guardan por libro en
    `bookmarks.tsv` con posición exacta (bloque e índice de carácter).
  - **Subrayados propios:** botón **Subrayar** activa el modo de subrayado;
    tocando un párrafo se añade o quita un subrayado persistente por libro en
    `highlights.tsv`. Mientras el modo está activo se muestra una ayuda y la
    barra de progreso se sustituye por ella.
  - **Barra de progreso visual:** muestra página, total, porcentaje y una barra
    rellena; tocando cualquiera de sus 20 tramos se salta al porcentaje
    correspondiente del libro.
  - **Resaltado de búsqueda:** al pulsar Buscar/Enter o un resultado, el lector
    salta a la página exacta y pinta la coincidencia con fondo gris claro.
  - Zonas táctiles configurables y batería visible.
- **Ajustes:** navegación vertical en rejilla 2×2 con tipografía y controles
  más grandes y las cajas delineadas clásicas; cuatro apartados principales con
  subapartados anidados:
  - **General:** **Biblioteca** (subapartado: carpeta, libros, abrir y
    reescanear), Autoarranque NeoReader, Salir al sistema Kindle, Reposo
    automático y Suspender ahora.
  - **Lectura:** Tema Neo B/N, Modo noche, Luz frontal, Zonas táctiles y
    **Pantalla E-Ink** con **Refresco: Automático / Completo / Parcial**
    (`refresh_mode` en `settings.tsv`).
  - **Red:** subapartados **Wi-Fi** (estado, SSID/IP, activar/desactivar y
    actualizar) y **SSH** (interruptor del servidor propio).
  - **Sistema:** diagnóstico en vivo (batería, uptime, memoria), **Información**
    como subapartado (Dispositivo, Pantalla, Motor, Tema y créditos) y selector
    de **Idioma: Español / English**.

  Autoarranque, Modo noche, Servidor SSH, tiempo de reposo, zonas táctiles,
  refresco E-Ink, idioma y ajustes de texto (fuente, márgenes, interlineado) se
  guardan en `settings.tsv`; el modo noche invierte toda la interfaz
  y el lector, el servidor SSH se arranca o detiene al momento desde la app,
  la luz frontal usa `com.lab126.powerd` y Wi-Fi usa el servicio `wifid` del
  Kindle. La UI es completamente i18n ES/EN: los textos viven en
  `app/locale/es.json` y `app/locale/en.json`, se cargan con `include_str!` y
  se formatean con `app/src/i18n.rs`; el cambio de idioma se aplica al momento.
No hay migración, importación ni lectura de datos de KOReader. El progreso y el
último libro se guardan en ficheros propios:

```text
/mnt/us/neoreader/data/progress.tsv    # ruta<TAB>página<TAB>total
/mnt/us/neoreader/data/bookmarks.tsv   # ruta<TAB>bloque<TAB>carácter
/mnt/us/neoreader/data/highlights.tsv  # ruta<TAB>bloque
/mnt/us/neoreader/data/last_read.txt
/mnt/us/neoreader/data/settings.tsv    # autostart/night_mode/refresh_mode…
```

La biblioteca por defecto es `/mnt/us/documents` y puede cambiarse con
`--library DIR`.

## E-Ink y rendimiento

- **Refresco parcial configurable:** Ajustes → Lectura → Pantalla E-Ink
  ofrece `Automático`, `Completo` y `Parcial` (persistido como `refresh_mode`).
  - `Automático`: refresco parcial en cambios de página dentro del mismo libro
    y completo GC16 al cambiar de pantalla, abrir menús, entrar/salir de
    reposo y cada 8 páginas para limpiar ghosting.
  - `Completo`: siempre GC16.
  - `Parcial`: modo rápido siempre, salvo primer fotograma y reposo/despertar.
  `App::last_refresh_full()` comunica la decisión al bucle, que la pasa a
  `Framebuffer::present(&bitmap, full_refresh)`.
- **Caché de páginas:** la app mantiene una caché LRU de 8 páginas base por
  libro/documento (`page_cache_hits`/`page_cache_misses` consultables para
  pruebas y diagnóstico). Al volver a una página se reutiliza el bitmap; las
  marcas de búsqueda y los subrayados se aplican de forma incremental con
  `Engine::apply_page_marks` sobre una copia, sin rasterizar glifos de nuevo.
  La caché se invalida al abrir otro libro o repaginar por cambio de texto.
- **Biblioteca rápida:** `scan_library` usa `read_book_metadata`, que para EPUB
  solo abre `container.xml` y el OPF (metadatos) en vez de descomprimir todo el
  spine. La búsqueda calcula offsets de carácter de forma incremental.
- **Benchmark de corpus real:** `neoreader-engine bench <libro>...` mide sonda
  de metadatos, `open_book`, paginación, render base y marcas incrementales.
  Resultados de referencia en `alice.epub` + `epictetus.epub` (1,4 MB, 1689
  bloques, 220 páginas): metadatos 3,6 ms, open 8,0 ms, paginación 26,0 ms,
  render base 6,0 ms y marcas incrementales 2,5 ms en x86_64 release.

## Plataforma Kindle

- **Batería siempre visible:** indicador con icono IconMCP
  (vacía/baja/media/llena/cargando) y porcentaje en la esquina superior derecha
  de Home, Biblioteca, Lector, Ajustes y reposo. Se refresca al despertar y tras
  cada toque mediante `com.lab126.powerd` (`battLevel`, `isCharging`).
- **Pantalla:** abre `/dev/fb0`, consulta `FBIOGET_FSCREENINFO` y
  `FBIOGET_VSCREENINFO`, exige 8 bits por píxel y hace `mmap` de la memoria del
  framebuffer. Escribe el bitmap de 8 bits respetando `line_length` (padding
  incluido) y refresca con `MXCFB_SEND_UPDATE_MTK` (GC16/Full o parcial según
  el ajuste de refresco E-Ink).
  Activa el modo rápido con `MXCFB_SET_UPDATE_FLAGS_MTK`.
- **Entrada:** lee eventos evdev (`EV_ABS`, `BTN_TOUCH`, `ABS_MT_TRACKING_ID`)
  y convierte el toque a coordenadas de pantalla. Por defecto usa
  `/dev/input/event1`; se puede cambiar con `--input-dev`.
- No depende de `/mnt/us/koreader`, de `fbink` ni de librerías Lua.

### Autoarranque, luz frontal y salida al sistema

- **Autoarranque real:** con el ajuste activo la app instala su hook gestionado
  `/mnt/us/emergency.sh` (lo ejecuta KMC en `framework_ready`) y el marcador
  `/mnt/us/neoreader/autostart.enabled`. El hook espera 5 s y lanza
  `/mnt/us/documents/NeoReader.sh`; si existe un `emergency.sh` ajeno no se
  sobrescribe. Al desactivarlo se retiran ambos ficheros si son de NeoReader.
- **Luz frontal:** lee `flIntensity`/`flMaxIntensity` de
  `com.lab126.powerd` y aplica cambios con `lipc-set-prop`; en el PaperWhite 5
  el rango verificado es `0..24`.
- **Salir al sistema Kindle:** termina el bucle de la app; el scriptlet limpia
  SSH/firewall y rearranca `lab126_gui` para volver a la interfaz nativa.
- **Reposo propio:** el bucle de entrada usa `poll()` con timeout según
  `sleep_timeout`; al agotarse (o al pulsar Suspender ahora) se pinta la
  pantalla de reposo propia, se apaga la luz frontal y se espera un toque para
  despertar, restaurando el nivel de luz y redibujando la pantalla anterior.
- **Zonas táctiles:** el lector intercambia las acciones de los tercios
  izquierdo/derecho según el ajuste persistido `touch_zones`.

### Acceso SSH de desarrollo

La propia aplicación Rust (`app/src/platform/ssh.rs`) gestiona un Dropbear
propio en `/mnt/us/neoreader/bin/dropbear` según el ajuste **Servidor SSH**:

- al arrancar, si el ajuste está activado, escucha en el puerto 2222, abre el
  hueco necesario en iptables y usa una host key propia en
  `/mnt/us/neoreader/settings/SSH/`;
- si ya hay un servidor propio activo, no lo duplica;
- el botón **Servidor SSH** de Ajustes lo arranca o detiene inmediatamente y
  guarda `ssh_server` en `settings.tsv`;
- al salir de NeoReader (vía `app/kindle/NeoReader.sh`) se limpia cualquier
  Dropbear o regla de firewall restante y se rearranca `lab126_gui`.

Es acceso de desarrollo sin autenticación (Dropbear `-n`), ligado al ciclo de
vida de la app y solo para el Kindle de pruebas; no debe exponerse fuera de la
red local. El binario Dropbear no se versiona en el repositorio.

## CLI de la aplicación

```bash
# Listar biblioteca
neoreader --library /mnt/us/documents --list

# Renderizar una pantalla a PGM sin framebuffer (para pruebas/CI)
neoreader --library engine/examples --data-dir /tmp/neoreader-data \
  --snapshot home.pgm
neoreader --library engine/examples --data-dir /tmp/neoreader-data \
  --snapshot library.pgm --tap 618,802
neoreader --library engine/examples --data-dir /tmp/neoreader-data \
  --snapshot reader.pgm --open engine/examples/sample.epub --page 1

# Ejecución real en el Kindle (requiere acceso a /dev/fb0 y /dev/input/event1)
neoreader --library /mnt/us/documents --data-dir /mnt/us/neoreader/data
neoreader --once   # dibuja una pantalla y sale (prueba de framebuffer)
```

`--tap X,Y` es repetible y usa las mismas zonas táctiles que el toque real.
`--once` sirve para verificar el backend de framebuffer sin dejar el bucle
interactivo abierto.

## Verificación

- `cargo test --workspace`: 35 tests (24 del motor + 11 de la aplicación).
- `cargo clippy --workspace --all-targets -- -D warnings`: correcto.
- `cargo fmt --all --check`: correcto.
- Snapshots de host y Kindle verificados en 1236 × 1648: Home (con carrusel de
  portadas de 1, 2 y 3 libros y paginación), Biblioteca, Lector página 1/2
  (progreso, marcador, subrayado, búsqueda resaltada), Marcadores y Ajustes
  (claro, noche y Pantalla E-Ink); los PGM de Ajustes coinciden píxel a píxel
  entre x86_64 y ARMv7.
- i18n: catálogos JSON ES/EN, cambio de idioma en Sistema y snapshots de Home
  y Settings en inglés y español verificados en x86_64 y ARMv7.
- Integración Kindle verificada en dispositivo real: luz frontal `24 / 24`,
  hook de autoarranque con permisos 755 y **reinicio real** del Kindle que
  volvió a arrancar NeoReader y su SSH automáticamente. Ver
  [auditoría de integración](audits/integracion-kindle-0.2.0.md).
- Binario estático ARMv7 `neoreader` (1,4 MB) y `neoreader-engine` (1,3 MB)
  compilados para `armv7-unknown-linux-musleabihf`.
- Verificado en Kindle PaperWhite 5 con KOReader ausente de sus rutas activas:
  `neoreader --once` abrió framebuffer y evdev, y el framebuffer real coincidió
  píxel a píxel con el Home renderizado. Ver
  [verificación 0.2.0](audits/entrega-0.2.0.md).

## Próximos pasos

- Selección libre de texto dentro de un párrafo (rango de caracteres).
- Búsqueda/filtro y ordenación en la Biblioteca.
- Portada real del EPUB (PNG/JPEG) combinada con la miniatura generada.
- Selección de páginas según E-Ink y suspensión profunda.
- Imágenes y estilos en EPUB.
- Gestión de energía/suspensión propia para uso diario sin KOReader.
