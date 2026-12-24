# Session Memory

- Project: `openmidea` under `/home/rodrigo/projects/openmidea`.
- Goal: Matte tactile Rust GTK3/Cairo taskbar widget + GNOME Shell 51 top-bar extension for local LAN control of Midea AC (`Luchinas`, `192.168.68.54:6444`).
- Auth: V3 `token`/`key` (`big` UDPID) stored in `~/.config/midea/device.json` (`chmod 600`).
- Transport: `scripts/midea_bridge.py` invoked by Rust worker thread using `~/.venvs/midea/bin/python3` (Group 1/2/5 telemetry + `vertical_swing_angle` enabled).
- Linux parity: Synced with Android source of truth (`Matte`/Grafito + Alabastro + sage `#5d9c92`, `ES/EN` toggle, `MSAG-12CFN1CA` power profile, `power_telemetry.rs`, `history_model.rs` schema v2, `scenes.rs`, live compressor readout).
- Extension: `gnome-extension/openmidea-tray@rodrigo` (GNOME 51 top-bar indicator + click-to-toggle).
- Android APK: `com.openmidea.app` built via CI (`.github/workflows/build-android.yml`) using `cargo-ndk` (`arm64-v8a`) + minimal Kotlin/Gradle wrapper (`android-wrapper/`, `versionCode = 16777473`).
- Android signing: shared release keystore via GitHub Secrets (`OPENMIDEA_KEYSTORE_B64`, `OPENMIDEA_KEYSTORE_PASS`) for in-place `adb install -r` updates.
- Google Drive sync: Android uses Google Play Services `AuthorizationClient` (`drive.appdata`); Linux uses OAuth Desktop loopback (`src/gdrive.rs`, `src/gdrive_oauth.rs`, `src/ui_gdrive.rs`, `src/history_io.rs`) sharing the same `openmidea-backup.json` (`~/.config/openmidea/gdrive.json`).
- Public docs: GitHub Pages (`gh-pages`) live at `https://netssv.github.io/openmidea/` (`privacy.html`, `terms.html`, `logo.png`).
