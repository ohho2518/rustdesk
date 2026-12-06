// dPRO Remote branding (fork of RustDesk, AGPL-3.0).
// A signed custom.txt applied after this still overrides these values.
use base::config::keys;
use hbb_common::config;

pub const APP_NAME: &str = "dPRO Remote";
pub const RENDEZVOUS_SERVER: &str = "rd.dproiinotech.com";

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
    config::OVERWRITE_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_ALLOW_AUTO_UPDATE.to_owned(), "N".to_owned());
}
