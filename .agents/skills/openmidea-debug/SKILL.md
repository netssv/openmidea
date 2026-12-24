---
name: openmidea-debug
description: >-
  Diagnoses openmidea Midea V3 AC LAN sync failures, DHCP IP changes,
  msmart-ng credential bugs, and safe widget restarts without printing secrets.
  Use when the AC is on but not syncing, Por Midea login writes empty
  credentials, or restarting the Linux desktop widget.
---

# openmidea LAN Sync & Auth Runbook

## 1. Check `device.json` without printing secrets

Inspect `~/.config/midea/device.json` (and `.bak` if present) printing only
`ip`, `port`, and boolean/length for `id`, `token`, and `key`. If any of
`ip`/`id`/`token`/`key` is empty, do not test the bridge until restored or
re-authenticated.

## 2. Check DHCP IP drift and port 6444

1. Test TCP port `6444` on the configured IP and on candidates from `ip neigh`.
2. If another LAN IP answers `:6444`, test credentials in memory with
   `~/.venvs/midea/bin/python3` and `msmart.device.AirConditioner` before
   updating `~/.config/midea/device.json` atomically (`chmod 600`).

## 3. `msmart-ng` login invariants (`scripts/midea_auth.py`)

- Always call `Discover.discover(..., auto_connect=True)` so `_authenticate_device`
  fetches V3 `token` and `key` from Midea Cloud (`auto_connect=False` skips it).
- Read `getattr(dev, "id", None) or getattr(dev, "device_id", "")` (`Device`
  exposes `id`, not `device_id`).
- Install changes to `~/.local/share/openmidea/midea_auth.py` (`chmod 755`).

## 4. Validate and restart safely

```bash
python3 scripts/validate-architecture.py && cargo build --release
install -m 755 target/release/openmidea ~/.local/bin/openmidea
pkill -x openmidea || true
setsid -f env GDK_BACKEND=x11 ~/.local/bin/openmidea >/tmp/openmidea.log 2>&1 </dev/null
~/.venvs/midea/bin/python3 ~/.local/share/openmidea/midea_bridge.py status | \
  python3 -c 'import json,sys; d=json.load(sys.stdin); print({k:d.get(k) for k in ("online","ip","power","mode","target_temperature","indoor_temperature","sync_ms")})'
```
