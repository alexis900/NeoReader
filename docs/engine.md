# Motor de lectura Rust 0.2.0

`neoreader-engine` es el motor propio de NeoReader: lectura, maquetación,
paginación y render de páginas en Rust, sin KOReader, crengine, MuPDF ni
FreeType. La versión 0.2.0 añade índice TOC, búsqueda, primitivas de dibujo y marcado
de páginas (resaltado de búsqueda y subrayados persistentes) para que la
aplicación autónoma pueda construir su propia interfaz.

## Novedades 0.2.0 respecto a 0.1.0

- **TOC EPUB:** lee el NCX declarado en el OPF y mapea cada `content src` al
  bloque de inicio de su documento del spine. Si no hay NCX, genera el índice a
  partir de los encabezados.
- **Mapa bloque→página y carácter→página:** cada `Line` conserva
  `block_index`; cada `PlacedGlyph` conserva `source_index` (posición del
  carácter en el bloque original). `PagedBook` expone `first_block_on_page`,
  `page_for_block`, `first_position_on_page` y `page_for_position` para TOC,
  marcadores y repaginación conservando la posición exacta.
- **Marcado incremental:** `HighlightRange { block_index, char_start, char_end }`,
  `Engine::render_page_marked` y `Engine::apply_page_marks(bitmap, ...)` pintan
  el fondo gris de búsqueda y subrayados sobre un bitmap ya renderizado, sin
  volver a rasterizar glifos; la app lo usa con su caché LRU de páginas.
- **Sonda rápida de metadatos:** `read_book_metadata(path)` obtiene título,
  autor y formato; para EPUB solo lee `container.xml` y el OPF. La biblioteca
  evita descomprimir el spine para escanear.
- **Benchmark:** `neoreader-engine bench <libro>...` mide metadatos, open,
  paginación, render base y marcas incrementales por libro y totales.
- **Búsqueda:** `Book::search(query)` / `search_book` recorren todos los bloques
  sin distinguir mayúsculas, devuelven bloque, offsets de caracteres y un
  extracto de contexto; la app usa esos offsets para resaltar y saltar a la
  página exacta.
- **Primitivas UI:** `Bitmap::fill_rect`, `Engine::measure_text` y
  `Engine::draw_text` con primer plano configurable (texto negro o blanco sobre
  fondo invertido), reutilizando las fuentes embebidas y el rasterizado del
  motor.
- **CLI:** nuevos comandos `toc <libro>`, `search <libro> <texto>` y
  `bench <libro>...`; `info` informa del número de entradas de TOC.
- Ejemplo EPUB actualizado con tres capítulos, NCX real y dos páginas de
  lectura en 1236 × 1648.

## Alcance actual

Incluido:

- TXT UTF-8 (BOM opcional) y Windows-1252 de respaldo.
- HTML/XHTML y EPUB sin DRM.
- Contenedor EPUB, OPF, manifest, spine, NCX, extracción XHTML y entidades
  XML/HTML con implementación propia.
- Modelo de bloques: párrafos, encabezados `h1`–`h6`, listas simples y `br`.
- Layout propio: márgenes, cuerpo, interlineado, separación de párrafos,
  encabezados escalados, ajuste de palabras, kerning de pares y corte de
  palabras largas.
- Paginación determinista (PaperWhite 5: 1236 × 1648 por defecto).
- Render a bitmap gris de 8 bits y salida PGM.
- API pública, CLI y pruebas.

Fuera de 0.2.0:

- Imágenes, CSS, fuentes incrustadas, ligaduras/shaping completo.
- Justificación, partición silábica y búsqueda con índices.
- PDF, DjVu, MOBI/AZW3, KFX y DRM.
- Selección libre de texto por rango arbitrario dentro del párrafo y
  diccionario (marcadores y subrayados de párrafo ya están en la app).
- Caché incremental de páginas y adaptador FFI/C ABI.

## Propio frente a dependencias

Propio:

- Tokenizador XML/HTML y entidades (`src/markup.rs`).
- Parser TXT/HTML/EPUB, OPF, spine, NCX y extracción de bloques (`src/book.rs`).
- Búsqueda, TOC y modelo de documento.
- Layout, medición de palabras, ajuste y paginación (`src/layout.rs`).
- Composición de glifos, bitmap, primitivas de UI y PGM (`src/render.rs`).
- CLI, API y pruebas.

Dependencias mínimas:

| Crate | Uso |
|---|---|
| `fontdue 0.9.5` | Parseo y rasterizado de glifos TrueType |
| `zip 2.6.1` | Contenedor ZIP/EPUB y DEFLATE |

Fuentes embebidas: **Droid Sans** y **Droid Sans Bold** (Apache-2.0), con
licencia en `engine/assets/DROID_FONT_LICENSE.txt`.

## Arquitectura

```text
engine/
├── Cargo.toml
├── assets/                  # fuentes y licencia
├── examples/                # sample.txt y sample.epub (3 capítulos, NCX)
├── src/
│   ├── lib.rs               # API pública
│   ├── main.rs              # CLI info/pages/render/toc/search/text
│   ├── book.rs              # TXT/HTML/EPUB → Book { metadata, blocks, toc }
│   ├── markup.rs            # tokenizador XML/HTML + entidades
│   ├── layout.rs            # LayoutConfig → PagedBook
│   ├── render.rs            # Engine, Bitmap, draw_text/fill_rect, PGM
│   └── error.rs
└── tests/integration.rs
```

Flujo:

```text
read_book_metadata(path) → BookMetadata (sonda rápida Biblioteca)
open_book(path) → Book { metadata, blocks, toc }
   ├─ book.search(query) → Vec<SearchHit>
   └─ Engine::paginate(book, LayoutConfig) → PagedBook
        ├─ Book::search(query) → coincidencias con bloque y offsets
        ├─ Engine::render_page(doc, page) → Bitmap base cacheable
        └─ Engine::apply_page_marks(bitmap, doc, page, búsqueda, subrayados)
             → marcas incrementales sin re-rasterizar
             ├─ Bitmap::write_pgm
             └─ Engine::draw_text / Bitmap::fill_rect (UI de la app)
```

## Uso del motor

```bash
cargo run --release -p neoreader-engine -- --version
cargo run --release -p neoreader-engine -- info engine/examples/sample.epub
cargo run --release -p neoreader-engine -- toc engine/examples/sample.epub
cargo run --release -p neoreader-engine -- search engine/examples/sample.epub "rust"
cargo run --release -p neoreader-engine -- bench engine/examples/sample.epub
cargo run --release -p neoreader-engine -- pages engine/examples/sample.epub
cargo run --release -p neoreader-engine -- render engine/examples/sample.epub \
  --page 1 --out page-001.pgm
```

## Verificación

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- Motor: 18 tests unitarios + 6 de integración = 24.
- Aplicación: 11 tests de flujo (Home con carrusel de portadas → Biblioteca →
  Lector → página, TOC, búsqueda con teclado ES/EN, marcadores, progreso,
  subrayados, caché de páginas, política de refresco E-Ink, persistencia y
  reapertura).
- Total workspace: 35 tests, clippy `-D warnings` y formato limpios.
- Ebook de ejemplo: 3 entradas TOC, búsqueda "rust", 14 bloques, 299 palabras,
  2 páginas en 1236 × 1648.
- Verificado en Kindle con KOReader ausente de sus rutas activas; detalle en
  `docs/audits/entrega-0.2.0.md`.
- Las capturas y PGM de verificación quedan en local en `docs/assets/` y no se
  suben a GitHub de momento.

## Compilación ARMv7 para Kindle

```bash
rustup target add armv7-unknown-linux-musleabihf
RLD="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_LINKER="$RLD" \
  cargo build --release --workspace --target armv7-unknown-linux-musleabihf
```

Salidas estáticas:

- `neoreader` (`neoreader-app 0.2.0`, ~1,4 MB) — app autónoma.
- `neoreader-engine` (`neoreader-engine 0.2.0`, ~1,3 MB) — CLI del motor.

## Próximos hitos del motor

1. Imágenes y estilos básicos EPUB/HTML.
2. Selección libre de texto por rango y anotaciones con notas.
3. Caché persistente entre aperturas y optimización de memoria en PW5.
4. Endurecimiento con corpus más amplio de EPUB reales.
