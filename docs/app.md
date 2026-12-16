# NeoReader autónomo 0.2.0

`neoreader-app` v0.2.0 es la primera aplicación autónoma de NeoReader para
Kindle: no carga Lua, no usa módulos de KOReader, no lee sus ajustes ni
escribe en sus directorios. Usa el motor Rust `neoreader-engine 0.2.0` y pinta
su propia interfaz directamente en el framebuffer.

## Estructura

```text
app/
├── Cargo.toml
├── src/
│   ├── lib.rs               # App, pantallas, navegación, biblioteca y estado
│   ├── main.rs              # CLI, snapshots y bucle framebuffer/evdev
│   └── platform/
│       ├── framebuffer.rs   # /dev/fb0 + ioctl mxcfb MTK (PW5)
│       └── input.rs         # /dev/input/event* (evdev táctil)
└── ...
```

## Pantallas propias

- **Home:** título, estado de lectura reciente y acceso a Biblioteca.
- **Biblioteca:** escaneo propio de `.txt`, `.html`, `.htm`, `.xhtml` y
  `.epub`; paginación de 6 libros por página.
- **Lector:** página renderizada por `neoreader-engine`, botón Biblioteca y
  zonas táctiles izquierda/derecha para página anterior/siguiente.

No hay migración, importación ni lectura de datos de KOReader. El progreso y el
último libro se guardan en ficheros propios:

```text
/mnt/us/neoreader/data/progress.tsv   # ruta<TAB>página<TAB>total
/mnt/us/neoreader/data/last_read.txt
```

La biblioteca por defecto es `/mnt/us/documents` y puede cambiarse con
`--library DIR`.

## Plataforma Kindle

- **Pantalla:** abre `/dev/fb0`, consulta `FBIOGET_FSCREENINFO` y
  `FBIOGET_VSCREENINFO`, exige 8 bits por píxel y hace `mmap` de la memoria del
  framebuffer. Escribe el bitmap de 8 bits respetando `line_length` (padding
  incluido) y refresca con `MXCFB_SEND_UPDATE_MTK` (GC16/Full para la v0.2.0).
  Activa el modo rápido con `MXCFB_SET_UPDATE_FLAGS_MTK`.
- **Entrada:** lee eventos evdev (`EV_ABS`, `BTN_TOUCH`, `ABS_MT_TRACKING_ID`)
  y convierte el toque a coordenadas de pantalla. Por defecto usa
  `/dev/input/event1`; se puede cambiar con `--input-dev`.
- No depende de `/mnt/us/koreader`, de `fbink` ni de librerías Lua.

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

- `cargo test --workspace`: 23 tests (21 del motor + 2 de la aplicación).
- `cargo clippy --workspace --all-targets -- -D warnings`: correcto.
- `cargo fmt --all --check`: correcto.
- Snapshots de host verificados en 1236 × 1648: Home, Biblioteca y Lector
  con página 1 y página 2.
- Binario estático ARMv7 `neoreader` (1,4 MB) y `neoreader-engine` (1,3 MB)
  compilados para `armv7-unknown-linux-musleabihf`.
- Verificado en Kindle PaperWhite 5 con KOReader ausente de sus rutas activas:
  `neoreader --once` abrió framebuffer y evdev, y el framebuffer real coincidió
  píxel a píxel con el Home renderizado. Ver
  [verificación 0.2.0](audits/entrega-0.2.0.md).

## Próximos pasos

- Integrar búsqueda y TOC del motor en la pantalla del lector.
- Ajustes propios (tamaño, márgenes, interlineado).
- Refresco parcial y selección de páginas según E-Ink.
- Imágenes y estilos en EPUB.
- Gestión de energía/suspensión propia para uso diario sin KOReader.
