# NeoReader Engine 0.11.0

Motor de lectura propio en Rust. La documentación completa está en
[`../docs/engine.md`](../docs/engine.md).

```bash
cargo test --workspace
cargo run --release -p neoreader-engine -- --version
cargo run --release -p neoreader-engine -- info examples/sample.epub
cargo run --release -p neoreader-engine -- toc examples/sample.epub
cargo run --release -p neoreader-engine -- search examples/sample.epub rust
cargo run --release -p neoreader-engine -- render examples/sample.epub --page 1 --out page-001.pgm
cargo run --release -p neoreader-engine -- bench examples/sample.epub
```

Formatos: TXT, HTML/XHTML y EPUB sin DRM, con imágenes PNG/JPEG, estilos
básicos y familias Sans/Serif/Mono. Salida: páginas PGM de 8 bits, índice TOC,
búsqueda y primitivas de dibujo de texto/rectángulos para la UI.
