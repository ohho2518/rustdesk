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
| dPRO version `0.1.0` | `flutter/pubspec.yaml` (`0.1.0+73`), `VERSION` in `dpro-build.yml`, `version` in `libs/portable/Cargo.toml` (installer exe) - CI job `version-check` fails if they differ | About page, Windows "Apps" list (`DisplayVersion`), exe file version, Android `versionName`, installer file names |
| Compatibility version `1.5.4` | `Cargo.toml` (`crate::VERSION`) - **do not change** except when merging a new upstream | Sent to peers and the server in the handshake; RustDesk enables features by comparing it (keyboard modes, clipboard, file transfer resume, multi-session). Lowering it would switch those off between dPRO clients |

Android `versionCode` (the `+73`) must never go down, or installed copies will not upgrade.

## Changes from upstream

| Change | Files |
|---|---|
| App name `dPRO-Remote` (internal: install folder, service, config path — installer forbids spaces; display name stays "dPRO Remote"); default ID/relay server `rd.dproiinotech.com`; upstream update checks off; **Pilot lockdown**: privacy mode, block input, remote config change, auto-record incoming forced off and tray icon always shown | `src/dpro_brand.rs` (new), hooks in `src/common.rs`, `src/lib.rs` |
| Product name / company in Windows metadata and bundle | `Cargo.toml`, `flutter/windows/runner/Runner.rc`, `libs/portable/Cargo.toml` (installer exe, added 2026-12-08) |
| UI texts say "dPRO Remote" (`DISPLAY_NAME`), not "RustDesk" or the hyphenated app name: `translate()` swaps every "RustDesk" in `src/lang/*` for it (upstream did this already, with the app name), the remote-window tab title, the 2FA issuer and the Windows output box caption (2026-12-08). Kept on purpose: "Powered by RustDesk" (`powered_by_me`, attribution), "RustDesk Server Pro" texts, window titles and printer name (they use the app name to find windows and the driver) | `src/dpro_brand.rs`, `src/lang.rs`, `flutter/lib/desktop/widgets/tabbar_widget.dart`, `src/auth_2fa.rs`, `src/platform/windows.rs` |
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
`dpro-remote-<version>-<arch>.apk` (arm64, armv7). Pushing a tag `dpro-v*` also puts them in a **draft**
release (job `release`, after all builds pass). This repo is public and the Pilot policy forbids public
distribution, so the draft is visible only to people with write access: **never publish it**. Hand the
files to customers privately (technician install, or a link shared per person). Optional secrets: `DPRO_RS_KEY`, and `ANDROID_SIGNING_KEY` / `ANDROID_ALIAS` /
`ANDROID_KEY_STORE_PASSWORD` / `ANDROID_KEY_PASSWORD` for a release keystore (otherwise the APKs
carry the debug signature). The Windows binaries are not code-signed, so SmartScreen warns on first run.

CI renames the Flutter build's `rustdesk.exe` to `dPRO-Remote.exe` before packing (since build #7,
2026-12-08). The packer extracts to `%LOCALAPPDATA%\<exe name>`, so the stock name would share
`%LOCALAPPDATA%\rustdesk` with a real RustDesk on the same PC and show as `rustdesk.exe` in Task
Manager. The installer keeps the name (`rename_exe_cmd` in `src/platform/windows.rs` renames to
`<APP_NAME>.exe` anyway).

### Android signing

Since 2026-12-08 the APKs are signed with the dPRO release key (secrets `ANDROID_*` set on this
repo). Certificate SHA-256:
`08:84:26:A7:B3:A2:A9:D4:8B:F7:E0:26:AE:FE:1B:7B:C0:B6:47:46:2D:C5:B6:E8:A6:C2:55:60:51:22:39:CC`
(subject `CN=dPRO Remote, O=dPRO ai Innotech`, RSA 4096, valid to 2056). The step "Keep only the
release-signed APK" prints the certificate and fails the job if the APK still has the debug one.
Check after download: `apksigner verify --print-certs <apk>` shows the same SHA-256.

The keystore and its password are kept only offline with dPRO (never in git, never in chat). Never
replace the key: Android installs an update only if it is signed by the same key, so a new key means
every customer must uninstall and reinstall. If the secrets are lost, set them again from that copy.

## Merging a new upstream release

Upstream is the `upstream` remote (`github.com/rustdesk/rustdesk`). Merge release tags only,
never upstream `master`.

1. **Read first.** `git fetch upstream --tags`, then read the release notes for the new tag,
   security fixes above all. Note any renamed option keys (see step 5).
2. **Merge on a trial branch**, never straight into `dpro`:

   ```bash
   git checkout -b merge-<tag> dpro
   git merge <tag>
   git submodule update --init libs/hbb_common   # take upstream's pinned commit as-is
   ```

3. **Resolve conflicts.** Keep our hooks thin and upstream's code around them. Likely spots:

   | File | What we keep |
   |---|---|
   | `src/common.rs` | the two `crate::dpro_brand::apply()` calls in `load_custom_client` / `read_custom_client` |
   | `src/lib.rs` | `mod dpro_brand;` |
   | `src/ui_interface.rs` | `get_version` returns `crate::dpro_brand::display_version()` |
   | `src/platform/windows.rs` | `display_version` in `install_me` and `update_me` (registry version) |
   | `Cargo.toml`, `flutter/windows/runner/Runner.rc` | dPRO product name / company (take upstream's `version`) |
   | `flutter/pubspec.yaml` | **our** `version:` line (dPRO version + build), upstream's dependencies |
   | Android `AndroidManifest.xml`, `res/values/strings.xml`, `mipmap-*`, `mipmap-anydpi-v26/*.xml` | dPRO labels and icons (regenerate icons with `d_Remote/tools/make_icons.py` if upstream changed the set) |
   | `.github/workflows/dpro-build.yml` | ours; compare with upstream `flutter-build.yml` for new toolchain versions |

   Never edit `libs/hbb_common` (shared submodule). Put client-only changes in `libs/base` or `src/`.
4. **Versions.** `Cargo.toml` `version` = the new upstream version (it is the peer-compatibility
   number, see "Version numbers"). Raise the dPRO version (PATCH or MINOR, d_Remote PROTOCOL-007
   §2.1) and the Android build number in `flutter/pubspec.yaml`, and `VERSION` in `dpro-build.yml`.
5. **Pilot lockdown still holds.** Check every key in `dpro_brand.rs` still exists in
   `libs/base/src/config/keys.rs` (upstream renames keys) and that privacy mode, block input,
   remote config change and auto-record are still forced off and the tray icon still shows.
   `validate_install_app_name` must stay enabled.
6. **Test before merging into `dpro`.** Run the CI build, install over the previous dPRO build on
   Windows and Android, remote control both ways, and connect the new build to a machine still on
   the previous build.
7. **Merge and record.** Merge the trial branch into `dpro`, update "Upstream base" at the top and
   add a row to the version log below.

## Version log

| dPRO version | Upstream base | dPRO commit | Date |
|---|---|---|---|
| 0.1.0 (+73) | RustDesk 1.5.4 (`244a2dc`) | HEAD of `dpro` (build #17 - Thai is the default UI language; build #16 `a6a7f226` run `49561260008` passed the install test P1-1 A-F on Windows 2026-12-16: About links to dproiinotech.com `347379de`, Gradle uses Google's Maven Central mirror `a6a7f226`; build #13 `8b208f50` - Pilot-forbidden features refused in code (P0-1); CI on Node 24 and Windows job fixed for the runner image without unzip `46b14949`; APKs signed with the dPRO release key `fc2a7f96`; UI texts say "dPRO Remote" `8c11cd3a`; exe packed as `dPRO-Remote.exe` `aa1f6b42`, installer metadata `98efb144`, version bump `009ea887`) | 2026-12-16 |
