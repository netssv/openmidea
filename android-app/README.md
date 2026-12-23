# OpenMidea APK (Rust)

App Android en **Rust puro** (`egui` / `eframe` + `android-activity`) con interfaz táctil mate de **5 pestañas**:

- **Control:** Hero de temperatura (`−0.5° / +0.5°`), lectura interior/exterior, consumo estimado (`~W · fase`), Modo, Ventilador (se deshabilita cuando `TURBO` está activo) y Oscilación.
- **Opciones:** Límite `GEAR` (`50% / 75% / 100%`), `ECO`, `Turbo`, `Breeze Away`, `Purificador`, `Pantalla LED` y `Sonido`.
- **Escenas:** Presets de 1 toque (`Dormir 25°`, `Confort 23°`, `Turbo 18°`, `Apagar todo`) y temporizador de apagado con cuenta regresiva.
- **Estado:** Diagnóstico (`DEMO` / `LAN` / `OFF`), IP/puerto, latencia, temperaturas, potencia actual, tiempo encendido y código de error.
- **Historial:** Resumen (`Hoy`, `Mes`, `Pico hoy`, `Proy. 30d`), gráfico de barras de 7 días en `egui::Painter` y detalle diario.
- **Ajustes (`⚙`):** Tema oscuro/claro, tarifa `$/kWh`, calibración de consumo (`BTU`, `SEER 22`, `min/nom/max`, `standby`, factor y suavizado) y credenciales LAN Midea V3 (`IP`, `Puerto`, `Device ID`, `Token`, `Key`).

## Cómo compilar la APK

1. **GitHub Actions (recomendado):** haz push a GitHub o ejecuta el workflow manual **Build Android APK** en `.github/workflows/build-android.yml`. Descarga el artefacto `openmidea-apk`.
2. **Localmente:** instala `rustup target add aarch64-linux-android`, Android SDK/NDK r26 y `cargo-apk`, luego ejecuta:
   ```bash
   cd android-app
   cargo apk build --release
   ```
3. **Instalar con `adb`:**
   ```bash
   adb install -r android-app/target/release/apk/openmidea-apk.apk
   ```

> **Nota sobre protocolo LAN:** incluye cliente Midea V3 (`8370`) en Rust puro (`midea_crypto.rs`, `midea_packet.rs`, `midea_lan.rs`) más **Modo Demo** activo por defecto para probar la UI sin conexión.
