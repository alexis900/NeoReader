# ADR 0002 — Motor de lectura propio en Rust 0.1.0

- **Estado:** aceptada por decisión explícita del producto (sustituye la
  recomendación de no escribir motor propio de ADR 0001)
- **Fecha:** 2026-12-16
- **Ámbito:** `engine/` (`neoreader-engine` 0.1.0)
- **Relacionado:** `docs/engine.md`, `docs/engine-port.md`,
  `docs/decisions/0001-motor-de-lectura.md`

## Decisión

Se inicia un motor de lectura propio en **Rust**, versión **0.1.0**, sin
depender de KOReader, crengine ni MuPDF. La UI de NeoReader seguirá siendo el
plugin Lua/KOReader existente hasta que el motor exponga una integración
estable; el motor se desarrolla como workspace Rust independiente dentro del
repositorio.

## Por qué Rust

- Rendimiento predecible en ARMv7 y control de memoria.
- Seguridad de memoria para parsers y estructuras de layout.
- Binario estático ARMv7 desplegable en el Kindle sin arrastrar las librerías
  de KOReader.
- Buena separación entre la lógica pura del motor y la capa de presentación.

## Qué incluye la 0.1.0

- Lector TXT, HTML/XHTML y EPUB sin DRM.
- Tokenizador XML/HTML y decodificador de entidades propios.
- Parser EPUB propio para contenedor, OPF, manifest, spine y XHTML.
- Layout propio: estilos de bloque, ajuste de palabras, corte de palabras
  largas y paginación según viewport.
- Render propio a bitmap de 8 bits (grises 0–255) y salida PGM.
- Fuentes Droid Sans embebidas (Apache-2.0).
- CLI y pruebas; binario ARMv7 estático ejecutado en el Kindle PaperWhite 5.

## Dependencias aceptadas

- `zip` 2.6.1 (contenedor ZIP/EPUB y DEFLATE).
- `fontdue` 0.9.5 (parseo TrueType y rasterizado de glifos).

Todo lo demás (extracción de texto, estructura EPUB/HTML, layout, paginación,
composición de página y CLI) es código propio del repositorio.

## Consecuencias

- Se abandona la restricción anterior de "no escribir motor desde cero";
  ADR 0001 queda como registro histórico y sus riesgos siguen siendo válidos.
- El motor aún no está conectado a `ReaderUI`: la integración irá detrás de
  `services/reader.lua` mediante FFI/C ABI o un adaptador de proceso.
- No se modifica ni se sustituye el motor de KOReader todavía; la UI v0.2.0
  sigue usando KOReader mientras el motor Rust alcanza paridad mínima.
- La licencia del repositorio sigue pendiente de decisión; las fuentes
  embebidas conservan su licencia Apache-2.0 y las dependencias las suyas.
