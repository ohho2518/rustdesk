# dPRO Remote

dPRO Remote is a modified version of [RustDesk](https://github.com/rustdesk/rustdesk),
maintained by dPRO ai Innotech (Chanthaburi, Thailand). It is distributed under the
same license as RustDesk: **GNU AGPL-3.0** (see `LICENCE`). RustDesk is a trademark of
its owners; this fork is not affiliated with or endorsed by the RustDesk project.

- dPRO Remote version: **0.1.0** (pre-release) - source of truth `flutter/pubspec.yaml`
- Upstream base: RustDesk `1.5.4` (`244a2dc`)
- Work branch: `dpro`

## Version numbers

| Number | Where | Used for |
|---|---|---|
| dPRO version `0.1.0` | `flutter/pubspec.yaml` (`0.1.0+73`), `VERSION` in `dpro-build.yml` (CI job `version-check` fails if they differ) | About page, Windows "Apps" list (`DisplayVersion`), exe file version, Android `versionName`, installer file names |
| Compatibility version `1.5.4` | `Cargo.toml` (`crate::VERSION`) - **do not change** except when merging a new upstream | Sent to peers and the server in the handshake; RustDesk enables features by comparing it (keyboard modes, clipboard, file transfer resume, multi-session). Lowering it would switch those off between dPRO clients |

Android `versionCode` (the `+73`) must never go down, or installed copies will not upgrade.

## Changes from upstream

| Change | Files |
|---|---|
| App name `dPRO-Remote` (internal: install folder, service, config path — installer forbids spaces; display name stays "dPRO Remote"); default ID/relay server `rd.dproiinotech.com`; upstream update checks off; **Pilot lockdown**: privacy mode, block input, remote config change, auto-record incoming forced off and tray icon always shown | `src/dpro_brand.rs` (new), hooks in `src/common.rs`, `src/lib.rs` |
| Product name / company in Windows metadata and bundle | `Cargo.toml`, `flutter/windows/runner/Runner.rc` |
| Android app / accessibility-service labels | `flutter/android/app/src/main/AndroidManifest.xml`, `res/values/strings.xml` |
| dPRO version shown to people (see "Version numbers") | `src/dpro_brand.rs` (`display_version`), `get_version` in `src/ui_interface.rs`, registry version in `install_me` / `update_me` (`src/platform/windows.rs`), `flutter/pubspec.yaml` |
| Icons from `0_CORE/UI/Icon/dPRO-Remote-Icon-Pack` (2026-12-07); Android adaptive icon at 60% so the wordmark fits the round mask, background `#0B2901`; white arrows glyph for the notification icon (`ic_stat_logo`, was the RustDesk logo) and the themed/monochrome layer; `flutter/assets/icon.svg` fallback embeds the PNG | `res/*.png`, `res/*.ico`, `flutter/assets/icon.png`, `flutter/assets/icon.svg`, `flutter/windows/runner/resources/app_icon.ico`, Android `mipmap-*`, `mipmap-anydpi-v26/*.xml`, `values/ic_launcher_background.xml` |

A signed `custom.txt` (upstream custom-client mechanism) is still applied after
`dpro_brand::apply()` and overrides these defaults.

## Build-time server key

Set the public key of the self-hosted hbbs (`id_ed25519.pub`) when building:

```bash
DPRO_RS_KEY="<key>" cargo build --release        # or set it in the CI environment
```

Without it the client uses `rd.dproiinotech.com` with no key pinned.

## CI build

`.github/workflows/dpro-build.yml` (Actions -> "dPRO Remote build" -> Run workflow) builds
`dpro-remote-<version>-x86_64.exe` (`<version>` = dPRO version, e.g. `0.1.0`) (Windows installer/portable) and
`dpro-remote-<version>-<arch>.apk` (arm64, armv7). Pushing a tag `dpro-v*` also attaches them to
a release. Optional secrets: `DPRO_RS_KEY`, and `ANDROID_SIGNING_KEY` / `ANDROID_ALIAS` /
`ANDROID_KEY_STORE_PASSWORD` / `ANDROID_KEY_PASSWORD` for a release keystore (otherwise the APKs
carry the debug signature). The Windows binaries are not code-signed, so SmartScreen warns on first run.

The packaged file stays `rustdesk.exe`; on install the app renames itself to `dPRO-Remote.exe`
(`rename_exe_cmd` in `src/platform/windows.rs`).

## Updating from upstream

```bash
git fetch upstream --tags
git merge <new-tag>      # conflicts should be limited to the files listed above
```
