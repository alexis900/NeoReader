# Motor de lectura Rust 0.14.0

`neoreader-engine` es el motor propio de NeoReader: lectura, maquetación,
paginación y render de páginas en Rust, sin KOReader, crengine, MuPDF ni
FreeType. La versión 0.5.0 añadió sobre 0.4.0 la extracción de portadas EPUB
para la Biblioteca (EPUB3/EPUB2/respaldo) reutilizando el decodificador de
imágenes existente; 0.5.1 aportó CI y toolchain fijada, 0.6.0 añadió el panel
de ajustes rápidos en la app, 0.7.0 el slider táctil de luz frontal con
eventos de arrastre, 0.7.1 corrigió la conservación del estado táctil en
`EvdevInput`, 0.8.0 añade selección libre y notas en la app sobre los rangos
`HighlightRange` ya existentes del motor, 0.9.0 el selector de redes Wi-Fi en
la app, 0.9.1 la división interna de `book/` y `layout/` en módulos pequeños y
0.10.0 el botón para olvidar redes guardadas, 0.11.0 el estado Wi-Fi/modo
avión en todas las pantallas, 0.11.1 el indicador solo con icono sin texto y
0.12.0 la lista de redes guardadas en la app, sin cambios de API del motor.

## Novedades 0.5.0 respecto a 0.4.0

- **Portada EPUB:** `read_book_cover(path)` lee solo `container.xml`, OPF y la
  imagen de portada; admite `properties="cover-image"` (EPUB3),
  `<meta name="cover" content="id">` (EPUB2) y respaldo por id/href con
  `cover`. Devuelve `Option<ImageData>` con los mismos límites de tamaño que
  las imágenes del libro.

## Novedades 0.4.0 respecto a 0.3.0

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
- **Modelo enriquecido:** `Block` incluye `BlockStyle` (negrita, cursiva,
  alineación y cita), `emphasis: Vec<StyleRange>` e `image: Option<ImageData>`;
  `BlockKind::Image` conserva el orden de lectura.
- **Imágenes y estilos:** decodificación PNG/JPEG propia con `image`, límite de
  16 MP y lado máximo 1200 px, escalado en layout (`PlacedImage`) y render en
  gris de 8 bits; `<em>/<i>`, `<strong>/<b>`, `<blockquote>`, listas, `align`
  y `style` básico.
- **Tipografía:** `LayoutConfig::{font_family, justify_text, paragraph_indent,
  paragraph_gap}`, fuentes Sans (Droid Sans), Serif (Liberation Serif) y Mono
  (Liberation Mono), cursiva sintética por glifo y justificación por palabra.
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

Fuera de 0.5.0:

- Imágenes, CSS, fuentes incrustadas, ligaduras/shaping completo.
- Justificación, partición silábica y búsqueda con índices.
- PDF, DjVu, MOBI/AZW3, KFX y DRM.
- Selección libre de texto por rango arbitrario dentro del párrafo y
  diccionario (marcadores y subrayados de párrafo ya están en la app).
- Caché incremental de páginas y adaptador FFI/C ABI.

## Propio frente a dependencias

Propio:

- Tokenizador XML/HTML y entidades (`src/markup.rs`).
- Parser TXT/HTML/EPUB, OPF, spine, NCX y extracción de bloques (`src/book/`).
- Búsqueda, TOC y modelo de documento.
- Layout, medición de palabras, ajuste y paginación (`src/layout/`).
- Composición de glifos, bitmap, primitivas de UI y PGM (`src/render.rs`).
- CLI, API y pruebas.

Dependencias mínimas:

| Crate | Uso |
|---|---|
| `fontdue 0.9.5` | Parseo y rasterizado de glifos TrueType |
| `image 0.25.10` | Decodificación PNG/JPEG (sin features por defecto) |
| `zip 9.9.0` | Contenedor ZIP/EPUB y DEFLATE (actualizado desde 2.6.1 por avisos RUSTSEC-2026) |

Fuentes embebidas: **Droid Sans** (Apache-2.0, licencia en
`engine/assets/DROID_FONT_LICENSE.txt`) y **Liberation Serif/Mono**
(SIL OFL 1.1, licencia en `engine/assets/LIBERATION_FONT_LICENSE.txt`).

## Arquitectura

```text
engine/
├── Cargo.toml
├── assets/                  # fuentes y licencia
├── examples/                # sample.txt y sample.epub (3 capítulos, NCX)
├── src/
│   ├── lib.rs               # API pública
│   ├── main.rs              # CLI info/pages/render/toc/search/text
│   ├── book/
│   │   ├── mod.rs           # tipos Book/Block/TOC y búsqueda
│   │   ├── loader.rs        # open_book/metadatos/portada
│   │   ├── text.rs          # TXT, codificaciones y rutas
│   │   ├── epub.rs          # OPF/spine/NCX
│   │   ├── limits.rs        # EngineLimits: tamaños, ZIP, imágenes
│   │   ├── html.rs          # XHTML/HTML, estilos e imágenes
│   │   └── tests.rs         # pruebas del parser
│   ├── layout/
│   │   ├── mod.rs           # LayoutConfig, PagedBook y tipos
│   │   ├── metrics.rs       # métricas de fuente/estilo
│   │   ├── paginate.rs      # Layouter y paginación
│   │   └── tests.rs         # pruebas de layout
│   ├── markup.rs            # tokenizador XML/HTML + entidades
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

- Motor: 30 tests unitarios + 6 de integración = 36.
- Aplicación: 55 tests de flujo y entrada (Home con carrusel de portadas →
  Biblioteca → Lector → página, TOC, búsqueda con teclado ES/EN, marcadores,
  progreso, subrayados, selección libre y notas, caché de páginas, política de
  refresco E-Ink, perfiles y ajustes de tipografía, orden/filtro/rejilla/
  portadas de Biblioteca, ajustes rápidos del lector, slider/arrastre, estado
  táctil evdev, selector Wi-Fi y parseo de scanList, persistencia y reapertura).
- Total workspace: 91 tests, clippy `--all-features -D warnings`, formato limpios y `cargo audit` en CI.
- Ebook de ejemplo: 3 entradas TOC, búsqueda "rust", 14 bloques, 299 palabras,
  2 páginas en 1236 × 1648.
- Verificado en Kindle con KOReader ausente de sus rutas activas; detalle en
  `docs/audits/entrega-0.2.0.md`.
- Las capturas y PGM de verificación quedan en local en `docs/assets/` y no se
  suben a GitHub de momento.

## Límites de recursos (hardening 0.13.0)

`EngineLimits` (configurable) protege al motor frente a EPUB/ZIP/imágenes
malformados o bombas de descompresión:

- 128 MiB de fichero EPUB, 32 MiB de documento TXT/HTML y 16 MiB por imagen;
- 32 MiB por entrada ZIP descomprimida y 128 MiB acumulados por archivo;
- 10 000 entradas ZIP como máximo;
- 16 MP y 1200 px de lado para imágenes (se validan dimensiones con la
  cabecera antes de decodificar y se mantiene el redimensionado existente).

Las funciones nuevas `open_book_with_limits`, `open_book_bytes_with_limits`,
`read_book_metadata_with_limits` y `read_book_cover_with_limits` aceptan
límites propios; las funciones previas usan `EngineLimits::default()`. Los
errores de límite se comunican con `EngineError::ResourceLimit`.

## Compilación ARMv7 para Kindle

```bash
rustup target add armv7-unknown-linux-musleabihf
RLD="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_LINKER="$RLD" \
  cargo build --release --workspace --target armv7-unknown-linux-musleabihf
```

Salidas estáticas:

- `neoreader` (`neoreader-app 0.14.0`) — app autónoma.
- `neoreader-engine` (`neoreader-engine 0.14.0`) — CLI del motor.

## Próximos hitos del motor

1. CSS externo de EPUB y reglas por clase.
2. Selección libre de texto por rango y anotaciones con notas.
3. Caché persistente entre aperturas y optimización de memoria en PW5.
4. Endurecimiento con corpus más amplio de EPUB reales.
