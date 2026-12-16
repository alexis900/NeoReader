# NeoReader — Guía del repositorio

NeoReader es una interfaz de usuario propia para Kindle que reutiliza KOReader
como motor de lectura. Este repositorio contiene por ahora únicamente la
auditoría técnica y la arquitectura de la primera fase; todavía no hay código
de interfaz.

## Estado

**Fase 2 — UI funcional `v0.2.0`.** Base: KOReader `v2026.07.1` en
Kindle Paperwhite 5 (`KindlePaperWhite5`, framebuffer 1236 × 1648, 300 dpi).
Estrategia: plugin de KOReader (`NeoReader.koplugin`) con módulos propios
desacoplados y el mínimo parcheo posible del core. Implementadas Home,
Biblioteca, Colecciones, Progreso, Marcadores y Ajustes con datos reales de
KOReader. Sin NeoServer, backend, sincronización ni servicios externos.

## Reglas permanentes

1. **Auditoría antes de implementar.** Cualquier funcionalidad nueva parte de
   una issue con objetivo y criterios de aceptación verificables.
2. **Evidencia contra la versión instalada.** No se asumen rutas, APIs ni
   comportamiento de otras versiones de KOReader. Toda afirmación técnica cita
   archivo, símbolo o lectura verificada del dispositivo.
3. **No inventar APIs.** Si una función o ruta no está verificada, se marca como
   hipótesis o pendiente de comprobación.
4. **Motor intacto.** No se modifican `frontend/document/` ni la lógica de
   lectura (`ReaderView`, `ReaderRolling`, `ReaderPaging`, etc.) salvo decisión
   explícita y justificada. No se escribe un motor de lectura desde cero sin
   una decisión de producto documentada; ver
   `docs/decisions/0001-motor-de-lectura.md`.
5. **No reinventar widgets.** Se reutilizan `UIManager`, `WidgetContainer`,
   `InputContainer`, `Button`, `IconButton`, `TitleBar`, `Menu`, `BookList`,
   `FileChooser`, `TouchMenu`, `ConfigDialog`, `KeyValuePage`, `ListView`,
   `ConfirmBox`, `InfoMessage` y `CoverBrowser` antes de crear componentes.
6. **Plugin, no fork por defecto.** Un fork completo no es necesario para
   sustituir la interfaz. Si hace falta un punto de entrada limpio, se aísla un
   único hook mínimo; no se adoptan cadenas de monkeypatches como las de
   `simpleui.koplugin`.
7. **Resolución dinámica.** Prohibido maquetar con 1072 × 1448 fijos. Usar
   `Screen:getWidth()`, `Screen:getHeight()` y `Screen:scaleBySize()`.
8. **E-Ink primero.** Sin animaciones, sin transiciones decorativas; refrescos
   `ui`/`partial` por defecto y `full` solo de forma explícita y justificada.
9. **Datos de KOReader.** Ajustes, sidecars, historial, colecciones, caché de
   metadatos y estadísticas se gestionan con los módulos de KOReader
   (`DocSettings`, `ReadHistory`, `ReadCollection`, `BookList`/`BookInfoManager`,
   `ReaderStatistics`). No se crean almacenes paralelos.
10. **Sin secretos.** Nunca se versionan claves, certificados, tokens, `.env`
    reales ni contraseñas. La auditoría del Kindle es en modo solo lectura.
11. **Documentación viva.** Todo cambio de arquitectura, alcance, seguridad o
    diseño actualiza su documento y `CHANGELOG.md` en `[Unreleased]`.
12. **Idioma.** Documentación y producto en español. Identificadores, rutas y
    código en inglés.
13. **i18n.** Todo texto visible de NeoReader pasa por `require("i18n")` y
    tiene clave en los catálogos JSON `es` y `en` de
    `NeoReader.koplugin/locale/*.json`. No se hardcodean literales visibles en
    pantallas ni servicios.
14. **Licencia pendiente.** KOReader es AGPLv3. No se copia código de KOReader
    ni de plugins de terceros sin revisar antes las obligaciones de licencia.

## Estructura de la documentación

```text
docs/
├── architecture.md            # arquitectura real de KOReader 2026.07.1
├── integration-options.md     # alternativas A/B/C y recomendación
├── engine-port.md             # frontera de motor y cambio futuro
├── ui-reuse.md                # qué reutilizar y qué desarrollar
├── neoreader-design.md        # arquitectura modular propuesta
├── eink.md                    # requisitos y política de refresco
├── visual-identity.md         # identidad Neo minimalista
├── risks.md                   # riesgos técnicos
├── roadmap.md                 # plan incremental
├── security.md                # restricciones y hallazgos de seguridad
├── assets/                    # capturas de verificación
└── audits/
    └── koreader-2026.07.1.md  # informe completo de auditoría
```

## Plan de trabajo futuro

- Rama por tarea: `docs/`, `feat/`, `fix/`, `refactor/`, `audit/`. No se trabaja
  sobre `main` en tareas normales.
- Commits con [Conventional Commits](https://www.conventionalcommits.org/es/v1.0.0/):
  tipo, scope opcional y descripción en minúscula, sin punto final.
- Un commit, un cambio coherente. No mezclar refactorizaciones con features.
- No se abre una PR hasta que el usuario lo pida o la tarea esté lista para
  revisión.

## Verificación de la fase actual

Al ser una fase exclusivamente documental no hay build ni tests de código. La
verificación consiste en:

- revisar enlaces relativos y coherencia entre documentos;
- comprobar que no se han incluido secretos ni rutas de credenciales;
- contrastar las referencias a archivos y símbolos con la auditoría del Kindle;
- mantener `CHANGELOG.md` actualizado.
