# Session Memory

- Project: `openmidea` under `/home/rodrigo/projects/openmidea`.
- Goal: Matte tactile Rust GTK3/Cairo taskbar widget + GNOME Shell 51 top-bar extension for local LAN control of Midea AC (`Luchinas`, `192.168.68.54:6444`).
- Auth: V3 `token`/`key` (`big` UDPID) stored in `~/.config/midea/device.json` (`chmod 600`).
- Transport: `scripts/midea_bridge.py` invoked by Rust worker thread using `~/.venvs/midea/bin/python3`.
- Extension: `gnome-extension/openmidea-tray@rodrigo` (GNOME 51 top-bar indicator + click-to-toggle).
- Note: GNOME Shell Wayland loads newly installed user extensions on next login.
- Android APK: `com.openmidea.app` built via CI (`.github/workflows/build-android.yml`) using `cargo-ndk` (`arm64-v8a`) + minimal Kotlin/Gradle wrapper (`android-wrapper/`, `versionCode = 16777473`).
- Android signing: shared release keystore via GitHub Secrets (`OPENMIDEA_KEYSTORE_B64`, `OPENMIDEA_KEYSTORE_PASS`) for in-place `adb install -r` updates.
- Google Drive sync: native 1-tap popup via Google Play Services `AuthorizationClient` (`drive.appdata`), file-based IPC (`gdrive_cmd.txt` <-> `gdrive_auth.json`), verified working on `RFCT915Y4KB` (commit `6048d25`, run `51425470406`).
- Public docs: GitHub Pages (`gh-pages`) live at `https://netssv.github.io/openmidea/` (`privacy.html`, `terms.html`, `logo.png`).
