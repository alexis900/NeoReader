# Identidad visual NeoReader

Identidad Neo minimalista y geométrica, diseñada para E-Ink y no para imitar
una aplicación móvil convencional. Se implementa como capa de tema y
composición; no requiere duplicar widgets ni tocar el motor.

## 1. Principios

- **Blanco y negro.** La interfaz usa negro y blanco puros. Los grises y el
  dithering se reservan para imágenes y portadas.
- **Geometría sencilla.** Rectángulos, líneas y rejillas claras; sin sombras,
  degradados, transparencias ni esquinas decorativas.
- **Tipografía legible.** Jerarquía limitada a título, cuerpo y metadato; cuerpo
  cómodo para lectura en tinta electrónica.
- **Jerarquía visual clara.** Una acción primaria por pantalla y navegación
  estable en la misma zona.
- **Iconografía consistente.** Mismo grosor, misma caja óptica y mismo lenguaje
  geométrico; sin iconos decorativos.
- **Diseño limpio y funcional.** Cada elemento tiene una función; si no aporta,
  sobra.

## 2. Tokens de tema

Todo valor visual vive en `theme/tokens.lua` y módulos asociados:

| Token | Regla |
|---|---|
| `color.fg` / `color.bg` | `Blitbuffer.COLOR_BLACK` / `COLOR_WHITE`; invertir en modo noche |
| `color.muted` | No usar grises en chrome; reducir jerarquía con tamaño/espaciado o inversión |
| `font.title`, `font.body`, `font.meta` | Caras de `Font:getFace`; tamaños con `Screen:scaleBySize` |
| `space.*` | Escala derivada de `Screen:scaleBySize`, no píxeles fijos |
| `border.*` | Líneas finas y consistentes; `FrameContainer`/`LineWidget` |
| `radius` | 0 o mínimo geométrico; no rounded-card genérico |
| `touch.min` | Tamaño mínimo validado en el PaperWhite real |
| `icon.*` | Caja y grosor comunes; `IconWidget`/`ImageWidget` |

## 3. Tipografía

- Reutilizar las fuentes disponibles en KOReader mediante `ui/font.lua`
  (`Font:getFace`), sin añadir fuentes en la fase 1 salvo necesidad justificada.
- Jerarquía:
  - título de pantalla: grande y claro, una línea si es posible;
  - título de elemento: énfasis por tamaño/negrita, no por color;
  - cuerpo: tamaño de lectura cómodo;
  - metadatos: menor tamaño, sin abusar de ellos.
- Evitar truncados agresivos; permitir ajuste con `TextBoxWidget` cuando el
  texto sea dinámico.
- En listas, mantener una sola línea de título y, si acaso, una línea de
  metadato; no saturar con múltiples metadatos.

## 4. Iconografía

- Pack propio B/N o iconos existentes de KOReader mediante `IconWidget`;
  consistente en trazo y tamaño.
- Sin iconos de color ni emoji.
- Un icono debe ser reconocible a tamaño táctil; si no, usar texto.
- No usar iconos como única información sin etiqueta cuando la acción pueda ser
  ambigua.

## 5. Composición de pantallas

### Home

- Barra superior con título y acciones mínimas (ajustes/búsqueda si aplica).
- Bloque principal “Continuar leyendo” con portada opcional, título, autor y
  progreso.
- Accesos geométricos a Biblioteca, Colecciones y Ajustes.
- Sin carruseles ni animaciones.

### Biblioteca y colecciones

- Rejilla o lista según el modo elegido, reutilizando `BookList`/`CoverBrowser`
  o componentes propios.
- Portada en escala de grises/dithering; texto en B/N.
- Filtros y ordenación en una barra o menú explícito, no iconos ambiguos.
- Elementos seleccionados con inversión o marca geométrica, no con color.

### Lector

- El contenido del documento manda; el chrome debe ser mínimo y ocultable.
- Barras propias discretas, con acciones esenciales.
- Evitar recargar la pantalla con controles permanentes.
- Respetar el render y la tipografía del motor; NeoReader no reimplementa el
  layout del texto.

### Ajustes

- Secciones claras con jerarquía y controles nativos reutilizados
  (`ConfigDialog`, `TouchMenu`, `KeyValuePage`).
- Cada opción muestra su estado actual de forma legible.
- Sin tarjetas decorativas; separadores geométricos.

## 6. Implementación

- `theme/tokens.lua`: colores, espaciados, bordes, tamaños.
- `theme/fonts.lua`: caras y tamaños.
- `theme/icons.lua`: nombres y tamaños de iconos.
- `components/`: barras, filas, azulejos de portada, bloques de progreso y
  cualquier primitiva que KOReader no ofrezca.
- Las pantallas solo consumen tokens/componentes; prohibido hardcodear colores
  o píxeles.

## 7. Criterios de aceptación visual

- Todo el chrome es B/N de alto contraste.
- No hay animaciones ni transiciones decorativas.
- La navegación principal es reconocible y estable en todas las pantallas.
- Los objetivos táctiles son cómodos en el dispositivo real.
- La interfaz no parece una app móvil genérica: es una UI E-Ink sobria,
  geométrica y funcional.
