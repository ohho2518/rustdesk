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

// Pilot policy (d_Remote PROJECT_PLAN 3.1 / CONSENT_LAYER_SPEC 8, BACKLOG P0-1): the person at
// the controlled machine must always see the session and keep control of it.
//
// apply() below also locks the matching options to "N", but an option alone is not enough:
// access-mode "full" turns every permission on, a server can send control permissions that
// take precedence, and a custom.txt signed with RustDesk's key may overwrite OVERWRITE_SETTINGS
// and BUILTIN_SETTINGS. So each feature is also refused in code where it acts:
// - privacy mode, block input: server::Connection::permission() and the connection-manager
//   permission switches (src/server/connection.rs)
// - auto-record incoming sessions: src/server/video_service.rs
// - hidden tray icon: src/tray.rs
// - remote config modification: canBeBlocked() in flutter/lib/common.dart
pub const FORBIDDEN_PERMISSIONS: [&str; 2] = [
    keys::OPTION_ENABLE_PRIVACY_MODE,
    keys::OPTION_ENABLE_BLOCK_INPUT,
];
pub const AUTO_RECORD_INCOMING_ALLOWED: bool = false;
pub const HIDE_TRAY_ALLOWED: bool = false;

pub fn is_forbidden_permission(enable_prefix_option: &str) -> bool {
    FORBIDDEN_PERMISSIONS.contains(&enable_prefix_option)
}

// Public key of the self-hosted hbbs (id_ed25519.pub), injected at build time:
// DPRO_RS_KEY=<key> cargo build ...
const RS_KEY: Option<&str> = option_env!("DPRO_RS_KEY");

// UI language for a fresh install (lang.rs code; "th" = Thai).
pub const DEFAULT_LANGUAGE: &str = "th";

// Company default permanent password, baked into the build (user decision 2026-12-16).
// Only the salted hash goes into the binary, never the password: set the GitHub secrets
// DPRO_PRESET_PASSWORD (= "00" + base64(sha256(password + salt))) and DPRO_PRESET_SALT with
// tools/set_preset_password.py. Upstream treats it as a preset ("hard") password: it works
// until someone sets a permanent password on the machine, which then replaces it.
const PRESET_PASSWORD: Option<&str> = option_env!("DPRO_PRESET_PASSWORD");
const PRESET_SALT: Option<&str> = option_env!("DPRO_PRESET_SALT");

fn preset_password() -> Option<(&'static str, &'static str)> {
    let storage = PRESET_PASSWORD.filter(|v| !v.is_empty())?;
    let salt = PRESET_SALT.filter(|v| !v.is_empty())?;
    Some((storage, salt))
}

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
    // Thai UI out of the box, whatever the Windows/Android language. A default only: the user
    // can still pick another language (or "Default" = follow the system) in Settings.
    config::DEFAULT_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_LANGUAGE.to_owned(), DEFAULT_LANGUAGE.to_owned());
    let mut overwrite = config::OVERWRITE_SETTINGS.write().unwrap();
    overwrite.insert(keys::OPTION_ALLOW_AUTO_UPDATE.to_owned(), "N".to_owned());
    // Pilot policy (see FORBIDDEN_PERMISSIONS above): lock the options too, so the settings
    // page shows them as fixed and cannot save them.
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
    if let Some((storage, salt)) = preset_password() {
        let mut hard = config::HARD_SETTINGS.write().unwrap();
        hard.insert("password".to_owned(), storage.to_owned());
        hard.insert("salt".to_owned(), salt.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_mode_and_block_input_are_forbidden() {
        assert!(is_forbidden_permission(keys::OPTION_ENABLE_PRIVACY_MODE));
        assert!(is_forbidden_permission(keys::OPTION_ENABLE_BLOCK_INPUT));
        assert!(!is_forbidden_permission(keys::OPTION_ENABLE_KEYBOARD));
        assert!(!AUTO_RECORD_INCOMING_ALLOWED);
        assert!(!HIDE_TRAY_ALLOWED);
    }

    #[test]
    fn apply_locks_the_forbidden_options() {
        apply();
        let overwrite = config::OVERWRITE_SETTINGS.read().unwrap();
        for key in [
            keys::OPTION_ENABLE_PRIVACY_MODE,
            keys::OPTION_ENABLE_BLOCK_INPUT,
            keys::OPTION_ALLOW_REMOTE_CONFIG_MODIFICATION,
            keys::OPTION_ALLOW_AUTO_RECORD_INCOMING,
        ] {
            assert_eq!(overwrite.get(key).map(String::as_str), Some("N"), "{key}");
        }
        drop(overwrite);
        assert_eq!(
            config::BUILTIN_SETTINGS
                .read()
                .unwrap()
                .get(keys::OPTION_HIDE_TRAY)
                .map(String::as_str),
            Some("N")
        );
    }

    #[test]
    fn preset_password_is_a_hash_not_a_password() {
        // Without the secrets the build has no preset password at all.
        if let Some((storage, salt)) = preset_password() {
            assert!(storage.starts_with("00"), "storage must be 00 + base64(sha256)");
            assert_eq!(storage.len(), 2 + 44, "sha256 in base64 is 44 characters");
            assert!(!salt.is_empty());
            apply();
            let hard = config::HARD_SETTINGS.read().unwrap();
            assert_eq!(hard.get("password").map(String::as_str), Some(storage));
            assert_eq!(hard.get("salt").map(String::as_str), Some(salt));
        }
    }

    #[test]
    fn default_language_is_thai() {
        apply();
        assert_eq!(
            config::DEFAULT_LOCAL_SETTINGS
                .read()
                .unwrap()
                .get(keys::OPTION_LANGUAGE)
                .map(String::as_str),
            Some("th")
        );
    }
}
