# ADR 0002 — Motor de lectura propio en Rust

- **Estado:** aceptada por decisión explícita del producto (sustituye la
  recomendación de no escribir motor propio de ADR 0001); actualizada en 0.2.0
  para servir a la aplicación autónoma sin KOReader (ADR 0003)
- **Fecha:** 2026-12-16
- **Ámbito:** `engine/` (`neoreader-engine` 0.2.0)
- **Relacionado:** `docs/engine.md`, `docs/app.md`,
  `docs/decisions/0001-motor-de-lectura.md`,
  `docs/decisions/0003-aplicacion-autonoma-rust.md`

## Decisión

Se inicia un motor de lectura propio en **Rust**, versión **0.2.0**, sin
depender de KOReader, crengine ni MuPDF. El motor es un workspace Rust
independiente dentro del repositorio y la aplicación autónoma `app/`
(`neoreader-app 0.2.0`) lo consume directamente, con su propia interfaz en
Rust.

## Por qué Rust

- Rendimiento predecible en ARMv7 y control de memoria.
- Seguridad de memoria para parsers y estructuras de layout.
- Binario estático ARMv7 desplegable en el Kindle sin arrastrar las librerías
  de KOReader.
- Buena separación entre la lógica pura del motor y la capa de presentación.

## Qué incluye la 0.2.0

- Lector TXT, HTML/XHTML y EPUB sin DRM.
- Tokenizador XML/HTML y decodificador de entidades propios.
- Parser EPUB propio para contenedor, OPF, manifest, spine, XHTML y NCX.
- TOC a partir de NCX o de encabezados y búsqueda insensible a mayúsculas.
- Layout propio: estilos de bloque, ajuste de palabras, corte de palabras
  largas y paginación según viewport.
- Render propio a bitmap de 8 bits (grises 0–255), primitivas de UI y PGM.
- Fuentes Droid Sans embebidas (Apache-2.0).
- CLI y pruebas; binario ARMv7 estático ejecutado en el Kindle PaperWhite 5.

## Dependencias aceptadas

- `zip` 2.6.1 (contenedor ZIP/EPUB y DEFLATE).
- `fontdue` 0.9.5 (parseo TrueType y rasterizado de glifos).

Todo lo demás (extracción de texto, estructura EPUB/HTML, TOC, búsqueda,
layout, paginación, composición de página, primitivas de UI y CLI) es código
propio del repositorio.

## Consecuencias

- Se abandona la restricción anterior de "no escribir motor desde cero";
  ADR 0001 queda como registro histórico y sus riesgos siguen siendo válidos.
- La aplicación `app/` usa el motor directamente y dibuja su propia interfaz
  sobre el framebuffer; no se usa `ReaderUI`, `services/reader.lua` ni ningún
  complemento de KOReader.
- La UI plugin `NeoReader.koplugin` queda como código histórico y no es el
  objetivo de la 0.2.0.
- La licencia del repositorio sigue pendiente de decisión; las fuentes
  embebidas conservan su licencia Apache-2.0 y las dependencias las suyas.
