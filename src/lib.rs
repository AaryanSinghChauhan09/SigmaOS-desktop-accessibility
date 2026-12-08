#![forbid(unsafe_code)]
//! SigmaOS-desktop-accessibility — AT-SPI / a11y stack inspector.
//!
//! Checks accessibility bus availability, registered AT-SPI
//! clients, GTK_MODULES/a11y env flags, and orca presence.

use std::collections::BTreeSet;
use std::path::Path;

/// Accessibility-related environment variables we care about.
pub const A11Y_ENV_VARS: &[&str] = &[
    "GTK_MODULES",
    "QT_ACCESSIBILITY",
    "NO_AT_BRIDGE",
    "GNOME_ACCESSIBILITY",
    "CLUTTER_ACCESSIBILITY",
    "AT_SPI_BUS_ADDRESS",
];

/// Accessibility-related processes.
pub const A11Y_PROCS: &[&str] = &[
    "orca",
    "at-spi-bus-launcher",
    "at-spi2-registryd",
    "caribou",
    "onboard",
];

/// Inspect a11y env state.
#[derive(Debug, Clone)]
pub struct A11yEnv {
    pub vars: BTreeSet<(String, String)>,
    pub gtk_modules_has_atk_bridge: bool,
    pub no_at_bridge_set: bool,
    pub qt_a11y_enabled: bool,
}

pub fn inspect_env() -> A11yEnv {
    let mut vars = BTreeSet::new();
    let mut gtk_atk = false;
    let mut no_bridge = false;
    let mut qt = false;
    for k in A11Y_ENV_VARS {
        if let Ok(v) = std::env::var(k) {
            if k == &"GTK_MODULES" && v.split(':').any(|m| m == "atk-bridge") {
                gtk_atk = true;
            }
            if k == &"NO_AT_BRIDGE" && v == "0" {
                no_bridge = false;
            }
            if k == &"NO_AT_BRIDGE" && v != "0" {
                no_bridge = true;
            }
            if k == &"QT_ACCESSIBILITY" && v == "1" {
                qt = true;
            }
            vars.insert((k.to_string(), v));
        }
    }
    A11yEnv {
        vars,
        gtk_modules_has_atk_bridge: gtk_atk,
        no_at_bridge_set: no_bridge,
        qt_a11y_enabled: qt,
    }
}

/// Check if a11y bus socket exists.
pub fn a11y_bus_present() -> bool {
    // AT-SPI2 registry socket
    for p in ["/run/user/1000/at-spi/bus_0", "/run/at-spi/bus"] {
        if Path::new(p).exists() {
            return true;
        }
    }
    // dynamic /run/user/<uid>
    if let Ok(rd) = std::fs::read_dir("/run/user") {
        for e in rd.flatten() {
            let p = e.path().join("at-spi/bus_0");
            if p.exists() {
                return true;
            }
        }
    }
    false
}

/// Which a11y processes are running.
pub fn running_procs() -> Vec<&'static str> {
    A11Y_PROCS
        .iter()
        .filter(|p| {
            std::process::Command::new("pgrep")
                .args(["-x", p])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        })
        .copied()
        .collect()
}

/// Audit findings.
pub fn audit() -> Vec<String> {
    let mut out = Vec::new();
    let env = inspect_env();
    let bus = a11y_bus_present();
    let procs = running_procs();

    if !bus {
        out.push("AT-SPI bus socket not found".into());
    }
    if !env.gtk_modules_has_atk_bridge && std::env::var("GTK_MODULES").is_err() {
        out.push("GTK_MODULES lacks atk-bridge (GTK a11y bridge disabled)".into());
    }
    if env.no_at_bridge_set {
        out.push("NO_AT_BRIDGE set — AT-SPI disabled".into());
    }
    if procs.is_empty() && bus {
        out.push("AT-SPI bus present but no a11y helper processes (orca/registryd)".into());
    }
    out
}

/// Score: 0-100 accessibility readiness.
pub fn score() -> u8 {
    let mut s = 0u8;
    if a11y_bus_present() {
        s += 40;
    }
    let env = inspect_env();
    if env.gtk_modules_has_atk_bridge {
        s += 20;
    }
    if !env.no_at_bridge_set {
        s += 10;
    }
    if env.qt_a11y_enabled {
        s += 10;
    }
    if !running_procs().is_empty() {
        s += 20;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_inspect() {
        let e = inspect_env();
        // fields exist regardless of live env
        assert!(e.vars.len() <= A11Y_ENV_VARS.len());
    }

    #[test]
    fn score_bounded() {
        let s = score();
        assert!(s <= 100);
    }

    #[test]
    fn audit_is_vec() {
        let a = audit();
        // just ensure it doesn't panic
        let _ = a.len();
    }
}
