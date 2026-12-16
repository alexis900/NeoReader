# NeoReader — Guía del repositorio

NeoReader es una aplicación de lectura autónoma para Kindle escrita en Rust.
No es compatible con KOReader: no usa complementos, widgets, ajustes, sidecars
ni datos de KOReader. `engine/` (`neoreader-engine 0.12.0`) hace la lectura,
maquetación, paginación y render; `app/` (`neoreader-app 0.12.0`) implementa su
propia interfaz, biblioteca, persistencia y acceso a framebuffer/evdev.

## Estado

**0.12.0.** Aplicación autónoma Rust `neoreader 0.12.0` con pantallas propias
(Home, Biblioteca, Lector, Ajustes), datos bajo `/mnt/us/neoreader/data/`,
framebuffer
directo con ioctls mxcfb MTK y entrada táctil evdev. Motor `neoreader-engine
0.12.0`: TXT/HTML/XHTML/EPUB sin DRM, portada EPUB, TOC (NCX/encabezados), búsqueda, layout,
paginación, render a bitmap de 8 bits/PGM y primitivas de texto/rectángulos.
Binarios estáticos ARMv7 (`armv7-unknown-linux-musleabihf`) para Kindle
PaperWhite 5 (1236 × 1648, 300 dpi). Sin NeoServer, backend ni sincronización.

El plugin `NeoReader.koplugin` se conserva como código histórico de las fases
0–1 y no forma parte de la arquitectura objetivo.

## Reglas permanentes

1. **Sin compatibilidad KOReader.** No se añaden rutas, formatos, APIs,
   complementos, widgets, ajustes, sidecars ni migraciones de datos de
   KOReader. No se depende de `/mnt/us/koreader`, `fbink` ni librerías Lua.
2. **Motor propio.** Toda lectura y maquetación pasa por `neoreader-engine` en
   Rust (`engine/`), sin usar KOReader/crengine/MuPDF como motor. Ver
   `docs/decisions/0002-motor-rust-desde-cero.md` y
   `docs/decisions/0003-aplicacion-autonoma-rust.md`.
3. **Aplicación autónoma.** La UI, la navegación, la biblioteca y la
   persistencia viven en `app/`; el estado propio se guarda solo en
   `/mnt/us/neoreader/data/` (`progress.tsv`, `last_read.txt`, `settings.tsv`,
   `bookmarks.tsv`, `highlights.tsv`).
4. **Evidencia verificada.** No se inventan rutas, APIs ni comportamiento del
   dispositivo. Las afirmaciones técnicas deben citar código, prueba o lectura
   verificada del Kindle. Si algo no está verificado, se marca como pendiente.
5. **E-Ink primero.** Sin animaciones ni transiciones decorativas; gráficos en
   blanco y negro, refrescos y tiempos de espera explícitos y contenidos.
6. **Resolución del dispositivo.** El layout por defecto es 1236 × 1648 para
   PaperWhite 5, pero no se hardcodean resoluciones en la lógica de negocio:
   usar dimensiones de configuración/framebuffer y opciones `--width/--height`.
7. **Formatos propios.** TXT, HTML/XHTML y EPUB sin DRM. No se añade DRM,
   PDF, DjVu, MOBI/AZW3 ni KFX sin decisión expresa.
8. **Dependencias mínimas.** `engine/` usa `fontdue`, `zip` e `image` (solo
   PNG/JPEG); `app/` usa el motor y `libc`. Cualquier dependencia nueva debe
   justificarse.
9. **Sin secretos.** Nunca se versionan claves, certificados, tokens, `.env`
   reales ni contraseñas. La auditoría del Kindle es en modo solo lectura.
10. **Imágenes de documentación.** Las capturas y PGM de verificación
    (`docs/assets/*.png`, `*.pgm`) quedan en local y no se suben a GitHub; las
    capturas de ejemplo curadas viven en `docs/screenshots/` y el logo en
    `docs/assets/logo.{svg,png}`. Los binarios y `target/` tampoco se versionan.
11. **Documentación viva.** Todo cambio de arquitectura, alcance, seguridad o
    diseño actualiza su documento y `CHANGELOG.md`.
12. **Idioma.** Documentación y producto en español. Identificadores, rutas y
    código en inglés.
13. **Módulos pequeños.** Ningún fichero fuente `.rs` debe superar 500–600
    líneas; dividir por responsabilidad en `app/src/app/`, `app/src/icons/`,
    `engine/src/book/` y `engine/src/layout/` (mantener tests en módulos
    propios cuando el fichero crezca).
14. **Licencia pendiente.** KOReader es AGPLv3. No se copia código de KOReader
    ni de terceros sin revisar antes las obligaciones de licencia. Las fuentes
    Droid Sans (Apache-2.0) y Liberation Serif/Mono (SIL OFL 1.1) embebidas
    conservan sus licencias en `engine/assets/`.
15. **Versionado semántico y release.** `[workspace.package].version` es la
    única fuente de versión y los crates usan `version.workspace = true`.
    `0.0.x` interno, `0.x.0` hito funcional y `1.0.0` estable; tags anotados
    `vX.Y.Z`, `CHANGELOG.md` en `[Unreleased]` durante desarrollo y sección
    fechada al publicar, `main` siempre desplegable. Ver
    `docs/decisions/0004-versionado-y-release.md`.

## Estructura de la documentación

```text
docs/
├── architecture.md            # arquitectura histórica de KOReader 2026.07.1
├── integration-options.md     # alternativas históricas de integración
├── engine-port.md             # frontera de motor y cambio futuro
├── ui-reuse.md                # reutilización histórica de UI
├── neoreader-design.md        # diseño modular propuesto inicial
├── eink.md                    # requisitos y política de refresco
├── visual-identity.md         # identidad Neo minimalista
├── risks.md                   # riesgos técnicos
├── roadmap.md                 # plan incremental
├── security.md                # restricciones y hallazgos de seguridad
├── engine.md                  # motor Rust 0.12.0, CLI y build ARMv7
├── app.md                     # aplicación autónoma 0.12.0
├── decisions/
│   ├── 0001-motor-de-lectura.md
│   ├── 0002-motor-rust-desde-cero.md
│   ├── 0003-aplicacion-autonoma-rust.md
│   └── 0004-versionado-y-release.md
├── assets/                    # logo versionado y capturas locales de verificación
├── screenshots/               # capturas de ejemplo versionadas de la app
└── audits/
    ├── koreader-2026.07.1.md  # informe completo de auditoría histórica
    ├── entrega-0.2.0.md       # verificación histórica de app y motor 0.2.0
    └── integracion-kindle-0.2.0.md # integración Kindle y verificaciones 0.3.0–0.12.0
```

## Plan de trabajo futuro

- Rama por tarea: `docs/`, `feat/`, `fix/`, `refactor/`, `audit/`. No se trabaja
  sobre `main` en tareas normales.
- Commits con [Conventional Commits](https://www.conventionalcommits.org/es/v1.0.0/):
  tipo, scope opcional y descripción en minúscula, sin punto final.
- Un commit, un cambio coherente. No mezclar refactorizaciones con features.
- En tareas largas, crear commits pequeños y coherentes en la rama de trabajo a
  medida que se avanza.
- No se abre una PR hasta que el usuario lo pida o la tarea esté lista para
  revisión.
- Release: PR/commit de versión con `CHANGELOG.md` fechado, tag anotado
  `vX.Y.Z` sobre `main`, notas y artefactos verificados. Un tag publicado no se
  mueve ni se reutiliza.

## Verificación

La CI de GitHub Actions (`.github/workflows/ci.yml`) ejecuta en `ubuntu-24.04`:

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`
  y `cargo test --workspace`.
- Smoke tests de CLI/snapshots (`--snapshot`, `--list`, `info`, `bench`).
- Build de los binarios estáticos ARMv7 (`armv7-unknown-linux-musleabihf`) con
  `rust-lld`.
- Validación de Conventional Commits en pull requests mediante
  `scripts/check-commit-messages.sh`.

La toolchain se fija en `rust-toolchain.toml` (Rust 1.95.0, `clippy` y
`rustfmt`). En local se usa el mismo orden:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Build Kindle (ELF estático ARMv7):

```bash
RLD="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_LINKER="$RLD" \
  cargo build --release --workspace --target armv7-unknown-linux-musleabihf
```

Pruebas de host sin framebuffer:

```bash
cargo run --release -p neoreader-app -- --library engine/examples \
  --data-dir /tmp/neoreader-data --snapshot /tmp/home.pgm
cargo run --release -p neoreader-engine -- info engine/examples/sample.epub
```
