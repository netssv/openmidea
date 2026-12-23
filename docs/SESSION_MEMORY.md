# Session Memory

- Project: `openmidea` under `/home/rodrigo/projects/openmidea`.
- Goal: Matte tactile Rust GTK3/Cairo taskbar widget + GNOME Shell 51 top-bar extension for local LAN control of Midea AC (`Luchinas`, `192.168.68.54:6444`).
- Auth: V3 `token`/`key` (`big` UDPID) stored in `~/.config/midea/device.json` (`chmod 600`).
- Transport: `scripts/midea_bridge.py` invoked by Rust worker thread using `~/.venvs/midea/bin/python3`.
- Extension: `gnome-extension/openmidea-tray@rodrigo` (GNOME 51 top-bar indicator + click-to-toggle).
- Note: GNOME Shell Wayland loads newly installed user extensions on next login.
