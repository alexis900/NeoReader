# Frontera de motor y cambio futuro de motor

> Nota de estado: documento histórico de la etapa en la que la UI era un
> plugin de KOReader. ADR 0002 decidió iniciar un motor propio Rust
> (`neoreader-engine`) y ADR 0003 sustituyó la interfaz Lua por la aplicación
> autónoma `neoreader-app 0.2.0`, sin `services/reader.lua` ni KOReader.
> Se conserva como referencia de la evaluación inicial.

La recomendación de la auditoría era **reutilizar KOReader como motor** y
sustituir la capa de interfaz. Eso no impide cambiar de idea más adelante, pero
la opción de cambiar de motor debe diseñarse como una frontera explícita, no
como una suposición.

## 1. Qué significa “cambiar de motor”

Hay que distinguir dos cambios muy distintos:

1. **Cambiar la interfaz manteniendo KOReader como host y motor.** Es la
   estrategia recomendada: un plugin usa `UIManager`, widgets y datos de
   KOReader, y abre documentos con `ReaderUI`/`DocumentRegistry`. El proceso,
   el dispositivo, la entrada y el render siguen siendo KOReader.
2. **Cambiar el motor de lectura por otro.** NeoReader dejaría de usar
   `credocument.lua`/`ReaderView`/`ReaderRolling` para leer, y usaría otro motor
   (otra librería de render, otro lector, un adaptador propio). Esto es otro
   proyecto técnico, con más coste y riesgo.

La auditoría no demuestra que el segundo cambio sea barato. Lo que sí puede
hacerse ahora es **no cerrar la puerta**: aislar el motor detrás de una interfaz
propia de NeoReader. La evaluación de escribir un motor desde cero está en
`docs/decisions/0001-motor-de-lectura.md`.

## 2. Frontera propuesta

```text
screens/reader.lua
        │  (solo API NeoReader: abrir, página, progreso, TOC, marcadores...)
        ▼
services/reader.lua        <-- puerto de lectura de NeoReader
        │
        ├── adapters/koreader_reader.lua    (fase 1: ReaderUI/DocumentRegistry/DocSettings)
        └── adapters/<otro_motor>.lua       (futuro, si se decide cambiar)
```

Reglas:

- Las pantallas de NeoReader **no** deben importar directamente
  `apps/reader/readerui`, `document/credocument` ni `ReaderView`.
- `services/reader.lua` expone un contrato estable propio de NeoReader.
- El adaptador de KOReader encapsula:
  - apertura del documento (`DocumentRegistry:openDocument`/`ReaderUI:showReader`),
  - render y paginación mientras se use el lector de KOReader,
  - progreso, TOC, marcadores y cierre,
  - persistencia mientras se reutilice `DocSettings`/`ReadHistory`.
- Los modelos que cruzan la frontera deben ser tipos propios de NeoReader
  (por ejemplo, un descriptor de libro, una posición de lectura y un resultado
  de render), no tablas internas de `Document`/`ReaderUI`.
- El tema y los componentes visuales no dependen del adaptador.

## 3. Contrato conceptual

Sin fijar nombres definitivos hasta implementar, el puerto de lectura debe
cubrir:

- abrir/cerrar un documento;
- consultar metadatos y número de páginas;
- renderizar una página o región en un `BlitBuffer` de KOReader;
- navegar a página/posición y emitir cambios de progreso;
- obtener TOC, texto seleccionable y anotaciones;
- consultar/guardar ajustes de lectura, marcadores y progreso;
- recibir eventos de ciclo de vida (suspensión, reapertura, cierre).

`services/reader.lua` no debe prometer nada que el adaptador de KOReader no
pueda cumplir con la evidencia disponible. En la fase 1 el adaptador puede
delegar en `ReaderUI:showReader` para conservar toda la lógica de lectura.

## 4. Consecuencias para la estrategia

- **Ahora:** plugin de KOReader es la opción más mantenible y no exige fork.
- **Si más adelante se cambia de motor:** se sustituye el adaptador y,
  probablemente, la pantalla de lectura; la Home, biblioteca, colecciones,
  ajustes, tema y componentes pueden sobrevivir si respetan la frontera.
- **Si se quiere prescindir de KOReader como host:** entonces sí se vuelve a
  evaluar la aplicación Lua independiente o un fork mínimo; el trabajo de
  frontera hecho antes reduce el coste.
- **Coste de la opción:** una capa de adaptación adicional y disciplina para no
  filtrar tipos de KOReader. Es un coste bajo frente a quedar acoplado sin
  salida.

## 5. Límites que conviene aceptar

- Mientras se use `ReaderUI` directamente, el chrome del lector estará
  condicionado por el ciclo de vida y los módulos de `ReaderUI`.
- Un motor alternativo tendría que resolver render, paginación, selección,
  búsqueda, tipografía, caché y gestos; no es un simple `require` distinto.
- La persistencia actual (`DocSettings`, `ReadHistory`, `ReadCollection`,
  `statistics.sqlite3`) es de KOReader. Cambiar de motor no implica cambiar de
  datos automáticamente; requiere adaptadores de migración.
- La decisión de motor es reversible a nivel de arquitectura si se respeta la
  frontera; no es reversible sin coste a nivel de esfuerzo.
