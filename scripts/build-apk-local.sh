#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_DIR="$ROOT_DIR/android-app"

if [[ -z "${ANDROID_HOME:-}" ]]; then
  if [[ -d "$HOME/Android/Sdk" ]]; then
    ANDROID_HOME="$HOME/Android/Sdk"
  elif [[ -d "$HOME/Android/sdk" ]]; then
    ANDROID_HOME="$HOME/Android/sdk"
  else
    ANDROID_HOME="$HOME/Android/sdk"
  fi
fi
export ANDROID_HOME
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export NDK_VERSION="26.3.11579264"
export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/$NDK_VERSION"

if [[ -d /usr/lib/jvm/java-17-openjdk ]]; then
  export JAVA_HOME="/usr/lib/jvm/java-17-openjdk"
  export PATH="$JAVA_HOME/bin:$PATH"
fi

echo "==> [1/4] Verificando rustup y target aarch64-linux-android..."
if ! command -v rustup >/dev/null 2>&1; then
  if [[ -x "$HOME/.cargo/bin/rustup" ]]; then
    export PATH="$HOME/.cargo/bin:$PATH"
  else
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --no-modify-path
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
fi
rustup target add aarch64-linux-android

echo "==> [2/4] Verificando cargo-apk..."
if ! command -v cargo-apk >/dev/null 2>&1; then
  cargo install cargo-apk --locked
fi

echo "==> [3/4] Verificando Android SDK & NDK en $ANDROID_HOME..."
CMDLINE_DIR="$ANDROID_HOME/cmdline-tools/latest"
if [[ ! -x "$CMDLINE_DIR/bin/sdkmanager" ]]; then
  mkdir -p "$ANDROID_HOME/cmdline-tools"
  TMP_ZIP="$(mktemp --suffix=.zip)"
  TMP_EXT="$(mktemp -d)"
  curl -fSL -o "$TMP_ZIP" \
    "https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip"
  unzip -q "$TMP_ZIP" -d "$TMP_EXT"
  rm -rf "$CMDLINE_DIR"
  mv "$TMP_EXT/cmdline-tools" "$CMDLINE_DIR"
  rm -rf "$TMP_ZIP" "$TMP_EXT"
fi
export PATH="$CMDLINE_DIR/bin:$ANDROID_HOME/platform-tools:$PATH"

yes | sdkmanager --licenses >/dev/null
sdkmanager "platform-tools" "platforms;android-34" "build-tools;34.0.0" "ndk;$NDK_VERSION"

echo "==> [4/4] Compilando APK (release)..."
cd "$APP_DIR"
cargo apk build --release

APK_PATH="$(find "$APP_DIR/target/release/apk" -name '*.apk' | head -n 1)"
KEYSTORE="${OPENMIDEA_KEYSTORE:-$HOME/.config/openmidea/release.keystore}"
KEY_ALIAS="${OPENMIDEA_KEY_ALIAS:-openmidea}"
BUILD_TOOLS="$ANDROID_HOME/build-tools/34.0.0"

if [[ -f "$KEYSTORE" && -n "${OPENMIDEA_KEYSTORE_PASS:-}" && -x "$BUILD_TOOLS/apksigner" ]]; then
  echo "==> Firmando APK con keystore compartido ($KEYSTORE)..."
  ALIGNED_APK="${APK_PATH%.apk}-aligned.apk"
  "$BUILD_TOOLS/zipalign" -p -f 4 "$APK_PATH" "$ALIGNED_APK"
  "$BUILD_TOOLS/apksigner" sign \
    --ks "$KEYSTORE" \
    --ks-key-alias "$KEY_ALIAS" \
    --ks-pass "env:OPENMIDEA_KEYSTORE_PASS" \
    --out "$APK_PATH" \
    "$ALIGNED_APK"
  rm -f "$ALIGNED_APK"
fi

echo ""
echo "[OK] APK lista: $APK_PATH"
echo "Para instalar por ADB:"
echo "  adb install -r \"$APK_PATH\""
