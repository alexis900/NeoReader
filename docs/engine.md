# Motor de lectura Rust 0.1.0

`neoreader-engine` es el motor de lectura propio de NeoReader, escrito en Rust
desde cero y verificado en el Kindle PaperWhite 5. No utiliza KOReader,
crengine, MuPDF ni FreeType para interpretar el documento.

## Alcance v0.1.0

Incluido:

- Lectura de **TXT** UTF-8 (con BOM) y Windows-1252 como respaldo.
- Lectura de **HTML/XHTML** y **EPUB sin DRM**.
- Extracción propia de `META-INF/container.xml`, OPF (`title`, `creator`,
  manifest, spine) y XHTML del spine.
- Modelo de bloques: párrafos, encabezados `h1`–`h6`, listas simples y saltos
  `br`.
- Decodificación de entidades XML/HTML habituales (`&amp;`, `&nbsp;`, `&#...;`,
  acentos, comillas, etc.).
- Maquetación propia: márgenes, tamaño de cuerpo, altura de línea, separación
  de párrafos, escalado de encabezados, ajuste de palabras y corte de palabras
  largas por caracteres.
- Paginación determinista a 1236 × 1648 píxeles por defecto (PaperWhite 5).
- Renderizado propio de glifos a un mapa de bits de 8 bits en escala de grises
  (0 negro, 255 blanco) y salida PGM.
- CLI `neoreader-engine` con `info`, `pages`, `text` y `render`.
- Binario estático ARMv7 (`armv7-unknown-linux-musleabihf`) ejecutado en el
  Kindle real.

Fuera de v0.1.0:

- Imágenes, CSS, fuentes incrustadas, ligaduras y shaping completo.
- Justificación, partición silábica y kerning avanzado.
- PDF, DjVu, MOBI/AZW3, KFX y DRM.
- Selección de texto, búsqueda, anotaciones, diccionario y navegación TOC.
- Caché incremental de páginas y adaptador LuaJIT/FFI para la UI.
- Paginación dependiente del ancho de imágenes o de estilos complejos.

## Qué es propio y qué son dependencias

Propio:

- Tokenizador XML/HTML y decodificador de entidades (`src/markup.rs`).
- Lector TXT/HTML/EPUB (contenedor, OPF, spine y extracción de texto) en
  `src/book.rs`.
- Modelo de bloques y documento.
- Medición de palabras, kerning básico de pares, ajuste de líneas y paginación
  estimada/real en `src/layout.rs`.
- Composición de glifos rasterizados en bitmap y volcado PGM en
  `src/render.rs`.
- API pública, CLI y pruebas.

Dependencias mínimas:

| Crate | Uso | Motivo |
|---|---|---|
| `fontdue 0.9.5` | Parseo y rasterizado de glifos TrueType | No se reimplementa un rasterizador de fuentes en 0.1.0 |
| `zip 2.6.1` | Contenedor ZIP/EPUB y DEFLATE | No se reimplementa el contenedor ZIP en 0.1.0 |

Las fuentes embebidas son **Droid Sans** y **Droid Sans Bold** (Apache-2.0),
con su licencia en `engine/assets/DROID_FONT_LICENSE.txt`.

## Uso

```bash
cargo run --release -p neoreader-engine -- --version
cargo run --release -p neoreader-engine -- info engine/examples/sample.epub
cargo run --release -p neoreader-engine -- pages engine/examples/sample.epub
cargo run --release -p neoreader-engine -- render engine/examples/sample.epub --page 1 --out page-001.pgm
```

Opciones de `render`: `--page N`, `--out PATH`, `--width N`, `--height N`,
`--font-size N`. La salida es un PGM P5 de 8 bits que puede convertirse a PNG
para inspección.

## Arquitectura

```text
engine/
├── Cargo.toml
├── assets/
│   ├── DroidSans.ttf
│   ├── DroidSans-Bold.ttf
│   └── DROID_FONT_LICENSE.txt
├── examples/
│   ├── sample.txt
│   └── sample.epub
├── src/
│   ├── lib.rs        # API pública
│   ├── main.rs       # CLI
│   ├── book.rs       # TXT/HTML/EPUB → Book { metadata, blocks }
│   ├── markup.rs     # tokenizador XML/HTML y entidades
│   ├── layout.rs     # LayoutConfig → PagedBook { pages, lines, glyphs }
│   ├── render.rs     # Engine: fuentes, rasterización, Bitmap, PGM
│   └── error.rs
└── tests/
    └── integration.rs
```

Flujo:

```text
open_book(path)
   └─ TXT / HTML / EPUB → Book (metadatos + bloques)
        └─ Engine::paginate(book, LayoutConfig)
             └─ PagedBook (páginas → líneas → glifos con x y baseline)
                  └─ Engine::render_page(doc, page_number)
                       └─ Bitmap 1236×1648 gris 8 bits → PGM
```

## Verificación

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Resultado de la v0.1.0:

- `cargo test --workspace`: 16 tests OK (12 unitarios + 4 de integración).
- `cargo clippy --workspace --all-targets -- -D warnings`: sin avisos.
- `cargo fmt --all --check`: correcto.
- Host: renderizado de `engine/examples/sample.epub` en 1236×1648, 2 páginas.
- Kindle: binario estático ARMv7 ejecutado en el dispositivo:
  - `neoreader-engine 0.1.0`
  - `Format: EPUB`, `Title: El motor propio de NeoReader`,
    `Blocks: 14`, `Words: 306`
  - `Layout: 1236x1648 px, 2 pages (21 lines on page 1)`
  - `page 1: 21 lines, 867 glyphs`
  - `page 2: 15 lines, 644 glyphs`
  - `render --page 1` y `render --page 2` generaron PGM de 1236×1648.

Evidencia visual local (no versionada en GitHub):
`docs/assets/engine-page1.png` y `docs/assets/engine-page2.png`, generados a
partir de los PGM producidos en el Kindle y con SHA-256 coincidente al
copiarlos al host. Se excluyen del repositorio por decisión expresa de no subir
imágenes de momento.

## Compilación para el Kindle

Requisitos actuales del entorno de desarrollo: Rust 1.95 y el target
`armv7-unknown-linux-musleabihf`.

```bash
rustup target add armv7-unknown-linux-musleabihf
RLD="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_LINKER="$RLD" \
  cargo build --release --workspace --target armv7-unknown-linux-musleabihf
```

El resultado es un ELF ARM de 32 bits **estático**, sin dependencias de las
bibliotecas de KOReader. En el Kindle de pruebas se desplegó en
`/mnt/us/neoreader/engine/` y se ejecutó directamente por SSH:

```text
/mnt/us/neoreader/engine/neoreader-engine info /mnt/us/neoreader/engine/examples/sample.epub
/mnt/us/neoreader/engine/neoreader-engine pages /mnt/us/neoreader/engine/examples/sample.epub
/mnt/us/neoreader/engine/neoreader-engine render /mnt/us/neoreader/engine/examples/sample.epub \
  --page 2 --out /mnt/us/neoreader/engine/render/page-002.pgm
```

## Próximos pasos del motor

1. API C ABI (`cdylib`/FFI) estable para LuaJIT y adaptador en
   `NeoReader.koplugin/services/reader.lua`.
2. Pantalla de lectura propia que consuma `PagedBook`/`Bitmap`.
3. Imágenes, estilos básicos y EPUB más completo.
4. Búsqueda, selección, TOC, marcadores y persistencia compatible.
5. Caché de páginas y optimización de memoria en el PaperWhite 5.
