---
name: openmidea-apk-sync
description: >-
  Ensures openmidea feature and fix changes are mirrored to android-app/ and
  rebuilt into the signed Android APK via GitHub Actions. Use after modifying
  Linux widget logic, LAN discovery, power estimation, sync, or UI behavior
  so Android stays in parity with Linux.
---

# openmidea APK Parity & Rebuild Workflow

`.github/workflows/build-android.yml` only triggers on pushes touching:
- `android-app/**`
- `android-wrapper/**`
- `.github/workflows/build-android.yml`

Changes limited to `src/` or `scripts/` will **not** rebuild the APK.

## Steps

1. **Port applicable changes to `android-app/`**
   - Check parity across models, LAN (`android-app/src/midea_lan.rs`,
     `midea_discover.rs`), power estimation, history/Drive sync, config, and UI.
   - Keep every `.rs`, `.py`, and `.md` file at `<= 200` lines.

2. **Validate both Linux and Android sources**
   ```bash
   python3 scripts/validate-architecture.py
   cargo build --release
   cargo check --manifest-path android-app/Cargo.toml
   ```

3. **Trigger APK build**
   - Commit and push changes (including `android-app/**`) to `main` so
     `Build Android APK` runs automatically, **or** trigger manually with
     `gh workflow run build-android.yml`.
   - When shipping a new installable APK, bump `versionCode` in
     `android-wrapper/app/build.gradle.kts` if needed.

4. **Verify artifact**
   - Check run status with `gh run list --workflow=build-android.yml --limit 3`.
   - Download/install with `adb install -r` when a device is attached.
