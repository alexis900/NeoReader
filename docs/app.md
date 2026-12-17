# NeoReader autónomo 0.14.0

`neoreader-app` v0.14.0 es la aplicación autónoma de NeoReader para
Kindle: no carga Lua, no usa módulos de KOReader, no lee sus ajustes ni
escribe en sus directorios. Usa el motor Rust `neoreader-engine 0.14.0` y pinta
su propia interfaz directamente en el framebuffer.

## Estructura

```text
app/
├── Cargo.toml
├── src/
│   ├── lib.rs               # fachada pública de la app
│   ├── main.rs              # CLI, snapshots y bucle framebuffer/evdev
│   ├── app/
│   │   ├── mod.rs           # declaraciones, API pública y prelude interno
│   │   ├── state.rs         # App, AppConfig, constantes y campos privados
│   │   ├── types.rs         # enums, AppSettings, Action, tipos de UI
│   │   ├── lifecycle.rs     # construcción, apertura, Wi-Fi/luz/SSH
│   │   ├── selection.rs     # selección, subrayados, portadas y guardado
│   │   ├── storage.rs       # escaneo/TSV, etiquetas y resumen Wi-Fi
│   │   ├── input/           # tap y drag divididos por pantalla/acción
│   │   ├── render/          # pantallas, teclado, subapartados y primitivas
│   │   └── tests/           # pruebas de UI divididas por área
│   ├── icons/               # renderizador monocromo IconMCP
│   │   ├── mod.rs           # Icon y API draw
│   │   ├── data.rs          # geometría/constantes de cada icono
│   │   └── draw.rs          # primitivas, paths y rasterizado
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
│       ├── atomic.rs        # escritura atómica (temporal + fsync + rename)
│       ├── ssh/             # modos SSH, Dropbear, firewall y estado real
│       ├── wpa.rs           # PBKDF2-HMAC-SHA1 para PSK Wi-Fi en proceso
│       └── wifi.rs          # estado/escaneo/conexión Wi-Fi vía wifid
└── ...
```

## Capturas

Capturas E-Ink de ejemplo (1236 × 1648, NeoReader 0.14.0) versionadas en
`docs/screenshots/`: Home, Biblioteca, Lector, Ajustes rápidos, Redes Wi-Fi y
Modo avión. El logo del proyecto está en `docs/assets/logo.svg` y
`docs/assets/logo.png`.

## Pantallas propias

- **Home:** título, estado de lectura reciente, accesos a Biblioteca y Ajustes
  y **carrusel de libros** con portadas generadas (3 por página, flechas
  anterior/siguiente, contador `página / total`, fila centrada cuando hay
  menos de 3 libros y apertura directa al tocar una portada). En la cabecera
  muestra, junto a la batería y sin texto, el estado de red: **icono Wi-Fi** si
  hay conexión, **Wi-Fi tachado** si está activo pero sin enlace e **icono de
  avión** cuando el Wi-Fi del Kindle está desactivado (Modo avión). Los mismos
  iconos acompañan a la batería en Biblioteca, filtro, Lector, Índice,
  Búsqueda, Marcadores, Notas, editor de nota, Ajustes, Ajustes rápidos y
  reposo.
- **Biblioteca:** escaneo propio de `.txt`, `.html`, `.htm`, `.xhtml` y
  `.epub` con metadatos reales (título/autor/formato) y **portada real del
  EPUB** (EPUB3 `cover-image`, EPUB2 `<meta name="cover">` o respaldo `cover`)
  con caché perezosa; si no hay portada real se mantiene la miniatura generada
  (lomo, icono, título envuelto y formato).
  - Barra de herramientas con **Orden: Título / Autor / Progreso / Fecha**,
    **Vista: Lista / Rejilla** y **Filtrar**.
  - **Lista:** 5 libros por página; **Rejilla:** 3×3, 9 libros por página.
  - **Filtro en vivo:** pantalla propia con teclado móvil ES/EN reutilizado,
    recuento de resultados, Limpiar y filtro conservado al volver a la lista.
  - Portada real también en el **carrusel de Home**; preferencias
    `library_sort` y `library_view` persistidas en `settings.tsv`.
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
  - **Subrayados propios y selección libre:** botón **Subrayar** activa el
    modo de selección; tocar selecciona la palabra bajo el dedo y arrastrar
    amplía el rango por palabras dentro del párrafo, con vista previa gris y
    refresco parcial. Al soltar se guarda el rango exacto en
    `highlights.tsv` junto con su nota opcional.
  - **Notas:** botón **Notas (N)** con lista de anotaciones, extracto, nota,
    página, salto a la anotación, **Nota** (editor con teclado móvil ES/EN,
    Limpiar y Guardar) y **Quitar**. Compatible con el formato antiguo de
    subrayado de bloque completo.
  - **Barra de progreso visual:** muestra página, total, porcentaje y una barra
    rellena; tocando cualquiera de sus 20 tramos se salta al porcentaje
    correspondiente del libro.
  - **Resaltado de búsqueda:** al pulsar Buscar/Enter o un resultado, el lector
    salta a la página exacta y pinta la coincidencia con fondo gris claro.
  - **Ajustes rápidos:** botón de engranaje en la barra superior que abre un
    panel sin salir del libro con **slider táctil de luz frontal**
    (`0..24`, tocar o arrastrar), modo noche, refresco E-Ink, perfil de
    lectura, tamaño de letra (`A−`/valor/`A+`), Wi-Fi, SSH, **Suspender
    ahora** y Volver. Los cambios se aplican al momento y se persisten en
    `settings.tsv`.
  - **Entrada táctil con arrastre y scroll:** `EvdevInput` emite
    `TouchEvent::Move` y `TouchEvent::Tap` conservando el estado entre
    llamadas; `App::drag(x, y)` actualiza el slider activo, la selección de
    texto o el scroll vertical de Biblioteca (lista/rejilla) y Ajustes, con
    umbral de movimiento y supresión del toque tras arrastrar. El refresco
    parcial se usa durante el arrastre en modo Automático.
  - Zonas táctiles configurables y batería visible.
- **Ajustes:** navegación vertical en rejilla 2×2 con tipografía y controles
  más grandes y las cajas delineadas clásicas; cuatro apartados principales con
  subapartados anidados:
  - **General:** **Biblioteca** (subapartado: carpeta, libros, abrir y
    reescanear), Autoarranque NeoReader, Salir al sistema Kindle, Reposo
    automático y Suspender ahora.
  - **Lectura:** Tema Neo B/N, Modo noche, Luz frontal (slider táctil),
    Zonas táctiles y subapartados:
    - **Pantalla E-Ink:** **Refresco: Automático / Completo / Parcial**
      (`refresh_mode`), **Refresco completo cada 4/8/16/32 páginas o Nunca**
      (`full_refresh_every`), cabecera, pie, barra de progreso e indicadores
      de batería/Wi-Fi activables por separado (`show_reader_header`,
      `show_reader_footer`, `show_reader_progress`, `show_status_indicators`)
      **Mostrar reloj** (`show_clock`), **Formato 24 h / 12 h** (`clock_24h`) y
      **Pantalla de reposo: Actual / Portada / Mínima** (`sleep_screen`).
      Con la cabecera oculta, tocar el centro del lector abre Ajustes rápidos.
    - **Texto:** perfiles (**Compacto / Normal / Grande**), familia
      **Sans / Serif / Mono**, tamaño, margen lateral, margen superior, margen
      inferior, interlineado, **Justificar texto**, **Sangría** (0/1/2 em) y
      **Espacio entre párrafos** (0.0/0.5/1.0/1.5 em).
  - **Red:** subapartados **Wi-Fi** (estado, SSID/IP, activar/desactivar,
    actualizar y **Redes Wi-Fi**), **SSH** (tres modos explícitos: Desactivado
    por defecto, Clave pública y Sin contraseña con advertencia) y la opción
    directa **Modo avión: Activado/Desactivado** (equivale a desactivar/activar
    el Wi-Fi del Kindle). **Ajustes rápidos** incluye también **Modo avión** y
    un botón SSH que cicla entre los tres modos mostrando su estado real.
    - **Redes Wi-Fi:** escaneo real con `wifid`, lista paginada (5 por página)
      con SSID, señal 1–5 y estado Recordada/Protegida/Abierta. Tocar una red
      abierta o guardada conecta directamente; una protegida no guardada abre
      **Contraseña Wi-Fi** con teclado móvil ES/EN, enmascarado, Limpiar y
      validación de 8..63 caracteres. La PSK se deriva en proceso con
      PBKDF2-HMAC-SHA1 (`platform::wpa`) para no pasar la contraseña como
      argumento de proceso; la conexión crea perfil con `createProfile`
      (`smethod` según `key_mgmt`: `open`/`wpa`/`wpa2`/`sae`) y usa
      `cmConnect`; los errores y el estado se
      muestran en pantalla. Las redes recordadas del escaneo muestran un botón
      **Olvidar** que borra el perfil con `deleteProfile <netid>` y refresca
      la lista. La lista incluye también **redes guardadas** de `wifid`
      (`profileData`) aunque no aparezcan en el escaneo, marcadas `Sin señal ·
      Guardada` con su botón Olvidar. La contraseña no se guarda en
      `settings.tsv`.
  - **Sistema:** diagnóstico en vivo (batería, uptime, memoria), **Información**
    como subapartado (Dispositivo, Pantalla, Motor, Tema y créditos),
    **Reloj** (hora manual directa hora/minutos que se guarda y avanza, o la
    hora local del sistema si está desactivada; sin desfase), selector de
    **Idioma: Español / English** y subapartado **Datos y restablecimiento**
    con confirmación para restablecer ajustes de lectura/pantalla (conserva
    idioma, SSH y autoarranque), borrar progreso/marcadores/notas/último libro
    y vaciar la caché de portadas.

  Autoarranque, Modo noche, `ssh_mode`, tiempo de reposo, zonas táctiles,
  refresco E-Ink (`refresh_mode`, `full_refresh_every`), visibilidad de
  cabecera/pie/progreso/indicadores, pantalla de reposo, idioma y ajustes de
  texto (perfil, familia, tamaño, márgenes lateral/superior/inferior,
  interlineado, justificación, sangría y espacio entre párrafos) se guardan en
  `settings.tsv` mediante escritura atómica; el modo noche invierte toda la
  interfaz y el lector, el servidor SSH se arranca o detiene al momento desde
  la app según la modalidad elegida,
  la luz frontal usa `com.lab126.powerd` y Wi-Fi usa el servicio `wifid` del
  Kindle. La UI es completamente i18n ES/EN: los textos viven en
  `app/locale/es.json` y `app/locale/en.json`, se cargan con `include_str!` y
  se formatean con `app/src/i18n.rs`; el cambio de idioma se aplica al momento.
No hay migración, importación ni lectura de datos de KOReader. El progreso y el
último libro se guardan en ficheros propios:

```text
/mnt/us/neoreader/data/progress.tsv    # ruta<TAB>página<TAB>total
/mnt/us/neoreader/data/bookmarks.tsv   # ruta<TAB>bloque<TAB>carácter
/mnt/us/neoreader/data/highlights.tsv  # ruta<TAB>bloque<TAB>inicio<TAB>fin<TAB>nota
/mnt/us/neoreader/data/last_read.txt
/mnt/us/neoreader/data/settings.tsv    # autostart/night_mode/refresh_mode…
```

La biblioteca por defecto es `/mnt/us/documents` y puede cambiarse con
`--library DIR`.

## Límites de recursos y persistencia

- `neoreader-engine` expone `EngineLimits` configurable y variantes
  `*_with_limits`: por defecto 128 MiB de EPUB, 32 MiB de documento/entrada
  ZIP, 128 MiB acumulados de descompresión, 10 000 entradas, 16 MiB por imagen,
  16 MP y 1200 px de lado. Los límites se comprueban antes de reservar memoria
  o decodificar (`EngineError::ResourceLimit`).
- `platform::atomic::write_atomic` usa un temporal en el mismo directorio,
  `sync_all`, `rename` atómico y sincronización best-effort del directorio,
  limpiando temporales huérfanos. Se aplica a todos los ficheros de estado y
  ajustes (`settings.tsv`, `progress.tsv`, `last_read.txt`, `bookmarks.tsv`,
  `highlights.tsv`).

## EPUB/HTML rico y tipografía

- **Imágenes:** `img` en XHTML/EPUB y HTML local; PNG/JPEG se decodifican con
  `image` a 8 bits, se limitan a 16 MP y 1200 px de lado máximo, se escalan y
  centran conservando proporción. Si no se pueden resolver, se conserva el
  texto alternativo `alt`.
- **Estilos básicos:** `em`/`i` (cursiva sintética), `strong`/`b`, encabezados
  `h1`–`h6`, listas con viñeta, `blockquote` con sangría a ambos lados y
  alineación `center`/`right` con atributo `align` o `style`.
- **Fuentes:** Sans (Droid Sans), Serif (Liberation Serif) y Mono (Liberation
  Mono), embebidas con licencias Apache-2.0 y SIL OFL 1.1 en
  `engine/assets/`.
- **Tipografía configurable:** `LayoutConfig` incluye `font_family`,
  `justify_text`, `paragraph_indent` (em) y `paragraph_gap` (em). Cambiar
  cualquier ajuste de Texto repagina el libro manteniendo el bloque y guarda
  `settings.tsv`.
- **Perfiles:** Compacto (32 pt, márgenes 48, interlineado 1.30, párrafos
  0.35 em), Normal (38 pt, 72, 1.45, 0.50) y Grande (46 pt, 84, 1.60, 0.65).
  Ajustar a mano deja el perfil en `custom`.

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
- **Pantalla:** abre `/dev/fb0`, valida `FBIOGET_FSCREENINFO` y
  `FBIOGET_VSCREENINFO` (8 bpp, dimensiones, offsets `xoffset`/`yoffset`,
  `line_length`, límites de `smem_len` y overflow), comprueba todos los ioctl
  y hace `mmap` del rango visible con offset correcto. Escribe el bitmap de
  8 bits respetando `line_length` y refresca con `MXCFB_SEND_UPDATE_MTK`
  (GC16/Full o parcial), reintentando `EINTR`; activa el modo rápido con
  `MXCFB_SET_UPDATE_FLAGS_MTK`.
- **Entrada:** autodetecta `/dev/input/event*` por capacidades evdev
  (`EV_ABS`, `ABS_X/Y` o `ABS_MT_POSITION_X/Y` + tracking), valida rangos de
  ejes y limita coordenadas a pantalla. `--input-dev PATH` sigue disponible
  como override manual.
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

### Acceso SSH: tres modalidades explícitas

`app/src/platform/ssh/` gestiona Dropbear en `/mnt/us/neoreader/bin/dropbear`,
puerto 2222, host keys propias en `/mnt/us/neoreader/settings/SSH/` y el
firewall de iptables asociado:

- **Desactivado (por defecto en instalaciones nuevas):** no arranca Dropbear,
  retira reglas de firewall y comprueba que el puerto 2222 no quede escuchando.
- **Clave pública:** exige `authorized_keys` válido en
  `/mnt/us/neoreader/settings/SSH/authorized_keys`, arranca Dropbear con `-s`
  (contraseñas deshabilitadas) y ajusta `/tmp/root` a permisos sin escritura de
  grupo/otros para la autenticación por clave del firmware Kindle.
- **Sin contraseña (explícito):** único modo que pasa `-n` a Dropbear. La
  interfaz muestra una advertencia clara: cualquier dispositivo que alcance el
  puerto 2222 en la red puede obtener acceso root sin autenticación. No se
  activa automáticamente al actualizar desde 0.12.0 (`ssh_server=1` legado se
  ignora; hay que elegir la modalidad).

Las reglas de firewall solo quedan activas si el proceso gestionado está vivo y
el puerto escucha de verdad; al desactivar o fallar el arranque se limpian
proceso y reglas. El estado visible (`Activo`/`Detenido`) se calcula desde el
puerto real (`/proc/net/tcp*`) y el PID gestionado, por lo que no se informa
"activo" si Dropbear no está escuchando. `app/kindle/NeoReader.sh` limpia
cualquier proceso o regla restante al salir. El binario Dropbear no se versiona
en el repositorio.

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

# Ejecución real en el Kindle (framebuffer /dev/fb0 e input evdev auto-detectado)
neoreader --library /mnt/us/documents --data-dir /mnt/us/neoreader/data
neoreader --input-dev /dev/input/event1   # override manual del táctil
neoreader --ssh-mode disabled             # aplica modo SSH y sale
neoreader --ssh-mode public-key           # requiere authorized_keys válido
neoreader --once   # dibuja una pantalla y sale (prueba de framebuffer)
```

`--tap X,Y` es repetible y usa las mismas zonas táctiles que el toque real.
`--once` sirve para verificar el backend de framebuffer sin dejar el bucle
interactivo abierto.

## Verificación

- `cargo test --workspace`: 91 tests (36 del motor + 55 de la aplicación).
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: correcto.
- `cargo audit`: sin vulnerabilidades conocidas (CI).
- `cargo fmt --all --check`: correcto.
- Snapshots de host y Kindle verificados en 1236 × 1648: Home (con carrusel de
  portadas de 1, 2 y 3 libros y paginación), Biblioteca, Lector página 1/2
  (progreso, marcador, subrayado, búsqueda resaltada), Marcadores, Ajustes
  (claro, noche, Pantalla E-Ink y Texto con perfiles/fuentes), Biblioteca en
  lista/rejilla con portada real, filtro en vivo con teclado, HTML rico con
  imagen, cursiva, negrita, centrado, cita y texto justificado, panel de
  Ajustes rápidos, **slider de luz frontal**, selección libre, **Notas**
  (lista y editor) y **Redes Wi-Fi**; los PGM de Ajustes coinciden píxel a
  píxel entre x86_64 y ARMv7.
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
- Búsqueda/filtro y ordenación en la Biblioteca (hecho en 0.5.0).
- Portada real del EPUB combinada con la miniatura generada (hecho en 0.5.0).
- Selección de páginas según E-Ink y suspensión profunda.
- CSS externo de EPUB y estilos por clase.
- Gestión de energía/suspensión propia para uso diario sin KOReader.
