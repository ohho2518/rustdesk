# dPRO Remote

dPRO Remote is a modified version of [RustDesk](https://github.com/rustdesk/rustdesk),
maintained by dPRO ai Innotech (Chanthaburi, Thailand). It is distributed under the
same license as RustDesk: **GNU AGPL-3.0** (see `LICENCE`). RustDesk is a trademark of
its owners; this fork is not affiliated with or endorsed by the RustDesk project.

- Upstream base: RustDesk `1.5.4` (`244a2dc`)
- Work branch: `dpro`

## Changes from upstream

| Change | Files |
|---|---|
| App name `dPRO Remote`; default ID/relay server `rd.dproiinotech.com`; upstream update checks off | `src/dpro_brand.rs` (new), hooks in `src/common.rs`, `src/lib.rs` |
| Product name / company in Windows metadata and bundle | `Cargo.toml`, `flutter/windows/runner/Runner.rc` |
| Icons replaced with dPRO logo | `res/*.png`, `res/*.ico`, `flutter/assets/icon.png`, `flutter/windows/runner/resources/app_icon.ico`, Android `mipmap-*` |

A signed `custom.txt` (upstream custom-client mechanism) is still applied after
`dpro_brand::apply()` and overrides these defaults.

## Build-time server key

Set the public key of the self-hosted hbbs (`id_ed25519.pub`) when building:

```bash
DPRO_RS_KEY="<key>" cargo build --release        # or set it in the CI environment
```

Without it the client uses `rd.dproiinotech.com` with no key pinned.

## Updating from upstream

```bash
git fetch upstream --tags
git merge <new-tag>      # conflicts should be limited to the files listed above
```
