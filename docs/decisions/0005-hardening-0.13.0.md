# ADR 0005 — Endurecimiento y corrección de defectos críticos (0.13.0)

- **Estado:** aceptada y desplegada en Kindle; pendiente de revisión, merge y tag (rama de trabajo `audit/hardening-0.12.0`)
- **Fecha:** 2026-12-17
- **Ámbito:** `app/` y `engine/` (versión 0.13.0)
- **Relacionado:** `docs/app.md`, `docs/engine.md`, `docs/security.md`,
  `docs/decisions/0003-aplicacion-autonoma-rust.md`

## Contexto

La auditoría técnica de NeoReader 0.12.0 detectó riesgos en el servidor SSH
(sin autenticación y activo por defecto), credenciales Wi-Fi visibles en
`argv`, escrituras no atómicas, falta de límites en EPUB/ZIP/imágenes y
validación insuficiente de framebuffer e input evdev.

## Decisiones

### SSH: tres modalidades explícitas

- `SshMode` (`disabled`, `public_key`, `no_password`) sustituye al booleano
  `ssh_server`. Las instalaciones nuevas parten de **desactivado**.
- **Clave pública:** valida `authorized_keys` (clave OpenSSH plausible) y
  arranca Dropbear con `-s` (sin login por contraseña). Antes de arrancar quita
  permisos de escritura de grupo/otros a `/tmp/root` para que el Dropbear del
  firmware acepte autenticación por clave.
- **Sin contraseña:** solo se activa a mano; única modalidad que recibe `-n`.
  La UI muestra advertencia explícita y el binario CLI dispone de
  `--ssh-mode disabled|public-key|no-password`.
- Las reglas de iptables se añaden solo después de comprobar proceso gestionado
  y puerto 2222 escuchando (`/proc/net/tcp*`); se retiran al desactivar, al
  fallar el arranque o al no quedar escuchando. El estado "activo" exige
  proceso gestionado y listener real.
- Migración: un `ssh_server=1` legado **no** reactiva SSH sin contraseña ni
  ningún modo automáticamente. Se guarda `ssh_mode`; `ssh_server` se mantiene
  como espejo legado (`1` solo para no-password, `0` en el resto).

### Credenciales Wi-Fi

`wpa_passphrase` deja de lanzarse con la contraseña en argumentos. La PSK WPA
se deriva en proceso con PBKDF2-HMAC-SHA1 (4096 iteraciones, 32 bytes) en
`app/src/platform/wpa.rs`, sin dependencias nuevas y con el vector de prueba
IEEE 802.11i. Se mantiene el pase directo de PSK hexadecimal de 64 caracteres.

### Persistencia atómica

`platform::atomic::write_atomic` escribe en un temporal oculto en el mismo
directorio, hace `sync_all`, renombra atómicamente, sincroniza el directorio
cuando el sistema lo permite y elimina temporales huérfanos. Se aplica a
`settings.tsv`, `progress.tsv`, `bookmarks.tsv`, `highlights.tsv` y
`last_read.txt`; si falla la escritura no se destruye el fichero anterior.

### Límites de recursos del motor

`EngineLimits` configurable (por defecto: 128 MiB EPUB, 32 MiB documento,
32 MiB por entrada ZIP, 128 MiB acumulados, 10 000 entradas, 16 MiB imagen,
16 MP y 1200 px de lado) valida tamaños de fichero, ZIP y dimensiones antes de
reservar memoria o decodificar. Los errores usan `EngineError::ResourceLimit`.
Las funciones públicas existentes usan `EngineLimits::default()`; las
variantes `*_with_limits` permiten configurar los límites.

### Framebuffer e input

Framebuffer valida dimensiones, `bpp`, offsets, `line_length`, límites de
`mmap` y resultados de ioctl; `present` reintenta `EINTR` y respeta la memoria
visible. `EvdevInput::open_auto` descubre `/dev/input/event*` por capacidades
evdev; `--input-dev` sigue disponible como override manual. Las coordenadas se
validan y limitan a la pantalla.

## Consecuencias

- Sin dependencias nuevas ni cambios en formatos de datos existentes.
- Cambio de comportamiento intencionado: SSH queda desactivado por defecto y
  el modo sin contraseña exige acción explícita.
- `cargo clippy --all-features` y `cargo audit` pasan a formar parte de la CI.
