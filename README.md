# openmidea

Matte tactile Rust taskbar widget (GTK3/Cairo + GNOME Shell 51 tray extension) for local LAN control of a Midea V3 air conditioner.

## Features

- Local encrypted LAN control via `~/.config/midea/device.json` and `scripts/midea_bridge.py` (`~/.venvs/midea/bin/python3`).
- Matte Dark Graphite and Warm Paper / Alabaster themes switchable live from the `⚙` header button.
- Live temperature readout, target temperature slider (16–30 °C), mode, fan speed, swing, and extra pills (`ECO`, `TURBO`, `BRISA`, `PURIF.`, `DISPLAY`, `SONIDO`).
- GNOME Shell 51 top-bar indicator (`openmidea-tray@rodrigo`) reading atomic state from `$XDG_RUNTIME_DIR/openmidea-state.json`.
- `systemd --user` service (`openmidea.service`) with PID/signal toggle support (`--toggle`, `--settings`, `--render-preview`).

## Build & Verify

```bash
cargo build --release
python3 scripts/validate-architecture.py
```

## Runtime Files

- Device credentials: `~/.config/midea/device.json` (`chmod 600`)
- Widget config: `~/.config/openmidea/config.json`
- Runtime state for taskbar icon: `$XDG_RUNTIME_DIR/openmidea-state.json`
