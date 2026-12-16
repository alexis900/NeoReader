# Seguridad

## 1. Restricciones de la auditoría original

La fase de auditoría se realizó en modo solo lectura sobre el Kindle:

- sin modificar archivos del dispositivo;
- sin instalar paquetes;
- sin actualizar KOReader;
- sin cambiar ajustes;
- sin crear ni eliminar archivos del proyecto;
- sin commits.

Las comprobaciones fueron `ls`, `find`, `cat`, `sed`, `grep`, `ps`, `wc`, `du`,
`tr` y lectura de `/proc`.

## 2. Hallazgo: SSH root sin contraseña

En el dispositivo auditado, `settings.reader.lua` contiene:

```lua
["SSH_allow_no_password"] = true,
["SSH_force_kill_clients"] = true,
```

El plugin `SSH.koplugin` arranca Dropbear con `-n` cuando
`allow_no_password` está activo y abre el puerto 2222. Esto permitió la
auditoría y el despliegue de la demo, pero es una configuración de desarrollo:

- no debe permanecer activa en un dispositivo expuesto;
- no debe copiarse a producción;
- no debe documentarse como credencial reutilizable.

No se ha incluido ninguna contraseña, clave o token en el repositorio.

## 3. Cambios realizados para la release 0.3.0

Con autorización explícita del usuario para crear y mostrar una primera versión:

- se copió `NeoReader.koplugin` en `/mnt/us/koreader/plugins/`;
- se hizo copia de seguridad de `settings.reader.lua` en
  `/mnt/us/koreader/settings.reader.lua.pre-neoreader`;
- se cambió `start_with` de `homescreen_simpleui` a `filemanager`;
- se añadió `simpleui` a `plugins_disabled` para evitar conflicto entre ambas
  interfaces;
- se lanzó KOReader por SSH para verificar la Home;
- se generó una captura de pantalla de verificación.

Estos cambios afectan solo a la configuración del Kindle de pruebas. Para
volver al estado anterior basta restaurar
`/mnt/us/koreader/settings.reader.lua.pre-neoreader` y reiniciar KOReader.

## 4. Principios para el código futuro

- Sin secretos en el repositorio (claves, certificados, `.env`, tokens).
- Sin red, backend, NeoServer ni sincronización en esta fase.
- Sin privilegios adicionales ni cambios en el framework del Kindle. La
  integración Kindle se limita a interfaces soportadas: `/mnt/us/emergency.sh`
  para autoarranque (solo si es propiedad de NeoReader), `com.lab126.powerd`
  para luz frontal, `com.lab126.wifid` para Wi-Fi y `lab126_gui` para volver a
  la interfaz nativa. El reposo es una pantalla propia dentro de la app (sin
  escribir en `/sys/power`). No se modifica rootfs ni `/etc/upstart`.
- Sin nuevos servicios expuestos por NeoReader en la app. La excepción
  controlada es el ajuste de desarrollo **Servidor SSH** (activo por defecto),
  que permite a la app levantar o detener un Dropbear sin autenticación
  mientras NeoReader está abierto; es solo para el Kindle de pruebas en red
  local y no se distribuye como función de producción.
- Las imágenes de EPUB/HTML y las portadas EPUB se decodifican solo desde el
  propio contenedor o junto al HTML local, nunca por red; se rechazan imágenes
  de más de 16 MP y se limitan a 1200 px de lado máximo antes de guardarse en
  memoria.
- La contraseña de Wi-Fi se lee en memoria y se entrega a `wifid` (PSK mediante
  `wpa_passphrase`/`createProfile`); NeoReader no la guarda en `settings.tsv`
  ni la registra en logs. Los perfiles quedan gestionados por el sistema
  Kindle y el selector solo actúa sobre la red local.
- Cualquier integración de red futura se diseña y audita aparte.
- Los logs no deben incluir rutas sensibles, tokens ni datos personales
  innecesarios.
