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

## 2. SSH: tres modalidades y advertencias

El servidor SSH de NeoReader (`/mnt/us/neoreader/bin/dropbear`, puerto 2222)
tiene tres modos explícitos persistidos como `ssh_mode` en `settings.tsv`:

| Modo | Autenticación | Arranque/red | Riesgo |
|---|---|---|---|
| **Desactivado** (por defecto) | Ninguna; no arranca Dropbear | No abre puerto ni reglas de firewall | Ninguno mientras no se active |
| **Clave pública** | `authorized_keys` en `/mnt/us/neoreader/settings/SSH/authorized_keys`; Dropbear `-s` | Arranca solo con clave válida y reglas iptables ajustadas al listener real | Acceso root con la clave privada; protege el fichero y su clave |
| **Sin contraseña** (explícito) | Ninguna; Dropbear `-n` | Arranca y abre reglas solo tras acción manual | **Cualquiera que alcance el puerto 2222 en la red puede iniciar sesión como root** |

- El modo **Sin contraseña** está desactivado por defecto y no se activa
  automáticamente al actualizar: el antiguo `ssh_server=1` de 0.12.0 se ignora
  al cargar y hay que elegirlo de forma explícita en la UI o con
  `neoreader --ssh-mode no-password`.
- La UI de Ajustes → Red → SSH muestra los tres modos, el estado real
  (Activo/Detenido) y una advertencia visible en el modo sin contraseña; el
  panel de Ajustes rápidos también advierte cuando está seleccionado.
- El estado "activo" exige proceso gestionado y puerto 2222 escuchando según
  `/proc/net/tcp`/`tcp6`. Al desactivar, fallar el arranque o no quedar
  escuchando se detiene el proceso y se eliminan las reglas de iptables.
- El binario Dropbear y las claves privadas no se versionan; la validación de
  `authorized_keys` solo acepta claves públicas OpenSSH plausibles.

## 3. Credenciales Wi-Fi

- La contraseña Wi-Fi se lee en memoria y nunca se pasa como argumento de
  proceso ni se escribe en logs. La PSK WPA/WPA2 se deriva en proceso con
  PBKDF2-HMAC-SHA1 (4096 iteraciones, `app/src/platform/wpa.rs`) y se entrega
  solo por stdin a `com.lab126.wifid` mediante `createProfile`.
- Se acepta directamente una PSK hexadecimal de 64 caracteres; las frases de
  8..63 caracteres se validan y no se persisten en `settings.tsv` ni en otros
  ficheros de NeoReader.

## 4. Persistencia y datos

- `settings.tsv`, `progress.tsv`, `bookmarks.tsv`, `highlights.tsv` y
  `last_read.txt` se escriben de forma atómica: temporal en el mismo
  directorio, `sync_all`, `rename` y sincronización best-effort del directorio.
  Los temporales huérfanos se limpian; un fallo no destruye el fichero previo.
- No se incluyen secretos, claves, certificados, tokens ni `.env` en el repo.

## 5. Límites de EPUB, imágenes y dispositivo

- El motor aplica `EngineLimits` (tamaño de EPUB/documento/entrada ZIP, límite
  acumulado de descompresión, número de entradas, bytes y píxeles de imagen)
  antes de reservar memoria o decodificar. Los errores son acotados
  (`EngineError::ResourceLimit`), sin pánicos.
- El framebuffer valida dimensiones, offsets, `line_length`, `smem_len`,
  overflow y resultados de ioctl antes de mapear/escribir; el input táctil se
  detecta por capacidades evdev y las coordenadas se limitan a la pantalla.

## 6. Principios para el código

- Sin red, backend, NeoServer ni sincronización; sin privilegios adicionales
  ni cambios en rootfs o `/etc/upstart`.
- La integración Kindle se limita a interfaces soportadas:
  `/mnt/us/emergency.sh` para autoarranque (solo si es propiedad de NeoReader),
  `com.lab126.powerd` para luz frontal/diagnóstico, `com.lab126.wifid` para
  Wi-Fi y `lab126_gui` para volver a la interfaz nativa.
- No se modifica `/sys/power`; el reposo es una pantalla propia de la app.
- Cualquier integración de red futura se diseña y audita aparte.
- Los logs no deben incluir rutas sensibles, tokens, contraseñas ni datos
  personales innecesarios.
