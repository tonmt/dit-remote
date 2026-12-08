//! DIT Remote branding — a fork of RustDesk (AGPL-3.0) run by DIT, Laos.
//!
//! Applied at start-up before any config path is used, the same way a signed `custom.txt`
//! would, but compiled in: app name, our own ID/relay server, and Lao as the default UI language.
//! Source of this fork: https://github.com/tonmt/dit-remote

use hbb_common::config;

/// Internal app name: used for the Windows service, install folder, registry keys, config dir and
/// the `ditremote://` URL scheme, so it must stay free of spaces.
pub const APP_NAME: &str = "DITRemote";
/// Name shown to people.
pub const DISPLAY_NAME: &str = "DIT Remote";

/// The office line is CGNAT, so the server is reached only over WebSocket through Cloudflare:
/// wss://remote.ddcgroups.la/ws/id (hbbs) and /ws/relay (hbbr). `api-server` must start with
/// https for the client to pick wss over ws (hbb_common::websocket::check_ws).
const SERVER: &str = "remote.ddcgroups.la";
const API_SERVER: &str = "https://remote.ddcgroups.la";
/// hbbs public key (SV3 ~/dit-remote/data/id_ed25519.pub). Changing the server key = rebuild.
const SERVER_KEY: &str = "oeTpMkpi0Zj1hZWeubeRh8k17QsSkh8hJtMIGUMi6ao=";

pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();
    *config::PROD_RENDEZVOUS_SERVER.write().unwrap() = SERVER.to_owned();

    // Locked: people cannot point DIT Remote at another server.
    let mut o = config::OVERWRITE_SETTINGS.write().unwrap();
    o.insert("custom-rendezvous-server".to_owned(), SERVER.to_owned());
    o.insert("relay-server".to_owned(), SERVER.to_owned());
    o.insert("api-server".to_owned(), API_SERVER.to_owned());
    o.insert("key".to_owned(), SERVER_KEY.to_owned());
    drop(o);

    // WebSocket on by default (the only way in from outside the office: CGNAT line, Cloudflare
    // tunnel). Not locked, so machines on the office LAN / Tailscale can turn it off and use
    // native TCP/UDP to SV3 directly.
    config::DEFAULT_SETTINGS
        .write()
        .unwrap()
        .insert("allow-websocket".to_owned(), "Y".to_owned());

    // Defaults people may still change.
    config::DEFAULT_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert("lang".to_owned(), "lo".to_owned());
}
