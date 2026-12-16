# ADR 0004 — Versionado y release

- **Estado:** aceptada
- **Fecha:** 2026-12-16
- **Ámbito:** workspace Rust (`engine/` + `app/`), documentación y releases
- **Relacionado:** `AGENTS.md`, `CHANGELOG.md`, `docs/roadmap.md`

## Contexto

NeoReader se desarrolla por hitos funcionales sobre un workspace con dos
crates (`neoreader-engine` y `neoreader-app`). Hasta 0.2.0 cada crate repetía
su versión en `Cargo.toml`, no había tags ni política de release escrita y los
cambios se acumulaban en `main` sin separar hitos.

## Decisión

Se adopta el mismo sistema que el resto de proyectos Neo:

- **Fuente única de versión:** `[workspace.package].version` en el `Cargo.toml`
  raíz. `app/Cargo.toml` y `engine/Cargo.toml` usan `version.workspace = true`
  (y `edition.workspace` / `publish.workspace`); la dependencia interna usa
  `neoreader-engine.workspace = true` sin repetir número.
- **SemVer `MAJOR.MINOR.PATCH`:**
  - `0.0.x`: interno, sin funcionalidad relevante.
  - `0.x.0`: hito funcional; puede romper API o formatos y se avisa en
    `CHANGELOG.md`.
  - `1.0.0`: primer contrato estable.
- **Tags anotados** `vX.Y.Z` sobre `main` para cada release; no se mueven ni
  reutilizan.
- **CHANGELOG Keep a Changelog:** durante el desarrollo los cambios viven en
  `[Unreleased]`; al publicar se convierte en `[X.Y.Z] - YYYY-MM-DD` y se abre
  un `[Unreleased]` nuevo.
- **Ramas y commits:** ramas cortas por tarea (`feat/`, `fix/`, `docs/`,
  `refactor/`, `audit/`, `security/`), commits Conventional en la rama a
  medida que se avanza y PR cuando el usuario lo pida o la tarea esté lista.
  `main` debe permanecer compilable y verificado.
- **Release:** commit de versión + changelog, verificación
  (`fmt`, `clippy`, `test`, build ARMv7 y despliegue/verificación en Kindle
  cuando aplique), tag anotado y notas. La CI de GitHub Actions
  (`.github/workflows/ci.yml`) automatiza formato, lints, tests, smoke tests,
  build ARMv7 y validación de Conventional Commits en PRs; la toolchain está
  fijada en `rust-toolchain.toml`.

## Consecuencias

- La versión visible en `neoreader --version`, `neoreader-engine --version`,
  `Cargo.lock` y los metadatos de crate sale del workspace.
- Un consumidor puede fijar un tag y comparar releases con el changelog.
- La release `0.3.0` es el primer hito con este esquema y agrupa el lector
  avanzado, la Biblioteca/Inicio ampliados, la integración Kindle y las
  mejoras E-Ink/rendimiento.
