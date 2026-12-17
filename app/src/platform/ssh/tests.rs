use super::*;

use std::cell::{Cell, RefCell};

struct MockOps {
    authorized_keys: Result<String, String>,
    running: RefCell<Option<(i32, SshMode)>>,
    listening: Cell<bool>,
    spawn_fails: bool,
    spawn_sets_running: bool,
    spawn_sets_listening: bool,
    stop_fails: bool,
    firewall_fails: bool,
    remove_firewall_fails: bool,
    calls: RefCell<Vec<String>>,
    firewall: Cell<bool>,
}

impl Default for MockOps {
    fn default() -> Self {
        Self {
            authorized_keys: Ok("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl test@example".into()),
            running: RefCell::new(None),
            listening: Cell::new(false),
            spawn_fails: false,
            spawn_sets_running: true,
            spawn_sets_listening: true,
            stop_fails: false,
            firewall_fails: false,
            remove_firewall_fails: false,
            calls: RefCell::new(Vec::new()),
            firewall: Cell::new(false),
        }
    }
}

impl MockOps {
    fn log(&self, event: &str) {
        self.calls.borrow_mut().push(event.to_string());
    }

    fn with_running(mode: SshMode) -> Self {
        let ops = Self::default();
        *ops.running.borrow_mut() = Some((42, mode));
        ops.listening.set(true);
        ops
    }
}

impl SshOps for MockOps {
    fn read_authorized_keys(&self) -> Result<String, String> {
        self.log("read_keys");
        self.authorized_keys.clone()
    }

    fn running(&self) -> Option<(i32, SshMode)> {
        *self.running.borrow()
    }

    fn port_listening(&self) -> bool {
        self.listening.get()
    }

    fn spawn_dropbear(&self, mode: SshMode) -> Result<(), String> {
        self.log(&format!("spawn:{}", mode.code()));
        if self.spawn_fails {
            return Err("spawn failed".into());
        }
        if self.spawn_sets_running {
            *self.running.borrow_mut() = Some((101, mode));
        }
        if self.spawn_sets_listening {
            self.listening.set(true);
        }
        Ok(())
    }

    fn stop_pid(&self, pid: i32) -> Result<(), String> {
        self.log(&format!("stop:{pid}"));
        if self.stop_fails {
            return Err("stop failed".into());
        }
        *self.running.borrow_mut() = None;
        self.listening.set(false);
        Ok(())
    }

    fn ensure_firewall(&self) -> Result<(), String> {
        self.log("firewall_add");
        if self.firewall_fails {
            return Err("firewall add failed".into());
        }
        self.firewall.set(true);
        Ok(())
    }

    fn remove_firewall(&self) -> Result<(), String> {
        self.log("firewall_remove");
        if self.remove_firewall_fails {
            return Err("firewall remove failed".into());
        }
        self.firewall.set(false);
        Ok(())
    }
}

#[test]
fn disabled_mode_stops_process_and_removes_firewall() {
    let ops = MockOps::with_running(SshMode::AllowNoPassword);
    ops.firewall.set(true);
    apply_mode_with(&ops, SshMode::Disabled, false).unwrap();
    let calls = ops.calls.borrow().clone();
    assert_eq!(calls, vec!["stop:42", "firewall_remove"]);
    assert!(!ops.listening.get());
    assert!(ops.running().is_none());
    assert!(!ops.firewall.get());
}

#[test]
fn disabled_mode_cleans_rules_without_process() {
    let ops = MockOps::default();
    ops.firewall.set(true);
    apply_mode_with(&ops, SshMode::Disabled, false).unwrap();
    assert_eq!(*ops.calls.borrow(), vec!["firewall_remove"]);
    assert!(!ops.firewall.get());
}

#[test]
fn public_key_mode_requires_valid_key_before_spawn() {
    let ops = MockOps {
        authorized_keys: Ok("not a key".into()),
        ..MockOps::default()
    };
    let err = apply_mode_with(&ops, SshMode::PublicKey, false).unwrap_err();
    assert!(err.contains("authorized_keys"));
    assert_eq!(*ops.calls.borrow(), vec!["read_keys"]);
}

#[test]
fn public_key_mode_spawns_with_key_and_enables_firewall() {
    let ops = MockOps::default();
    apply_mode_with(&ops, SshMode::PublicKey, false).unwrap();
    let calls = ops.calls.borrow().clone();
    assert_eq!(calls, vec!["read_keys", "spawn:public_key", "firewall_add"]);
    assert!(ops.firewall.get());
    assert!(ops.listening.get());
    assert_eq!(ops.running().unwrap().1, SshMode::PublicKey);
}

#[test]
fn no_password_mode_is_explicit_and_does_not_require_keys() {
    let ops = MockOps {
        authorized_keys: Err("missing".into()),
        ..MockOps::default()
    };
    apply_mode_with(&ops, SshMode::AllowNoPassword, false).unwrap();
    let calls = ops.calls.borrow().clone();
    assert_eq!(calls, vec!["spawn:no_password", "firewall_add"]);
    assert_eq!(ops.running().unwrap().1, SshMode::AllowNoPassword);
}

#[test]
fn same_mode_reuses_service_without_duplicate_process() {
    let ops = MockOps::with_running(SshMode::PublicKey);
    apply_mode_with(&ops, SshMode::PublicKey, false).unwrap();
    let calls = ops.calls.borrow().clone();
    assert_eq!(calls, vec!["read_keys", "firewall_add"]);
    assert_eq!(ops.running().unwrap().0, 42);
    assert!(ops.firewall.get());
}

#[test]
fn switching_mode_stops_previous_process_and_firewall() {
    let ops = MockOps::with_running(SshMode::AllowNoPassword);
    apply_mode_with(&ops, SshMode::PublicKey, false).unwrap();
    let calls = ops.calls.borrow().clone();
    assert_eq!(
        calls,
        vec![
            "read_keys",
            "stop:42",
            "firewall_remove",
            "spawn:public_key",
            "firewall_add"
        ]
    );
    assert_eq!(ops.running().unwrap().1, SshMode::PublicKey);
    assert!(ops.firewall.get());
}

#[test]
fn spawn_failure_cleans_up_firewall_and_reports_error() {
    let ops = MockOps {
        spawn_fails: true,
        ..MockOps::default()
    };
    let err = apply_mode_with(&ops, SshMode::AllowNoPassword, false).unwrap_err();
    assert!(err.contains("spawn failed"));
    let calls = ops.calls.borrow().clone();
    assert_eq!(calls, vec!["spawn:no_password", "firewall_remove"]);
    assert!(!ops.firewall.get());
    assert!(ops.running().is_none());
}

#[test]
fn process_that_does_not_listen_is_stopped_and_not_reported_active() {
    let ops = MockOps {
        spawn_sets_listening: false,
        ..MockOps::default()
    };
    let err = apply_mode_with(&ops, SshMode::PublicKey, false).unwrap_err();
    assert!(err.contains("did not start listening"));
    let calls = ops.calls.borrow().clone();
    assert_eq!(
        calls,
        vec![
            "read_keys",
            "spawn:public_key",
            "stop:101",
            "firewall_remove"
        ]
    );
    assert!(ops.running().is_none());
    assert!(!ops.firewall.get());
}

#[test]
fn firewall_failure_stops_service_and_cleans_rules() {
    let ops = MockOps {
        firewall_fails: true,
        ..MockOps::default()
    };
    let err = apply_mode_with(&ops, SshMode::AllowNoPassword, false).unwrap_err();
    assert!(err.contains("configure SSH firewall"));
    let calls = ops.calls.borrow().clone();
    assert_eq!(
        calls,
        vec![
            "spawn:no_password",
            "firewall_add",
            "stop:101",
            "firewall_remove"
        ]
    );
    assert!(ops.running().is_none());
    assert!(!ops.firewall.get());
}

#[test]
fn validates_authorized_keys_formats() {
    assert!(validate_authorized_keys("# comment\n").is_err());
    assert!(validate_authorized_keys("ssh-ed25519 !!!invalid").is_err());
    assert!(validate_authorized_keys("").is_err());
    assert!(validate_authorized_keys(
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl test@example"
    )
    .is_ok());
    assert!(validate_authorized_keys(
        "restrict ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQDtWc4XqR5FpQhK4wZ6xB4m1f1Xqz0KQ5x2+P6m3a7hV8k0Q2mZ example"
    )
    .is_ok());
}

#[test]
fn dropbear_args_use_n_only_for_explicit_no_password_mode() {
    let public = dropbear_args(SshMode::PublicKey, 2222).unwrap();
    assert!(public.iter().any(|arg| arg == "-s"));
    assert!(!public.iter().any(|arg| arg == "-n"));
    let no_password = dropbear_args(SshMode::AllowNoPassword, 2222).unwrap();
    assert!(no_password.iter().any(|arg| arg == "-n"));
    assert!(!no_password.iter().any(|arg| arg == "-s"));
    assert!(dropbear_args(SshMode::Disabled, 2222).is_err());
}

#[test]
fn proc_table_listens_parses_ipv4_and_ipv6() {
    let ipv4 = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 00000000:08AE 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 12345 1 0000000000000000 100 0 0 10 0\n";
    assert!(proc_table_listens(ipv4, 2222));
    assert!(!proc_table_listens(ipv4, 22));
    let ipv6 = "  sl  local_address rem_address   st\n   0: 00000000000000000000000000000000:08AE 00000000000000000000000000000000:0000 0A\n";
    assert!(proc_table_listens(ipv6, 2222));
    assert!(!proc_table_listens("bad", 2222));
}

#[test]
fn parses_ssh_mode_codes() {
    assert_eq!(SshMode::default(), SshMode::Disabled);
    assert_eq!(SshMode::from_code("disabled"), Some(SshMode::Disabled));
    assert_eq!(SshMode::from_code("public_key"), Some(SshMode::PublicKey));
    assert_eq!(SshMode::from_code("public-key"), Some(SshMode::PublicKey));
    assert_eq!(
        SshMode::from_code("no_password"),
        Some(SshMode::AllowNoPassword)
    );
    assert_eq!(SshMode::from_code("bogus"), None);
}

#[test]
fn dropbear_home_permissions_drop_group_and_world_write() {
    assert_eq!(super::real::safe_home_mode(0o2770), 0o2700);
    assert_eq!(super::real::safe_home_mode(0o0700), 0o0700);
    assert_eq!(super::real::safe_home_mode(0o0777), 0o0700);
}

#[test]
fn managed_process_matches_only_the_neo_reader_dropbear_path() {
    let expected = std::path::Path::new("/mnt/us/neoreader/bin/dropbear");
    assert!(super::real::cmdline_is_managed(
        &["/mnt/us/neoreader/bin/dropbear".into(), "-s".into()],
        expected
    ));
    assert!(!super::real::cmdline_is_managed(
        &["/usr/sbin/dropbear".into(), "-p".into(), "2222".into()],
        expected
    ));
    assert!(!super::real::cmdline_is_managed(
        &["/bin/sh".into(), "/mnt/us/neoreader/bin/dropbear".into()],
        expected
    ));
}
