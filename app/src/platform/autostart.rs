//! Boot autostart through the KMC `/mnt/us/emergency.sh` hook.
//!
//! The KMC hotfix runs this script on `framework_ready`. NeoReader only owns
//! the file while its marker is present, so an existing user emergency script
//! is never overwritten.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const HOOK: &str = "/mnt/us/emergency.sh";
const MARKER: &str = "NeoReader autostart hook";
const ENABLED: &str = "/mnt/us/neoreader/autostart.enabled";
const SCRIPTLET: &str = "/mnt/us/documents/NeoReader.sh";
const LOG: &str = "/mnt/us/neoreader/autostart.log";

fn is_ours() -> bool {
    fs::read_to_string(HOOK)
        .map(|text| text.contains(MARKER))
        .unwrap_or(false)
}

pub fn apply(enabled: bool) -> Result<(), String> {
    fs::create_dir_all("/mnt/us/neoreader")
        .map_err(|err| format!("create NeoReader dir: {err}"))?;
    if enabled {
        if Path::new(HOOK).exists() && !is_ours() {
            return Err(format!("{HOOK} exists and is not managed by NeoReader"));
        }
        fs::write(ENABLED, "1\n").map_err(|err| format!("write {ENABLED}: {err}"))?;
        let script = format!(
            "#!/bin/sh\n\
# {MARKER} (managed by NeoReader; do not edit)\n\
if [ -f {ENABLED} ] && [ -x {SCRIPTLET} ]; then\n\
    nohup setsid sh -c 'sleep 5; exec {SCRIPTLET}' >>{LOG} 2>&1 < /dev/null &\n\
fi\n"
        );
        fs::write(HOOK, script).map_err(|err| format!("write {HOOK}: {err}"))?;
        let mut permissions = fs::metadata(HOOK)
            .map_err(|err| format!("stat {HOOK}: {err}"))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(HOOK, permissions).map_err(|err| format!("chmod {HOOK}: {err}"))?;
    } else {
        let _ = fs::remove_file(ENABLED);
        if is_ours() {
            let _ = fs::remove_file(HOOK);
        }
    }
    Ok(())
}
