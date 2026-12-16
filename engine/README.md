# NeoReader Engine 0.1.0

Motor de lectura propio en Rust. La documentación completa está en
[`../docs/engine.md`](../docs/engine.md).

```bash
cargo test --workspace
cargo run --release -p neoreader-engine -- info examples/sample.epub
cargo run --release -p neoreader-engine -- render examples/sample.epub --page 1 --out page-001.pgm
```

Formatos: TXT, HTML/XHTML y EPUB sin DRM. Salida: páginas PGM de 8 bits.
