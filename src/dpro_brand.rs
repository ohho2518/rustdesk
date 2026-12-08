// dPRO Remote branding (fork of RustDesk, AGPL-3.0).
// A signed custom.txt applied after this still overrides these values.
use base::config::keys;
use hbb_common::config;

// Internal name: used for the install folder, Windows service, registry and
// config paths. The installer rejects spaces (validate_install_app_name), so
// this uses a hyphen; the user-facing ProductName stays "dPRO Remote".
pub const APP_NAME: &str = "dPRO-Remote";
// Name people read: ProductName, Android label, and every "RustDesk" in a UI text
// (lang.rs translate() swaps it in). Never use it for paths, services or window lookup.
pub const DISPLAY_NAME: &str = "dPRO Remote";
pub const RENDEZVOUS_SERVER: &str = "rd.dproiinotech.com";

// Two version numbers (d_Remote PROTOCOL-007):
// - crate::VERSION (Cargo.toml) stays at the upstream base (1.5.4). Peers send it in the
//   handshake and gate features on it (keyboard modes, clipboard, file transfer resume,
//   multi-session...), so lowering it would switch those features off between dPRO clients.
// - The dPRO version shown to people (About page, Windows "Apps" list) comes from
//   flutter/pubspec.yaml, the single source that also sets the Android/Windows file version.
const PUBSPEC: &str = include_str!("../flutter/pubspec.yaml");

pub fn display_version() -> String {
    PUBSPEC
        .lines()
        .find_map(|l| l.strip_prefix("version:"))
        .and_then(|v| v.trim().split('+').next())
        .filter(|v| !v.is_empty())
        .unwrap_or(crate::VERSION)
        .to_owned()
}

// Public key of the self-hosted hbbs (id_ed25519.pub), injected at build time:
// DPRO_RS_KEY=<key> cargo build ...
const RS_KEY: Option<&str> = option_env!("DPRO_RS_KEY");

pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();

    let mut defaults = config::DEFAULT_SETTINGS.write().unwrap();
    defaults.insert(
        keys::OPTION_CUSTOM_RENDEZVOUS_SERVER.to_owned(),
        RENDEZVOUS_SERVER.to_owned(),
    );
    defaults.insert(
        keys::OPTION_RELAY_SERVER.to_owned(),
        RENDEZVOUS_SERVER.to_owned(),
    );
    if let Some(key) = RS_KEY.filter(|k| !k.is_empty()) {
        defaults.insert(keys::OPTION_KEY.to_owned(), key.to_owned());
    }
    drop(defaults);

    // Upstream update checks would offer the official RustDesk build.
    config::OVERWRITE_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_ENABLE_CHECK_UPDATE.to_owned(), "N".to_owned());
    let mut overwrite = config::OVERWRITE_SETTINGS.write().unwrap();
    overwrite.insert(keys::OPTION_ALLOW_AUTO_UPDATE.to_owned(), "N".to_owned());
    // Pilot policy (d_Remote PROJECT_PLAN 3.1 / CONSENT_LAYER_SPEC 8): the person at the
    // controlled machine must always see the session and keep control of it.
    for key in [
        keys::OPTION_ENABLE_PRIVACY_MODE,
        keys::OPTION_ENABLE_BLOCK_INPUT,
        keys::OPTION_ALLOW_REMOTE_CONFIG_MODIFICATION,
        keys::OPTION_ALLOW_AUTO_RECORD_INCOMING,
    ] {
        overwrite.insert(key.to_owned(), "N".to_owned());
    }
    drop(overwrite);
    config::BUILTIN_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_HIDE_TRAY.to_owned(), "N".to_owned());
}
