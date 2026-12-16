# Requisitos E-Ink

La pantalla del dispositivo auditado es E-Ink de 300 dpi (Kindle PaperWhite 5,
1236 × 1648). KOReader ya implementa el soporte de refresco; NeoReader debe
usarlo disciplinadamente en lugar de reescribirlo.

## 1. Evitar animaciones

- Sin animaciones de cambio de página, transiciones de pantalla, sombras
  animadas ni desplazamientos decorativos.
- `KindlePaperWhite5` declara `canDoSwipeAnimation = yes`
  (`device/kindle/device.lua:1099-1115`) porque el driver lo soporta; es una
  capacidad, no una obligación de uso.
- En la pantalla de lectura, asegurar que la configuración de NeoReader no
  active animaciones de cambio de página (`ReaderView:onPageChangeAnimation`).
- El router de NeoReader no debe implementar transiciones.

## 2. Minimizar refrescos completos

Modos de `UIManager:_refresh` ordenados por prioridad:

```text
a2 < fast < ui < partial < [ui] < [partial] < flashui < flashpartial < full
```

- Por defecto: `ui` para repintar pantallas y actualizaciones normales.
- `partial` solo para regiones pequeñas y controladas; puede promoverse
  automáticamente cada `FULL_REFRESH_COUNT` a `flashui` o `full`.
- `full` reservado para limpieza explícita, cambio de contexto muy contado o
  requisito de calidad visual; nunca por defecto.
- No usar `forceRePaint()` en navegación ordinaria salvo que sea necesario.
- Aprovechar la fusión de regiones de `UIManager:_refresh` manteniendo sucios
  solo los widgets que cambian.

El `KindlePaperWhite5:init()` de KOReader ya llama a
`self.screen:_MTK_ToggleFastMode(true)` para evitar promociones a modos lentos.
NeoReader debe trabajar a favor de ese mecanismo y no tocar el framebuffer
directamente.

## 3. Actualización parcial

- Los widgets deben implementar `paintTo` sin repintar áreas ajenas.
- `setDirty(widget, "ui")` para cambios de contenido; `setDirty(widget,
  "partial", region)` solo cuando la región sea realmente pequeña.
- Evitar refrescos de pantalla completa al mostrar/cerrar diálogos pequeños.
- La política se centraliza en `services/refresh.lua` para no dispersar modos
  por las pantallas.

## 4. Botones táctiles cómodos

- Usar `Screen:scaleBySize()` y las constantes de `ui/size.lua`.
- Definir objetivos táctiles con separación visible y suficiente para dedo;
  validar en el PaperWhite real (300 dpi).
- No usar coordenadas o tamaños fijos de 1072 × 1448; la resolución real es
  1236 × 1648.
- Las zonas táctiles de `InputContainer` se definen con proporciones de pantalla
  (`screen_zone = { ratio_x, ratio_y, ratio_w, ratio_h }`).

## 5. Alto contraste

- Chrome de la interfaz en blanco y negro puros (`Blitbuffer.COLOR_BLACK`,
  `Blitbuffer.COLOR_WHITE`).
- Sin grises en bordes, textos o iconos de UI; los grises y el dithering se
  reservan para portadas e imágenes del lector.
- En modo noche, inversión clara blanco/negro.
- Evitar fondos con textura, transparencias o degradados.

## 6. Evitar elementos innecesarios

- Estructura base: barra superior, contenido, barra inferior.
- Una acción primaria por pantalla.
- Sin dobles navegaciones, iconos decorativos ni badges sin función.
- Diálogos solo cuando aporten decisión o información necesaria.

## 7. Optimizar memoria

Datos observados en el dispositivo durante la auditoría:

```text
MemTotal:     485604 kB
MemAvailable: 187140 kB
```

Medidas de diseño:

- Carga perezosa de módulos (`require` dentro de la función que los usa).
- Liberar widgets con `free()` al cerrar.
- No mantener pantallas ocultas o árboles de widgets completos sin necesidad.
- Reutilizar cachés existentes: `BookList`, `BookInfoManager` y portadas de
  `CoverBrowser`.
- Evitar buffers de imagen propios duplicados; dibujar con `BlitBuffer`/widgets
  de KOReader.
- El plugin de UI existente (`simpleui`) ocupa 14,8 MB y 111 382 líneas; el
  tamaño de código y el número de módulos cargados son un factor a vigilar.

## 8. Navegación rápida

- Reutilizar datos ya cargados (`ReadHistory`, `ReadCollection`, caché de
  metadatos).
- No reescanear la biblioteca en cada navegación; hacerlo bajo demanda.
- Construcción perezosa de listas y páginas.
- Evitar trabajo pesado en el hilo de UI; las operaciones de metadatos deben
  poder cancelarse o hacerse en segundo plano cuando corresponda.
- Mantener la Home ligera: primeras N entradas y carga incremental.

## 9. Verificación futura

Cuando se implemente, medir en el dispositivo real:

- número y tipo de refrescos por navegación;
- tiempo de apertura de Home/biblioteca/lector;
- memoria disponible tras abrir/cerrar varias pantallas y libros;
- ausencia de animaciones y de refrescos completos no justificados;
- legibilidad y comodidad táctil en 1236 × 1648 a 300 dpi.
