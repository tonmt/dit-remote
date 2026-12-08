# DIT Remote

DIT Remote is DIT's remote-support tool, a fork of [RustDesk](https://github.com/rustdesk/rustdesk)
(AGPL-3.0). The source of every build we hand out is this repository.

What differs from upstream:

- `src/dit/mod.rs` — app name `DITRemote` (shown as "DIT Remote"), our own ID/relay server
  `remote.ddcgroups.la` locked in (WebSocket over Cloudflare; the office line is CGNAT), and Lao
  as the default UI language.
- `src/lang/lo.rs` — Lao translation (833 strings). Needs review by a native Lao speaker.
- `.github/workflows/dit-windows.yml` — Windows x64 build (unsigned). Run it from the Actions tab,
  or push a tag `dit-v*` to publish a pre-release.

Server: `infra/dit-remote` in the DDC CODE repo (hbbs/hbbr 1.1.16 on SV3).
