# Changelog

Todas las versiones notables se documentan aquí. El formato sigue
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[versionado semántico](https://semver.org/lang/es/).

## [Unreleased]

## [0.14.0] - 2026-12-17

### Added

- **Ajustes de pantalla E-Ink:** subapartado propio con modo de refresco,
  intervalo de refresco completo (`4/8/16/32/Nunca`, antes fijo en 8),
  visibilidad independiente de cabecera, pie, barra de progreso e indicadores
  de batería/Wi-Fi, y pantalla de reposo configurable (`Actual`, `Portada` o
  `Mínima`). Con la cabecera oculta, tocar el centro abre Ajustes rápidos, que
  incluye acceso directo a Biblioteca.
- **Márgenes independientes:** margen lateral, superior e inferior con
  controles propios en Lectura → Texto; los perfiles Compacto/Normal/Grande
  restablecen también los márgenes verticales.
- **Datos y restablecimiento:** subapartado en Sistema para restablecer los
  ajustes de lectura/pantalla (conserva idioma, SSH y autoarranque), borrar
  progreso, marcadores, subrayados/notas y último libro con confirmación, y
  vaciar la caché de portadas.
- **Validación de ajustes:** valores no finitos (`NaN`/`inf`) se ignoran al
  cargar `settings.tsv`, evitando impedir el arranque.
- **Scroll vertical en la app:** Biblioteca en lista/rejilla con desplazamiento
  continuo por arrastre (sin paginación) y Ajustes con zona de contenido
  desplazable; cabecera, pestañas y pie Volver permanecen fijos, como un div
  con scroll interno. Sistema y Texto recuperan espaciado amplio y se elimina
  el solapamiento de etiquetas. Umbral de arrastre, supresión del toque de
  liberación tras desplazarse y límite `scroll_max`; durante el arrastre se
  fuerza refresco completo GC16 para evitar estelas de tinta electrónica.
- **Reloj y hora manual:** **Mostrar reloj** (`show_clock`) y **Formato 24 h /
  12 h** (`clock_24h`) en **Lectura → Pantalla E-Ink**; **Sistema → Reloj**
  permite activar la **hora manual** y ajustar directamente hora y minutos
  (`clock_manual_*`), que se guarda y avanza desde ese momento; desactivada usa
  la hora local del sistema Kindle. El lector mantiene su barra compacta sin
  reloj.

## [0.13.0] - 2026-12-17

### Security

- **SSH en tres modalidades explícitas:** `SshMode::{Disabled, PublicKey,
  AllowNoPassword}` sustituye al booleano `ssh_server`; instalaciones nuevas
  arrancan desactivadas y el antiguo `ssh_server=1` no reactiva SSH al
  actualizar. Clave pública con validación de `authorized_keys` y Dropbear
  `-s`; sin contraseña solo explícito con Dropbear `-n`, advertencia visible
  en UI y CLI `--ssh-mode`. Firewall y estado real del puerto 2222; limpieza
  de proceso/reglas al desactivar o fallar.
- **Contraseñas Wi-Fi fuera de `argv`:** PSK WPA derivada en proceso con
  PBKDF2-HMAC-SHA1 (sin `wpa_passphrase` ni dependencias nuevas); contraseña
  de 8..63 caracteres o PSK hex de 64.

### Fixed

- **Persistencia atómica:** `platform::atomic::write_atomic` (temporal mismo
  directorio, `sync_all`, `rename`, sync de directorio best-effort y limpieza
  de huérfanos) aplicada a `settings.tsv`, `progress.tsv`, `last_read.txt`,
  `bookmarks.tsv` y `highlights.tsv`.
- **Motor EPUB robusto:** `EngineLimits` configurable (128 MiB EPUB, 32 MiB
  documento/entrada ZIP, 128 MiB acumulados, 10 000 entradas, 16 MiB imagen,
  16 MP/1200 px) valida tamaños, ZIP e imágenes antes de reservar/decodificar;
  nuevas variantes `*_with_limits` y `EngineError::ResourceLimit`.
- **Framebuffer e input:** validación de dimensiones, offsets, `line_length`,
  `smem_len`, overflow e ioctl antes de mmap; reintento `EINTR` en refresco;
  autodetección de táctil por capacidades evdev y validación de coordenadas
  (`--input-dev` como override manual).
- **Dependencia ZIP:** `zip` actualizado de 2.6.1 a 9.9.0 (requisito
  `>=9.0.5` en `engine/Cargo.toml`) por RUSTSEC-2026-0367/0368/0369/0429/0545/0548.
  `cargo audit` queda sin vulnerabilidades; permanece el aviso de mantenimiento
  de `ttf-parser 0.25.1` (transitiva de `fontdue`, sin versión corregida).

### Added

- ADR 0005, pruebas de las tres modalidades SSH, firewall/arranque Dropbear,
  límites EPUB/ZIP/imágenes, escrituras atómicas, PBKDF2 WPA y
  framebuffer/input; CI con `--all-features`, smoke CLI `--ssh-mode` y
  `cargo audit`.

- **Logo y capturas de ejemplo para el repositorio:** logo vectorial y PNG en
  `docs/assets/logo.{svg,png}`; galería de capturas E-Ink 1236 × 1648 de la
  app en `docs/screenshots/` (Home, Biblioteca, Lector, Ajustes rápidos, Redes
  Wi-Fi y Modo avión) enlazada desde `README.md` y `docs/app.md`; `.gitignore`
  permite el logo versionado y mantiene las capturas locales de verificación.

### Changed

- **Nombres de red anonimizados:** las capturas de ejemplo y la documentación
  usan nombres genéricos (`MiRed`, `Vecino_2G`, `Invitados`, `Casa`, `Trabajo`)
  en lugar de SSID reales del Kindle.

### Removed

- **Retirada la integración histórica con KOReader:** eliminado el código Lua
  de las fases iniciales, sus referencias en README/AGENTS/documentación y los
  documentos históricos obsoletos de integración, arquitectura de KOReader,
  reutilización de UI, diseño inicial, riesgos, entorno auditado, ADR 0001 y
  auditoría técnica antigua.

### Verified (0.14.0)

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets
  --all-features -- -D warnings`: OK.
- `cargo test --workspace`: **97 tests OK** (61 app + 30 motor + 6 integración).
- Build ARMv7 release: `neoreader` SHA-256
  `0f0313a74d554d569e80f02277eeaaedf375b1c0ee7b417fca941c1dfb16c400` y
  `neoreader-engine` SHA-256
  `ce059aff0060fb03f709c81be24dc9f20feafd839488af780ee00234772c173f`.
- Desplegado en Kindle real (`10.0.1.36:2222`): `neoreader 0.14.0`, app
  PID `10106`, Dropbear PID `10124`, acceso por clave verificado,
  `framebuffer 1236x1648`, input `/dev/input/event1`; watchdog sin fallback.
  Scroll por swipe con refresco completo GC16 al soltar: sin estelas.

### Verified (0.13.0)

- `cargo fmt --all --check`: OK.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: OK.
- `cargo test --workspace`: **91 tests OK** (55 app + 30 motor unitarios + 6
  integración), incluidos los tests nuevos de SSH, firewall, EPUB/ZIP, imágenes,
  escrituras atómicas, PBKDF2 Wi-Fi, framebuffer e input.
- `cargo audit`: 0 vulnerabilidades (solo warning de mantenimiento de
  `ttf-parser 0.25.1`, transitiva de `fontdue`, sin versión corregida).
- Build ARMv7 release correcto: `neoreader` SHA-256
  `785fd3d5d44cfa3d550cdc9313fbe27635f42c05e783bda9699848efa6a2e1e9` y
  `neoreader-engine` SHA-256
  `185a8ca1d4412d4683c60019ed0a7603fd39610f12968a8c530baa6023c2fd79`;
  ambos ELF 32-bit ARM EABI5 estáticos.
- Desplegado en Kindle real (`10.0.1.36:2222`, solo lectura después de la
  actualización): `neoreader 0.13.0` (SHA-256
  `785fd3d5d44cfa3d550cdc9313fbe27635f42c05e783bda9699848efa6a2e1e9`),
  app PID `24108`, `framebuffer 1236x1648`, input `/dev/input/event1`.
  Migración desde `0.12.0` con `ssh_server=1` legado ignorado y
  `ssh_mode=public_key` configurado: Dropbear PID `24126` con `-s` (sin `-n`),
  CWD `/mnt/us/neoreader`, clave pública autorizada, `/tmp/root` en `2700`,
  reglas iptables de 2222 activas y acceso por clave verificado.
- Sin tag ni fusión en `main`; pendiente de revisión y merge del PR.

## [0.12.0] - 2026-12-16

### Added

- **Redes Wi-Fi guardadas en la lista:** `platform::wifi::saved_networks()`
  lee `profileData` (sin exponer PSK) y `scan_wifi_networks` fusiona los
  perfiles guardados con el escaneo. Las redes guardadas fuera de alcance se
  muestran al final como `Sin señal · Guardada`, conservan su botón **Olvidar**
  y su `netid`; los perfiles visibles recuperan `known`/`netid` desde
  `profileData` si el escaneo no los trae. Tests de parseo de perfiles y de
  render/olvido de una red guardada fuera de alcance.

### Verified

- Kindle real (`10.0.1.36:2222`): `neoreader 0.12.0` desplegado (SHA-256
  `1388b205…`, app PID `17958`, Dropbear `17982`, `MiRed` conectada).
  Snapshot `verify-0120/networks.pgm` muestra las 3 redes visibles y las 2
  guardadas fuera de alcance (`Casa`, `Trabajo`) con botón
  Olvidar; 49 tests OK.

## [0.11.1] - 2026-12-16

### Changed

- **Icono de avión y estado de red sin texto:** se añade `Icon::Airplane` al
  set monocromo y se usa en el indicador de cabecera, el icono del lector y los
  botones **Modo avión** de Ajustes → Red y Ajustes rápidos. Los indicadores
  junto a la batería quedan solo con icono (Wi-Fi conectado, Wi-Fi tachado sin
  conexión o avión en Modo avión), sin etiquetas de texto; los controles Wi-Fi
  conservan `WifiOff`.

### Verified

- Kindle real (`10.0.1.35:2222`): `neoreader 0.11.1` desplegado (SHA-256
  `24216479…`, app PID `16037`, Dropbear `16061`, `MiRed` conectada).
  Snapshots `verify-0111/` muestran icono de avión en Ajustes y cabecera sin
  texto; 47 tests OK.

## [0.11.0] - 2026-12-16

### Added

- **Estado Wi-Fi/Modo avión en todas las pantallas:** el indicador de red
  acompaña a la batería en Biblioteca, filtro, Lector (icono compacto si el
  espacio del lector no permite etiqueta), Índice, Búsqueda, Marcadores, Notas,
  editor de nota, Ajustes, Ajustes rápidos y reposo, con `Wi-Fi · SSID`,
  `Wi-Fi sin conexión` o `Modo avión`.
- **Opción Modo avión:** botón directo **Modo avión: Activado/Desactivado** en
  Ajustes → Red y en Ajustes rápidos (junto a Wi-Fi y SSH). Activa/desactiva
  el Wi-Fi del Kindle mediante `wifid` y actualiza el indicador; acción
  `ToggleAirplaneMode` cubierta por test.

### Verified

- Kindle real (`10.0.1.32:2222`): `neoreader 0.11.0` desplegado (SHA-256
  `3882b9ea…`, app PID `13980`, Dropbear `14004`, `MiRed` conectada).
  Snapshots `verify-0110/` muestran el indicador en Home, Biblioteca, Lector,
  Ajustes y Ajustes rápidos, y el estado `Modo avión: activado` en snapshot;
  47 tests OK.

## [0.10.0] - 2026-12-16

### Added

- **Olvidar redes Wi-Fi guardadas:** en Ajustes → Red → Wi-Fi → Redes Wi-Fi,
  cada red recordada muestra un botón **Olvidar** que ejecuta
  `deleteProfile <netid>` en `wifid`, refresca el escaneo y muestra
  confirmación o error. `WifiNetwork` expone el `netid` del escaneo y
  `platform::wifi::forget_network(netid)` centraliza el borrado.
- **Estado de red en Home:** la cabecera muestra junto a la batería el estado
  Wi-Fi (`Wi-Fi · SSID`, `Wi-Fi sin conexión` o `Modo avión` con icono Wi-Fi
  tachado cuando el Wi-Fi está desactivado); se refresca al despertar y tras
  toques en la interfaz.
- Acción `ForgetWifiNetwork`, petición `WifiForgetRequest` y pruebas de flujo
  del botón Olvidar y de los tres estados del indicador de Home.

### Verified

- Kindle real (`10.0.1.32:2222`): `neoreader 0.10.0` desplegado (SHA-256
  `7a66ccfa…`, app PID `12873`, Dropbear `12897`, `MiRed` conectada). Los
  snapshots `verify-0100/home.pgm` y `networks.pgm` muestran `Wi-Fi ·
  MiRed`, `Modo avión` en host sin Wi-Fi y el botón **Olvidar**; 47 tests
  OK.

## [0.9.1] - 2026-12-16

### Changed

- **Refactorización total en módulos pequeños:** ningún fichero fuente `.rs`
  del workspace supera 600 líneas (máximo actual: `engine/src/render.rs` con
  543). `app/src/lib.rs` (7943 líneas) queda como fachada de ~16 y el código se
  reparte en `app/src/app/{state,types,lifecycle,selection,storage,input,render,tests}`;
  `app/src/icons.rs` pasa a `icons/{mod,data,draw}.rs`; `engine/src/book.rs` y
  `engine/src/layout.rs` se dividen en `book/{mod,loader,text,epub,html,tests}.rs`
  y `layout/{mod,metrics,paginate,tests}.rs`. Sin cambios de API pública ni de
  comportamiento.
- `platform::wifi::connect` elige `smethod` según `key_mgmt` del escaneo
  (`wpa2` por defecto, `wpa` para WPA clásico, `sae` para WPA3 puro y `wpa2`
  en redes mixtas SAE/WPA2) en vez de fijar siempre `wpa2`.

### Verified

- Kindle real (`10.0.1.32:2222`): `cmConnect MiRed` responde `rc=0` y
  mantiene `cmState=CONNECTED`, `wpa_state=COMPLETED`, IP `10.0.1.32`; perfil
  de prueba creado y eliminado vía `createProfile`/`deleteProfile <netid>`
  quedando limpio `profileData`. No hay credenciales de otra red visible para
  probar una asociación nueva; queda pendiente esa prueba manual.
- Refactorización verificada en host: `library`, `reader`, `quick` y `search`
  PGM idénticos 0.9.0→0.9.1; `home`/`settings`/`wifi`/`networks` solo cambian
  los dígitos de versión. Build ARMv7 0.9.1 (`0c3154f1…`) desplegado en Kindle
  (`neoreader 0.9.1`, app PID `11132`, `MiRed` conectada) con snapshots
  `verify-091` comparados frente a `verify-090`.

## [0.9.0] - 2026-12-16

### Added

- **Selector de redes Wi-Fi en NeoReader:** Ajustes → Red → Wi-Fi → **Redes
  Wi-Fi**:
  - escaneo real vía `com.lab126.wifid` (`scan`, `scanState`, `scanList`) con
    SSID, señal 1–5, estado **Recordada / Protegida / Abierta**, deduplicado y
    ordenado por señal;
  - conexión de redes abiertas o ya guardadas mediante `cmConnect`;
  - pantalla de **Contraseña Wi-Fi** con teclado móvil ES/EN, enmascarado,
    Limpiar y validación mínima de 8 caracteres;
  - creación de perfil en `wifid` con `createProfile` (PSK generada con
    `wpa_passphrase`) y conexión `cmConnect`, con estado/errores y vuelta a la
    página Wi-Fi;
  - paginación de 5 redes por página, botón Actualizar y aviso si Wi-Fi está
    desactivado con botón para activarlo.
- `platform::wifi` añade `WifiNetwork`, `scan_networks()`, `connect()` y test de
  parseo/deduplicación de `scanList`.
- El estado/error de conexión se muestra en las pantallas Wi-Fi; la contraseña
  no se guarda en `settings.tsv` (solo se entrega a `wifid`).

## [0.8.0] - 2026-12-16

### Added

- **Selección libre de texto**: en modo **Subrayar**, tocar selecciona la
  palabra bajo el dedo y arrastrar amplía la selección por palabras dentro del
  párrafo; durante el arrastre se muestra selección gris con refresco parcial
  y al soltar se guarda el rango exacto (`block_index`, `char_start`,
  `char_end`), no el párrafo completo.
- **Notas en anotaciones**: `highlights.tsv` guarda rango y nota; carga
  compatibilidad con el formato antiguo de bloque completo. Botón **Notas** en
  el lector con lista de anotaciones, extracto, nota, página, salto a la
  anotación, edición de nota con teclado móvil y eliminación.
- **Editor de notas** con teclado ES/EN reutilizado, Limpiar y Guardar;
  persistencia en `highlights.tsv`.
- Barra inferior del lector reorganizada: progreso más compacto,
  **Marcadores**, **Subrayar** y **Notas (N)**.

## [0.7.1] - 2026-12-16

### Fixed

- **Entrada táctil bloqueada tras el slider:** `EvdevInput` conserva
  `x`/`y`/`down`/`pending_move` entre llamadas a `wait_touch_timeout`; un toque
  normal emite `Move` al pulsar y `Tap` al soltar, por lo que la UI sigue
  respondiendo a toques y arrastres. Test de regresión press → move → release.

## [0.7.0] - 2026-12-16

### Added

- **Slider táctil de luz frontal** en **Ajustes rápidos** y en **Ajustes →
  Lectura**: barra de 0 al máximo (`24` en PaperWhite 5) con relleno y tirador,
  tocable en cualquier punto para fijar el nivel y **arrastrable en vivo**.
- **Entrada táctil con movimiento**: `EvdevInput` añade `TouchEvent::{Move,Tap}`
  y `wait_touch_timeout`; el bucle principal coalesce eventos, actualiza la luz
  y usa refresco parcial durante el arrastre en modo Automático.
- `App::drag(x, y)` aplica el arrastre solo sobre controles deslizantes.

### Changed

- Sustituidos los botones `−` / `+` de luz frontal por el slider en el panel
  rápido y en Ajustes → Lectura.

## [0.6.0] - 2026-12-16

### Added

- **Menú de ajustes rápidos en el lector**: botón de engranaje en la barra
  superior del lector que abre un panel sin salir del libro con:
  - luz frontal (`−` / nivel / `+`);
  - modo noche y refresco E-Ink (`Automático / Completo / Parcial`);
  - perfil de lectura cíclico (`Compacto / Normal / Grande`), tamaño de letra
    (`A−` / valor / `A+`);
  - Wi-Fi y servidor SSH;
  - **Suspender ahora** y cierre del panel.
  Los cambios se aplican al momento, repaginan cuando corresponde y se
  persisten en `settings.tsv`; `A±` pasa el perfil a `Custom`.

## [0.5.1] - 2026-12-16

### Added

- **CI en GitHub Actions** (`.github/workflows/ci.yml`): formato
  (`cargo fmt --all --check`), Clippy `-D warnings`, tests del workspace,
  smoke tests de CLI/snapshots, build de binarios estáticos ARMv7 y
  validación de Conventional Commits en pull requests.
- **Toolchain fijada** en `rust-toolchain.toml` (Rust 1.95.0 con `clippy` y
  `rustfmt`) y script `scripts/check-commit-messages.sh`.
- Badge de CI en `README.md` y documentación de la CI en `AGENTS.md`,
  `docs/decisions/0004-versionado-y-release.md` y `docs/roadmap.md`.

## [0.5.0] - 2026-12-16

### Added

- **Biblioteca completa**:
  - **Ordenación** por **Título**, **Autor**, **Progreso** y **Fecha** de
    modificación, con ciclado desde la barra de herramientas y persistencia
    (`library_sort`).
  - **Filtro/búsqueda en vivo** dentro de la biblioteca con pantalla propia,
    teclado móvil reutilizado ES/EN, recuento de resultados, botón Limpiar y
    conservación del filtro al volver a la lista.
  - **Vista Lista y Rejilla** (`library_view`): 5 libros por página en lista y
    9 en rejilla 3×3, con portada, título, autor, formato/progreso y apertura
    directa.
  - **Portada real del EPUB**: el motor añade `read_book_cover(path)` y
    resuelve EPUB3 (`properties="cover-image"`), EPUB2 (`<meta name="cover">`)
    y respaldo por id/href `cover`; la app cachea las portadas de forma
    perezosa y las muestra en Biblioteca (lista/rejilla) y en el carrusel de
    Home. Si no hay portada real se mantiene la portada generada.
  - `LibraryEntry` incluye `modified` (fecha de modificación) y
    `read_book_cover` se exporta desde el motor.

## [0.4.0] - 2026-12-16

### Added

- **EPUB/HTML más rico**:
  - **Imágenes** PNG/JPEG de EPUB y HTML local: se decodifican a escala de
    gris, se limitan a 16 MP y lado máximo 1200 px, se escalan conservando
    proporción dentro del ancho de página y se centran en su propia página o
    tras el texto. Si falta una imagen se conserva el `alt` como párrafo.
  - **Estilos básicos**: `em`/`i` (cursiva sintética), `strong`/`b`,
    encabezados, listas con viñeta, `blockquote` con sangría a ambos lados y
    alineación `center`/`right` mediante atributo `align` o `style`.
  - **Familias de fuente embebidas**: Sans (Droid Sans), Serif (Liberation
    Serif) y Mono (Liberation Mono), con sus licencias Apache-2.0 y SIL OFL
    1.1 en `engine/assets/`.
  - **Tipografía configurable** en Ajustes → Lectura → Texto: perfiles
    **Compacto / Normal / Grande** (o `Custom` al ajustar a mano), familia
    **Sans / Serif / Mono**, **Justificar texto**, **Sangría** 0/1/2 em y
    **Espacio entre párrafos** 0.0/0.5/1.0/1.5 em; todo se aplica al momento,
    repagina y se persiste en `settings.tsv`.
  - Motor: `LayoutConfig` añade `font_family`, `justify_text`,
    `paragraph_indent` y `paragraph_gap` (por defecto 0.5); `Block` incorpora
    `style`, `emphasis` e `image`; nuevo `PlacedImage` y render de imágenes,
    negrita/cursiva por glifo y alineación/justificación propias.
- **Dependencia de imágenes:** `image 0.25.10` con solo `png` y `jpeg`
  (decodificación en Rust, compatible con ARMv7 musl) para EPUB/HTML.

## [0.3.0] - 2026-12-16

### Added

- **E-Ink y rendimiento**:
  - **Refresco parcial configurable** en Ajustes → Lectura → **Pantalla E-Ink**
    (`refresh_mode` en `settings.tsv`): **Automático** (parcial al pasar
    página, completo al cambiar de pantalla/reposo y GC16 de limpieza cada 8
    páginas), **Completo** (siempre GC16) y **Parcial** (modo rápido siempre,
    con completo al entrar/salir de reposo y en el primer fotograma). El bucle
    de la app pasa `App::last_refresh_full()` a `Framebuffer::present`.
  - **Caché de páginas** en memoria (8 páginas, LRU) por libro/documento con
    contadores `hits`/`misses`; el render de marcas de búsqueda y subrayados es
    incremental sobre la página cacheada mediante
    `Engine::apply_page_marks`, sin volver a rasterizar glifos.
  - **Optimización con EPUB reales**: `read_book_metadata` lee solo
    `container.xml` + OPF para la Biblioteca (sin descomprimir el spine),
    `scan_library` usa esa sonda rápida y `search_book` calcula offsets de
    carácter de forma incremental. Nueva CLI `neoreader-engine bench`.
- **Carrusel de libros en la pantalla principal**: 3 portadas generadas por
  página (lomo, icono, título envuelto y formato), título/autor/progreso bajo
  cada portada, flechas anterior/siguiente, indicador `página / total`,
  adaptación a bibliotecas con 1–2 libros (fila centrada) y apertura directa
  del libro al tocar su portada. Estado `home_carousel_page` en la app.
- **Lector avanzado**:
  - **Marcadores propios** por página y por libro en `bookmarks.tsv`, con botón
    Marcar/Marcado en la barra superior, lista de marcadores con extracto,
    salto a su página, eliminación y paginación.
  - **Subrayados propios** de párrafo en `highlights.tsv`: modo Subrayar que
    permite tocar un párrafo para subrayarlo o quitar el subrayado, dibujado
    con línea propia bajo cada línea del bloque.
  - **Barra de progreso visual** en el lector con porcentaje, página actual y
    salto directo tocando cualquiera de sus 20 tramos de porcentaje.
  - **Resaltado de coincidencias de búsqueda** en la página del libro:
    `SearchSubmit` y los resultados salen al bloque y rango exactos y muestran
    la coincidencia con fondo gris.
  - Motor: `PlacedGlyph.source_index`, `HighlightRange`,
    `PagedBook::first_position_on_page` / `page_for_position` y
    `Engine::render_page_marked` para fondo de búsqueda y subrayados.

- **Miniaturas/portadas generadas en la Biblioteca**: cada libro muestra una
  portada visual (lomo, icono, título envuelto y formato), título/autor reales
  desde los metadatos del libro y progreso; filas más grandes con 5 libros por
  página.

- **Índice/TOC en el lector**: botón Índice en la barra superior, lista de
  capítulos con página destino, salto directo al capítulo y paginación de TOC.
  El motor añade `Line.block_index` y `PagedBook::first_block_on_page` /
  `page_for_block`.
- **Ajustes de texto** en Ajustes → Lectura → Texto: tamaño de letra (24–64 pt),
  márgenes (24–180 px) e interlineado (1.0–2.4); se aplican al instante,
  repaginan el libro abierto conservando el bloque y se guardan en
  `settings.tsv`.
- **Búsqueda de texto en el lector** con pantalla propia y teclado virtual
  estilo móvil: teclas grandes (104 px), **Mayús**, capa **?123/ABC** con
  números/símbolos/acentos, distribuciones **ES** y **EN** seleccionables y
  persistidas en `settings.tsv`, teclas de coma, espacio, punto, **Borrar**,
  **Buscar/Enter** y **Limpiar** dentro del campo, búsqueda en vivo sobre
  `Book::search`, resultados con extracto y página destino, y salto directo a
  la página del resultado.

- Indicador de **batería siempre visible** (icono IconMCP según nivel/carga y
  porcentaje) en Home, Biblioteca, Lector, Ajustes y pantalla de reposo, con
  refresco al despertar y después de cada toque (`battLevel`/`isCharging`).

- Integración Kindle:
  - **Autoarranque real** mediante hook gestionado `/mnt/us/emergency.sh`
    (KMC `framework_ready`) y marcador `autostart.enabled`; verificado con
    reinicio real del Kindle que relanzó app + SSH.
  - **Luz frontal** en Ajustes → Lectura, leyendo `flIntensity`/`flMaxIntensity`
    de `com.lab126.powerd` y aplicando `lipc-set-prop` (24/24 verificado en PW5).
  - Botón **Salir al sistema Kindle** que devuelve el control a `lab126_gui`.
  - **Reposo automático** configurable (0/1/5/15/30 min) y **Suspender ahora**:
    pantalla de reposo propia, luz frontal apagada durante el reposo y despertar
    con un toque; timeout de entrada con `poll()`.
  - **Zonas táctiles** Estándar/Invertidas persistidas en `settings.tsv` para el
    lector.
- **Ajustes ampliado y con letra/controles más grandes**: navegación vertical
  2×2 (General, Lectura, Red, Sistema) con cajas delineadas clásicas y
  subapartados anidados **Biblioteca** (en General) e **Información** (en
  Sistema), además de diagnóstico en vivo (batería, uptime, memoria) y
  acciones de biblioteca (abrir/reescanear).
- **i18n ES/EN completo** con catálogos JSON `app/locale/es.json` y
  `app/locale/en.json`, cargador propio en `app/src/i18n.rs` (sin dependencias
  nuevas) y selector **Idioma** en Sistema persistido en `settings.tsv`.

- Pantalla **Ajustes** propia en la app Rust con Dispositivo, Pantalla, Motor,
  Tema, Autoarranque NeoReader, Modo noche y Volver; estado en
  `settings.tsv`, modo noche invertido en toda la UI/lector y renderizador de
  iconos monocromo compatible con IconMCP (`app/src/icons.rs`, licencia MIT en
  `app/assets/ICONMCP_LICENSE.txt`). La pantalla se divide en pestañas
  **General**, **Lectura** y **Red**; Red contiene los subapartados **Wi-Fi**
  (estado, SSID/IP, activar/desactivar y actualizar) y **SSH**. Acceso desde
  Home y pruebas de host/Kindle.

- Scriptlet de Kindle (`app/kindle/NeoReader.sh`) para lanzar la app Rust desde
  la biblioteca/KPM, parar `lab126_gui` durante la lectura y rearrancarlo al
  salir.
- Servidor SSH de desarrollo propio ligado al ciclo de vida de NeoReader:
  Dropbear en `/mnt/us/neoreader/bin/dropbear`, puerto 2222, host key propia en
  `/mnt/us/neoreader/settings/SSH/` y limpieza de firewall/proceso al salir.
  La app lo arranca, lo detiene y lo controla desde el interruptor
  **Servidor SSH** de Ajustes (`ssh_server` en `settings.tsv`).

### Changed

- **Versionado de workspace:** versión única en `[workspace.package]`
  (`0.3.0`) heredada por `neoreader-engine` y `neoreader-app`, dependencia
  interna por workspace y política de SemVer/tags/CHANGELOG en
  `docs/decisions/0004-versionado-y-release.md`.

## [0.2.0] - 2026-12-16

### Added

- **Aplicación autónoma Rust `neoreader-app 0.2.0`** (`app/`, binario
  `neoreader`), sin dependencia ni compatibilidad con KOReader:
  - pantallas propias Home, Biblioteca y Lector;
  - biblioteca propia que escanea TXT, HTML/XHTML y EPUB;
  - persistencia propia en `/mnt/us/neoreader/data/` (`progress.tsv` y
    `last_read.txt`), sin `DocSettings`, `ReadHistory` ni `ReadCollection`;
  - framebuffer directo `/dev/fb0` mediante ioctls mxcfb MTK y entrada táctil
    evdev, sin `fbink` ni módulos Lua;
  - CLI de pruebas con `--snapshot`, `--open`, `--page`, `--tap`, `--list`,
    `--once`, `--library`, `--data-dir`, `--fb-dev` e `--input-dev`;
  - binario estático ARMv7 para Kindle PaperWhite 5.
- **Motor Rust `neoreader-engine 0.2.0`** (`engine/`):
  - lectura de TXT (UTF-8/Windows-1252), HTML/XHTML y EPUB sin DRM;
  - tokenizador XML/HTML, contenedor/OPF/spine/NCX y decodificación de
    entidades propios;
  - índice TOC desde NCX o desde encabezados;
  - búsqueda de texto insensible a mayúsculas con bloque, offsets y extracto;
  - primitivas de UI `Bitmap::fill_rect`, `Engine::measure_text` y
    `Engine::draw_text`;
  - layout, ajuste de palabras, estilos de encabezado, paginación determinista
    y render propio a bitmap de 8 bits/PGM;
  - fuentes Droid Sans regular/bold embebidas (Apache-2.0);
  - CLI `neoreader-engine` (`info`, `pages`, `toc`, `search`, `text`, `render`);
  - ejemplo EPUB de tres capítulos con NCX y dos páginas de lectura;
  - ADR 0002 actualizado, ADR 0003 y documentos `docs/engine.md` y
    `docs/app.md`;
  - 21 tests del motor + 2 tests de la aplicación = 23 tests OK; clippy
    `-D warnings` y formato limpios; binarios estáticos ARMv7 compilados y
    ejecutados en Kindle PaperWhite 5 con KOReader fuera de sus rutas activas
    (`docs/audits/entrega-0.2.0.md`).

## [0.1.0] - 2026-12-16

- Prototipo inicial de interfaz, retirado en la 0.2.0 al pasar a la aplicación
  Rust autónoma.
