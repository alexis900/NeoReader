# Verificación de integración Kindle

- **Fecha:** 2026-12-16
- **Dispositivo:** Kindle PaperWhite 5 (`armv7l`, kernel 4.9.77-lab126, 1236 × 1648)
- **Estado:** verificado en dispositivo real, incluido reinicio completo

## Autoarranque real

- KMC ejecuta `/mnt/us/emergency.sh` en `framework_ready`
  (`/etc/upstart/kmc.conf`).
- Con **Autoarranque NeoReader** activo, la app escribe:
  - `/mnt/us/emergency.sh` (permisos `755`, marcador gestionado);
  - `/mnt/us/neoreader/autostart.enabled`.
- El hook espera 5 s y lanza `/mnt/us/documents/NeoReader.sh`.
- Primero se validó con lanzamiento directo del hook y después con un
  **reinicio real** (`reboot`).

Evidencia tras el reinicio real (la IP DHCP pasó de `10.0.1.30` a
`10.0.1.31`):

```text
SSH root@10.0.1.31:2222 respondió de nuevo
uptime=153.77 182.23
sshd pid=4887
app: 4869 /mnt/us/neoreader/neoreader --library /mnt/us/documents --data-dir /mnt/us/neoreader/data
framework: lab126_gui stop/waiting
/mnt/us/emergency.sh                  -rwxrwxrwx 288
/mnt/us/neoreader/autostart.enabled   -rwxrwxrwx 2
```

El framebuffer tras el reinicio mostraba la Home de NeoReader con el tema
oscuro persistido, sin pasar por KOReader.

## Luz frontal

- Ajustes → Lectura lee `flIntensity` y `flMaxIntensity` de
  `com.lab126.powerd`.
- Botones `−`/`+` con paso 2 vía `lipc-set-prop -i com.lab126.powerd
  flIntensity <nivel>`.
- Valores reales verificados: `flIntensity=24`, `flMaxIntensity=24`,
  `lipc-set-prop ... flIntensity 24` devolvió `rc=0` y el snapshot ARM mostró
  `Luz frontal: 24 / 24`.

## Reposo y suspensión propia

- Ajustes → General incluye **Reposo automático** (Desactivado, 1, 5, 15,
  30 min) y **Suspender ahora**.
- El bucle de entrada usa `poll()` con timeout; al agotarse pinta la pantalla
  de reposo propia, apaga la luz frontal y espera un toque para despertar,
  restaurando el nivel de luz y redibujando la pantalla anterior.
- El snapshot ARM de la pantalla de reposo se generó en el Kindle con
  `--tap 618,930 --tap 618,1322` (tinta 0,69 %).

## Zonas táctiles

- Ajustes → Lectura permite **Zonas táctiles: Estándar / Invertidas**.
- Se persiste en `settings.tsv` como `touch_zones\tstandard|inverted`.
- Prueba de flujo: con zonas invertidas, en la página 2 el tercio derecho
  retrocede a la página 1 y el tercio izquierdo avanza a la página 2.

## Wi-Fi, SSH y salida al sistema

- **Red → Wi-Fi:** estado real `Conectado`, SSID `AMP_HOME`, IP `10.0.1.28`
  (antes del cambio DHCP), toggle con `com.lab126.wifid`.
- **Red → SSH:** subapartado propio; Dropbear de NeoReader gestionado por la
  app, puerto 2222, host key propia y reglas de iptables.
- **Salir al sistema Kindle:** detiene app/SSH y rearranca `lab126_gui`.

## Lector avanzado (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `1a5d3bc1e9b061f4283bf46e2364b2876bbfe01c6af3d705d434ef873cb5bf3e`.
- App activa PID `22238`; Dropbear propio PID `22262` en `10.0.1.31:2222`.
- Snapshots ARM en `/mnt/us/neoreader/verify-adv/` (1236 × 1648):
  - `reader-progress.pgm`: lector con marcador activo (`Marcado`) y barra de
    progreso `Página 1 / 2 · 50%`, tinta 8,78 %.
  - `reader-highlight.pgm`: subrayado persistente de párrafo, tinta 9,14 %.
  - `bookmarks.pgm`: lista de marcadores con extracto, página y Quitar, tinta
    0,92 %.
  - `search-hit.pgm`: resultado de búsqueda `rust` resaltado en gris sobre la
    página, tinta 8,39 %.
- Comparación host x86_64/ARMv7 ignorando solo la batería: 0–1 píxeles de
  diferencia; los snapshots del Kindle muestran batería real `43%`.
- `bookmarks.tsv` y `highlights.tsv` verificados en los directorios de prueba
  del dispositivo.

## Carrusel de portadas en Home (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `82b36fa89f960810b03e87141337c85c88a3fde3bb1a5b3f8f1b6401a831eaf5`.
- App activa PID `24033`; Dropbear propio PID `24057` en `10.0.1.31:2222`.
- Snapshots ARM en `/mnt/us/neoreader/verify-carousel/` (1236 × 1648):
  - `home-2books.pgm`: carrusel con 2 portadas generadas centradas, tinta
    2,53 %.
  - `home-4books.pgm`: página 1/2 con 3 portadas y flecha siguiente, tinta
    2,76 %.
  - `home-page2.pgm`: página 2/2 con la cuarta portada centrada y flecha
    anterior, tinta 1,91 %.
- Comparación host x86_64/ARMv7 ignorando solo la zona de batería: **0
  píxeles de diferencia** en las tres capturas; el Kindle muestra batería real
  `43%`.

## E-Ink y rendimiento (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `259e3f5241fe42238be925e723044b5f6f61a37352bf62173f1c9eb8f31b61ee`.
- App activa PID `25287`; Dropbear propio PID `25311` en `10.0.1.31:2222`.
- Snapshots ARM en `/mnt/us/neoreader/verify-eink/` (1236 × 1648):
  - `settings-reading-auto.pgm` (`Refresco: Automático`),
    `settings-reading-full.pgm` (`Refresco: Completo`) y
    `settings-reading-partial.pgm` (`Refresco: Parcial`), con la sección
    Pantalla E-Ink y el texto de ayuda sin solapes.
  - `search-hit.pgm`: búsqueda resaltada tras render incremental sobre caché
    (1 píxel de diferencia frente al host ignorando la batería).
  - El Kindle muestra batería `41%` y luz frontal `24 / 24` (el host de
    snapshot usa `0 / 24`, de ahí la diferencia de texto en esa fila).
- Política de refresco y caché verificadas con tests: Auto parcial en cambios
  de página y GC16 cada 8, Completo siempre GC16, Parcial rápido; caché LRU de
  8 páginas con hits/misses y marcas incrementales idénticas al render directo.
- Benchmark en EPUB reales (`alice.epub` + `epictetus.epub`, 1,4 MB, 1689
  bloques, 220 páginas) en x86_64 release:
  `meta 3,6 ms · open 8,0 ms · paginate 26,0 ms · render 6,0 ms · marks 2,5 ms`.

## Release 0.3.0 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `e1fea4cd12923141e96af3020ae9fc28ac72f6d206edfaedc7bbddf78191f9a5`.
- `neoreader --version` en el Kindle responde `neoreader 0.3.0`.
- App activa PID `27045`; Dropbear propio PID `27069` en `10.0.1.31:2222`.
- Snapshot ARM `verify-030/home.pgm` (1236 × 1648, tinta 2,52 %) generado con
  el binario 0.3.0.
- Versión única de workspace `0.3.0` heredada por `neoreader-app` y
  `neoreader-engine`, `Cargo.lock` actualizado, `CHANGELOG.md` fechado y ADR
  0004 de versionado/release.

## Release 0.4.0 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `abbc8c2bfdc84d1f65f10728d0cf89d141a23e13f9e37eeb9da3955bcdff6d88`.
- `neoreader --version` en el Kindle responde `neoreader 0.4.0`.
- App activa PID `28583`; Dropbear propio PID `28607` en `10.0.1.31:2222`.
- Snapshots ARM en `/mnt/us/neoreader/verify-040/` (1236 × 1648):
  - `text-settings.pgm`: Ajustes → Lectura → Texto con perfiles Compacto/
    Normal/Grande, familias Sans/Serif/Mono, justificación, sangría y espacio
    entre párrafos; única diferencia con el host en la zona de batería
    (`x=999..1088`, `y=69..88`).
  - `rich-default.pgm`: HTML con imagen PNG local, cursiva, negrita, línea
    centrada, cita con sangría y párrafo posterior; **0 píxeles** de
    diferencia frente al host ignorando la batería.
- Corpus mínimo de EPUB con imagen PNG generado en tests (`reads_images_from_epub_spine`).
- `Cargo.lock` con `neoreader-app` y `neoreader-engine` en `0.4.0`.

## Release 0.5.0 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `f3ee48248c1c87bd241a81acfe723550eebf113a6e6086bee53d0f9a0cfd3d28`.
- `neoreader --version` en el Kindle responde `neoreader 0.5.0`.
- App activa PID `30344`; Dropbear propio PID `30368` en `10.0.1.31:2222`.
- Snapshots ARM en `/mnt/us/neoreader/verify-050/` (1236 × 1648):
  - `home-cover.pgm`: carrusel de Home con portada real EPUB visible y libro
    extra; 0 píxeles de diferencia con el host ignorando la zona de batería.
  - `filter.pgm`: pantalla **Filtrar biblioteca** con teclado móvil, consulta
    `alf` y un resultado; 0 píxeles de diferencia con el host ignorando la
    batería.
  - `list.pgm` y `grid.pgm`: Biblioteca en lista y rejilla 3×3 con portada
    real; todas las diferencias con el host son el texto de la ruta de
    biblioteca (los PGM usan `verify-050/lib` en el Kindle y
    `/tmp/opencode/library/lib` en el host), sin diferencias de layout.
- Portada real EPUB3/EPUB2 y caché perezosa cubiertas por tests; 40 tests OK.

## Release 0.6.0 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `910cda8909269bd01832b5f49026300c9aba0b038f7460c43a3713f7574f7ac8`.
- `neoreader --version` en el Kindle responde `neoreader 0.6.0`.
- App activa PID `31756`; Dropbear propio PID `31780` en `10.0.1.31:2222`.
- Snapshot ARM `/mnt/us/neoreader/verify-060/panel.pgm`: panel **Ajustes
  rápidos** abierto desde el lector con luz frontal `24 / 24`, modo noche,
  refresco E-Ink, perfil/tamaño, Wi-Fi activado, SSH activado, suspender y
  Volver. Las diferencias con el host (`0 / 24`, Wi-Fi desactivado, batería
  `41%`) son únicamente valores de estado; el layout coincide.
- Test de flujo del panel (luz, noche, refresco, perfil, A±, Wi-Fi, SSH,
  suspensión y persistencia) en verde; total 41 tests.

## Release 0.7.0 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `5001a0d50dc4a28641b80b8c8619e53d1d9cb5c2f51b2f81070d567bac971366`.
- Kindle accesible en `10.0.1.32:2222` tras cambio de lease DHCP;
  `neoreader --version` responde `neoreader 0.7.0`.
- App activa PID `3941`; Dropbear propio PID `3965`.
- Snapshots ARM en `/mnt/us/neoreader/verify-070/`:
  - `quick.pgm`: panel rápido con **slider de luz frontal** fijado en `12 / 24`
    tras toque en el centro (`ink 5,41 %`).
  - `reading.pgm`: Ajustes → Lectura con slider de luz frontal; en el Kindle
    aparece `24 / 24` (nivel real del dispositivo) frente a `0 / 24` del host,
    con el resto del layout coincidente.
- Test de flujo cubre slider por toque y arrastre (`App::drag`), refresco
  parcial durante arrastre, además de teclado/red/suspensión; 41 tests OK.

## Release 0.7.1 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `39bb92ee80e96ba9c4f020f3201d7ec859db06b8d839ff46a084037acd45297f`.
- `neoreader --version` en el Kindle (`10.0.1.32:2222`) responde
  `neoreader 0.7.1`.
- App activa PID `5229`; Dropbear propio PID `5253`.
- `verify-071/quick.pgm` generado en el dispositivo; slider de luz y panel
  rápido operativos.
- Corrección táctil verificada con test de regresión
  `preserves_touch_state_between_move_and_release`: pulsación → movimiento →
  liberación conserva el estado y emite `Tap`; evita que el lector quede sin
  respuesta tras el cambio a slider. Total 42 tests.

## Release 0.8.0 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `1ac0ea5dab04cd57d27fa28bfb095bb39f203d51ebe9714e2496e0f75e472e60`.
- `neoreader --version` responde `neoreader 0.8.0`; biblioteca del Kindle con
  6 libros, incluidos los EPUB reales enviados a `/mnt/us/documents/`:
  - `alice.epub` (`7cccec1c…`, 952,3 KB)
  - `epictetus.epub` (`1cb328e6…`, 448,1 KB)
- App activa PID `6378`; Dropbear propio PID `6402` en `10.0.1.32:2222`.
- Snapshots ARM en `/mnt/us/neoreader/verify-080/`: `reader.pgm` con
  subrayado por rango, `list.pgm` con la lista de **Notas** y extracto/nota, y
  `editor.pgm` con el editor de nota y teclado móvil.
- Selección libre, notas, edición, salto y eliminación cubiertos por
  `reader_free_selection_notes_and_list`; 43 tests OK.

## Release 0.9.0 (verificación posterior)

- Binario desplegado: `/mnt/us/neoreader/neoreader`, SHA-256
  `3a883e7e8f179fa5a861ee261bb3296d9753bd1ace9b84edd2aee8916a4b301b`.
- `neoreader --version` en el Kindle (`10.0.1.32:2222`) responde
  `neoreader 0.9.0`.
- App activa PID `8306`; Dropbear propio PID `8330`.
- Snapshots ARM en `/mnt/us/neoreader/verify-090/`:
  - `wifi-page.pgm`: Ajustes → Red → Wi-Fi con estado Conectado, SSID
    `AMP_HOME`, IP `10.0.1.32`, botón **Redes Wi-Fi** y Actualizar estado.
  - `networks.pgm`: escaneo real vía `wifid` con `AMP_HOME` (Señal 5/5 ·
    Recordada), `ZTE_2.4G_x3CcHP` (5/5 · Protegida) y `Livebox6s-00E8`
    (1/5 · Protegida); botón Actualizar.
  - `password.pgm`: pantalla **Contraseña Wi-Fi** para `ZTE_2.4G_x3CcHP` con
    teclado móvil ES/EN, campo enmascarado/placeholder, Limpiar y Conectar.
- Test de flujo WiFi (red guardada, protegida con contraseña corta/validación,
  red abierta, error de conexión, vuelta y estado desactivado) y test de parseo
  de `scanList`; 45 tests OK.

## Release 0.9.1 (verificación de conexión Wi-Fi y refactorización)

### Wi-Fi real en Kindle (10.0.1.32:2222, app 0.9.0 aún desplegada)

- Estado previo sin cortar SSH: `cmState=CONNECTED`, `wpa_state=COMPLETED`,
  `ssid=AMP_HOME`, `inet addr:10.0.1.32`.
- `lipc-set-prop com.lab126.wifid cmConnect "AMP_HOME"` devolvió `rc=0`; al
  primer sondeo: `state=CONNECTED`, `ssid=AMP_HOME`, `wpa_state=COMPLETED`,
  IP `10.0.1.32` y SSH siguió respondiendo.
- Ciclo de `createProfile`/`deleteProfile` con perfil de prueba temporal
  (SSID `NeoReaderTestNet`, PSK generada con `wpa_passphrase` y nunca impresa):
  `createProfile rc=0` añadió `netid = (5)`; `deleteProfile 5` devolvió `rc=0`
  (el parámetro es el `netid` numérico, no el SSID) y `profileData` volvió a
  contener solo los 3 perfiles previos sin rastro del perfil de prueba.
- Redes visibles en el escaneo (`AMP_HOME`, `ZTE_2.4G_x3CcHP`,
  `Livebox6s-00E8`): todas `WPA2 PSK`; no hay credenciales de otra red para
  probar una asociación nueva extremo a extremo, por lo que esa prueba queda
  pendiente de que el usuario introduzca la contraseña desde la pantalla
  **Contraseña Wi-Fi**. El perfil dummy no se conectó.
- `platform::wifi::connect` ahora deriva `smethod` de `key_mgmt` (`wpa2` por
  defecto, `wpa`, `sae` para WPA3 puro, `wpa2` en mixtas SAE/WPA2) y tiene test
  unitario (`selects_profile_smethod_from_key_mgmt`).

### Refactorización total (0.9.1)

- Nivel máximo de líneas por fichero `.rs` en el workspace: **543**
  (`engine/src/render.rs`); resto de ficheros por debajo de 600.
  `app/src/lib.rs` pasa de 7943 a 11 líneas y delega en `app/src/app/`.
- `wc -l` máximo comprobado con:
  `find . -path ./target -prune -o -name '*.rs' -print0 | xargs -0 wc -l | sort -n`
  (ningún resultado con más de 600 líneas).
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
  warnings` y `cargo test --workspace`: **46 tests OK** (18 app + 22 motor +
  6 integración).
- Build ARMv7 release `neoreader` 0.9.1: SHA-256
  `0c3154f16ee12d547b06a28eec78ea0972af2d3a834e80c66011e0bc21b8817c`.
- Comparación x86_64 0.9.0 vs 0.9.1 con los mismos datos y toques: `library`,
  `reader`, `quick`, `search` PGM idénticos píxel a píxel; `home`, `settings`,
  `wifi` y `networks` solo difieren en los dígitos de versión `0.9.0`→`0.9.1`.
- Desplegado en Kindle (`10.0.1.32:2222`): SHA-256
  `0c3154f16ee12d547b06a28eec78ea0972af2d3a834e80c66011e0bc21b8817c`,
  `neoreader --version` devuelve `neoreader 0.9.1`; app PID `11132`,
  Dropbear PID `11156`, enlace `AMP_HOME` con `wpa_state=COMPLETED` e IP
  `10.0.1.32`.
- Snapshots ARM en `/mnt/us/neoreader/verify-091/` (`wifi-page`, `networks`,
  `password`): comparados con `verify-090`, solo cambian la versión, el
  porcentaje de batería (41%→40%) y la ausencia puntual de `Livebox6s-00E8`
  en el escaneo; la pantalla de contraseña mantiene estructura y teclado.

## Release 0.10.0 (Olvidar red y estado en Home)

- **Olvidar red:** cada red recordada del escaneo muestra botón **Olvidar**;
  ejecuta `deleteProfile <netid>` en `wifid`, refresca el escaneo y muestra
  confirmación/error. `WifiNetwork` conserva `netid` al deduplicar BSSID y la
  eliminación real por `netid` ya quedó verificada en Kindle en la release
  0.9.1.
- **Home:** la cabecera muestra junto a la batería el estado de red:
  `Wi-Fi · AMP_HOME` conectado, `Wi-Fi sin conexión` o `Modo avión` con icono
  Wi-Fi tachado cuando el Wi-Fi está desactivado.
- **Desplegado en Kindle (`10.0.1.32:2222`):** SHA-256
  `7a66ccfac3739f2b62759b61eb112cfd6ad4a12ae733d0d2d2e9536b989aaa5e`,
  `neoreader --version` devuelve `neoreader 0.10.0`; app PID `12873`,
  Dropbear PID `12897`, `AMP_HOME` con `wpa_state=COMPLETED`, IP
  `10.0.1.32`.
- Snapshots ARM en `/mnt/us/neoreader/verify-0100/`: `home.pgm` muestra
  `Wi-Fi · AMP_HOME` y batería 40%; `networks.pgm` muestra **Olvidar** en
  `AMP_HOME` y chevrons en las redes protegidas; `wifi.pgm` mantiene la
  pantalla Wi-Fi. Snapshot de host con Wi-Fi ausente verificado visualmente
  con `Modo avión` y sin solapamientos.
- `cargo test --workspace`: **47 tests OK** (19 app + 22 motor + 6 integración).

## Release 0.11.0 (estado Wi-Fi/Modo avión en todas las pantallas)

- **Indicador en todas las pantallas con batería:** Biblioteca, filtro, Lector
  (icono compacto), Índice, Búsqueda, Marcadores, Notas, editor de nota,
  Ajustes, Ajustes rápidos y reposo muestran Wi-Fi/SSID, sin conexión o Modo
  avión junto a la batería. En Lector se redujo el botón de engranaje a 44 px
  para dejar espacio al icono de red sin solapar controles.
- **Opción Modo avión:** botón en Ajustes → Red y tercer botón en la fila de
  red de Ajustes rápidos (`Wi-Fi`, `Modo avión`, `SSH`), etiquetado
  `Modo avión: Activado/Desactivado` y conectado a la misma acción
  `ToggleAirplaneMode` que desactiva/activa Wi-Fi en `wifid`.
- **Desplegado en Kindle (`10.0.1.32:2222`):** SHA-256
  `3882b9eafd1e1fb5b33b58f35b267b05a75f0975d178eb8d885e41b14191f361`,
  `neoreader --version` devuelve `neoreader 0.11.0`; app PID `13980`,
  Dropbear PID `14004`, `AMP_HOME` con `wpa_state=COMPLETED`, IP
  `10.0.1.32`.
- Snapshots ARM en `/mnt/us/neoreader/verify-0110/`: `home`, `library`,
  `reader`, `quick`, `quick-airplane`, `settings`. `library` y `settings`
  muestran `Wi-Fi · AMP_HOME`; `reader` muestra icono Wi-Fi compacto junto a
  batería; `quick` incluye los tres botones de red; `quick-airplane` (toque
  simulado en snapshot, sin aplicar `set_enabled` al Kindle real) muestra
  `Modo avión` en cabecera, `Wi-Fi: desactivado` y `Modo avión: activado`.
- `cargo test --workspace`: **47 tests OK** (19 app + 22 motor + 6 integración).

## Release 0.11.1 (icono de avión y estado sin texto)

- `Icon::Airplane` añadido al set monocromo (polygon 16×16); sustituye al
  Wi-Fi tachado en el indicador de red, el icono compacto del lector y los
  botones **Modo avión**. Los indicadores junto a la batería quedan solo con
  icono (Wi-Fi, Wi-Fi tachado o avión), sin texto; las etiquetas de los botones
  de control se conservan.
- **Desplegado en Kindle (`10.0.1.35:2222`, IP DHCP nueva):** SHA-256
  `24216479b1ec92c8e4e271dc7ab8da182dc99b736672bbf72227b13138247d71`,
  `neoreader --version` devuelve `neoreader 0.11.1`; app PID `16037`,
  Dropbear PID `16061`, `AMP_HOME` con `wpa_state=COMPLETED`, IP
  `10.0.1.35`.
- Snapshots ARM en `/mnt/us/neoreader/verify-0111/`: `home.pgm` muestra solo
  icono Wi-Fi + batería sin texto; `settings.pgm` muestra el icono de avión
  como opción **Modo avión** en Ajustes → Red; `quick-airplane.pgm` (toque
  simulado en snapshot) muestra avión en cabecera y botón **Modo avión:
  activado**. Host sin Wi-Fi verificado con icono de avión junto a batería.
- `cargo test --workspace`: **47 tests OK**.

## Release 0.12.0 (redes guardadas)

- `platform::wifi::saved_networks()` parsea `profileData` sin incluir `psk`;
  `scan_wifi_networks` fusiona el escaneo con los perfiles guardados. Las redes
  guardadas fuera de alcance aparecen al final como `Sin señal · Guardada` con
  botón **Olvidar**; las visibles completan `known`/`netid` desde `profileData`.
- **Desplegado en Kindle (`10.0.1.36:2222`):** SHA-256
  `1388b2054aec975deea3903dfc6905242285fa6681d7eb3661cfa7d62b2fab69`,
  `neoreader --version` devuelve `neoreader 0.12.0`; app PID `17958`,
  Dropbear PID `17982`, `AMP_HOME` con `wpa_state=COMPLETED`, IP
  `10.0.1.36`.
- Snapshot ARM `/mnt/us/neoreader/verify-0120/networks.pgm`: 5 filas — 3
  visibles (`AMP_HOME` Recordada, `ZTE_2.4G_x3CcHP` Protegida,
  `Livebox6s-00E8` Protegida) y las 2 guardadas fuera de alcance (`AMP_Home`
  y `VIRGIN-telco_CA45`) como `Sin señal · Guardada` con **Olvidar**.
- `cargo test --workspace`: **49 tests OK** (21 app + 22 motor + 6 integración).

## Pruebas

```text
cargo fmt --all --check                                OK
cargo clippy --workspace --all-targets -- -D warnings  OK
cargo test --workspace                                 49 tests OK
```
