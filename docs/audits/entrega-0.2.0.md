# Verificación de la entrega 0.2.0 en Kindle

- **Fecha:** 2026-12-16
- **Dispositivo:** Kindle PaperWhite 5 (`armv7l`, kernel `4.9.77-lab126`)
- **Pantalla:** 1236 × 1648 visibles, 8 bits por píxel, `line_length = 1248`
- **Entrada táctil:** `/dev/input/event1` (evdev)
- **Estado:** verificado en dispositivo real

## Binarios desplegados

```text
/mnt/us/neoreader/neoreader                       1,4 MB  ELF ARM EABI5 estático
/mnt/us/neoreader/engine/neoreader-engine         1,3 MB  ELF ARM EABI5 estático
/mnt/us/neoreader/engine/examples/sample.epub
/mnt/us/neoreader/engine/examples/sample.txt
```

`neoreader --version` → `neoreader 0.2.0`.
`neoreader-engine --version` → `neoreader-engine 0.2.0`.

## Verificación sin KOReader activo

Para comprobar que la aplicación no depende de KOReader, sus rutas activas se
apartaron temporalmente a copias ocultas y reversibles:

```text
/mnt/us/koreader                  → /mnt/us/.koreader.disabled-verify
/mnt/us/documents/KOReader.sh     → /mnt/us/.KOReader.sh.disabled-verify
/mnt/us/documents/KOReader.sh.sdr → /mnt/us/.KOReader.sh.sdr.disabled-verify
```

Resultado comprobado en el Kindle:

```text
active koreader path: absent
active launcher: absent
```

El servidor SSH siguió funcionando con KOReader ausente. Nota de desarrollo:
`scp` moderno intenta SFTP y el servidor SFTP configurado apuntaba a
`/mnt/us/koreader/sftp-server`, así que para transferir archivos en ese estado
se usaron `ssh` y `cat`; la aplicación desplegada no usa SSH ni ese binario.

## Resultados en el dispositivo

Con KOReader ausente de sus rutas activas:

```text
neoreader --library engine/examples --list
  NeoReader 0.2.0 — 2 libros en engine/examples
  sample.epub  engine/examples/sample.epub
  sample.txt   engine/examples/sample.txt

neoreader ... --snapshot home.pgm
  snapshot Home 1236x1648 ink 0.93%
neoreader ... --snapshot library.pgm --tap 618,802
  snapshot Library 1236x1648 ink 1.04%
neoreader ... --snapshot reader1.pgm --tap 618,802 --tap 618,272
  snapshot Reader 1236x1648 ink 7.36%
neoreader ... --snapshot reader2.pgm --tap 618,802 --tap 618,272 --tap 1100,900
  snapshot Reader 1236x1648 ink 4.75%

neoreader ... --once
  NeoReader 0.2.0 standalone: framebuffer 1236x1648, library engine/examples
  exit code 0
```

`--once` abre `/dev/fb0`, abre `/dev/input/event1`, escribe el bitmap Home y
sale tras refrescar. La lectura posterior de `/dev/fb0` (1648 filas de 1248
bytes) coincide byte a byte en los 1236 píxeles visibles y en el relleno blanco
de 12 bytes de cada fila con `home.pgm`.

Persistencia propia creada durante la prueba:

```text
verify-nokoreader/data/progress.tsv  →  engine/examples/sample.epub<TAB>2<TAB>2
```

## Motor 0.2.0 en el Kindle

```text
neoreader-engine info engine/examples/sample.epub
  NeoReader Engine 0.2.0
  Format: EPUB
  Title: El motor propio de NeoReader
  Author: NeoReader
  Blocks: 14
  Words: 299
  TOC entries: 3
  Layout: 1236x1648 px, 2 pages (21 lines on page 1)

neoreader-engine toc engine/examples/sample.epub
  TOC: 3 entradas
  bloque   1: Capítulo 1: Desde cero
  bloque   5: Capítulo 2: Pruébalo en el Kindle
  bloque  10: Capítulo 3: Paginación

neoreader-engine search engine/examples/sample.epub rust
  Búsqueda "rust": 1 resultados
  bloque   2 [65-69]: … lectura propio, escrito en Rust, que no utiliza KOReader, c…
```

## Comparación host x86_64 / Kindle ARMv7

- Home y Biblioteca: PGM idénticos byte a byte.
- Lector página 1 y página 2: 1 píxel con diferencia de 1 nivel de gris en cada
  página (redondeo de coma flotante entre arquitecturas), imperceptible y sin
  efecto en el texto.
- Framebuffer real: idéntico al PGM Home del propio dispositivo.

## Host

```text
cargo fmt --all --check                       OK
cargo clippy --workspace --all-targets -- -D warnings  OK
cargo test --workspace                       23 tests OK (21 motor + 2 app)
```

Los PGM, RAW, PNG y capturas de esta verificación quedan en local
(`/tmp/opencode/kindleverify*`, `docs/assets/*.png`) y no se suben a GitHub.
