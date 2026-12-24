#!/usr/bin/env python3
"""Local LAN JSON bridge for Midea V3 air conditioners via msmart-ng."""

import asyncio
import json
import sys
import time
from pathlib import Path

from msmart.device import AirConditioner as AC

CFG_PATH = Path.home() / ".config" / "midea" / "device.json"

MODE_MAP = {"auto": AC.OperationalMode.AUTO, "cool": AC.OperationalMode.COOL, "dry": AC.OperationalMode.DRY, "fan": AC.OperationalMode.FAN_ONLY, "fan_only": AC.OperationalMode.FAN_ONLY}
MODE_NAMES = {1: "auto", 2: "cool", 3: "dry", 5: "fan"}
FAN_MAP = {"silent": AC.FanSpeed.SILENT, "low": AC.FanSpeed.LOW, "medium": AC.FanSpeed.MEDIUM, "high": AC.FanSpeed.HIGH, "max": AC.FanSpeed.MAX, "auto": AC.FanSpeed.AUTO}
FAN_NAMES = {20: "silent", 40: "low", 60: "medium", 80: "high", 100: "max", 102: "auto"}
SWING_MAP = {"off": AC.SwingMode.OFF, "horizontal": AC.SwingMode.HORIZONTAL, "vertical": AC.SwingMode.VERTICAL, "both": AC.SwingMode.BOTH}
SWING_NAMES = {0: "off", 3: "horizontal", 12: "vertical", 15: "both"}
GEAR_MAP = {"100": AC.RateSelect.OFF, "off": AC.RateSelect.OFF, "75": AC.RateSelect.GEAR_75, "50": AC.RateSelect.GEAR_50}


def parse_bool(val: str) -> bool:
    return val.strip().lower() in ("1", "true", "yes", "on")


def _opt_int(val):
    if val is None:
        return None
    try:
        return int(val)
    except (TypeError, ValueError):
        return None


def _opt_float(val):
    if val is None:
        return None
    try:
        return float(val)
    except (TypeError, ValueError):
        return None


def serialize_state(dev: AC, cfg: dict, sync_ms: int) -> dict:
    mode_val = int(dev.operational_mode) if dev.operational_mode is not None else 2
    fan_val = int(dev.fan_speed) if dev.fan_speed is not None else 102
    swing_val = int(dev.swing_mode) if dev.swing_mode is not None else 0
    v_angle = _opt_int(getattr(dev, "vertical_swing_angle", 0)) or 0
    return {
        "online": bool(dev.online),
        "ip": cfg["ip"],
        "port": int(cfg.get("port", 6444)),
        "device_id": str(cfg.get("id", "")),
        "udpid_endian": str(cfg.get("udpid_endian", "big")),
        "sync_ms": sync_ms,
        "min_temp": float(getattr(dev, "min_target_temperature", 16.0) or 16.0),
        "max_temp": float(getattr(dev, "max_target_temperature", 30.0) or 30.0),
        "freeze_protection": bool(getattr(dev, "freeze_protection", False)),
        "power": bool(dev.power_state),
        "target_temperature": float(dev.target_temperature),
        "indoor_temperature": dev.indoor_temperature,
        "outdoor_temperature": dev.outdoor_temperature,
        "mode": MODE_NAMES.get(mode_val, "cool"),
        "fan_speed": FAN_NAMES.get(fan_val, "auto"),
        "swing_mode": SWING_NAMES.get(swing_val, "off"),
        "vertical_swing_angle": v_angle,
        "eco": bool(getattr(dev, "eco", False)),
        "rate_select": int(getattr(dev, "rate_select", 100) or 100),
        "turbo": bool(getattr(dev, "turbo", False)),
        "breeze_away": bool(getattr(dev, "breeze_away", False)),
        "purifier": bool(getattr(dev, "purifier", False)),
        "display_on": bool(getattr(dev, "display_on", False)),
        "sound": bool(getattr(dev, "sound", False)),
        "error_code": int(getattr(dev, "error_code", 0) or 0),
        "error": None,
        "compressor_freq_hz": _opt_int(getattr(dev, "compressor_frequency", None)),
        "compressor_current_a": _opt_int(getattr(dev, "compressor_current", None)),
        "compressor_voltage_v": _opt_int(getattr(dev, "compressor_voltage", None)),
        "indoor_coil_temp": _opt_float(getattr(dev, "indoor_coil_temperature", None)),
        "outdoor_coil_temp": _opt_float(getattr(dev, "outdoor_coil_temperature", None)),
        "discharge_temp": _opt_int(getattr(dev, "discharge_pipe_temperature", None)),
        "indoor_fan_rpm": _opt_int(getattr(dev, "indoor_fan_speed", None)),
        "outdoor_fan_rpm": _opt_int(getattr(dev, "outdoor_fan_speed", None)),
    }


def apply_pair(dev: AC, key: str, val: str) -> bool:
    if key == "power":
        dev.power_state = parse_bool(val)
    elif key == "target_temperature":
        temp = float(val)
        dev.target_temperature = max(16.0, min(30.0, round(temp * 2.0) / 2.0))
    elif key == "mode" and val.lower() in MODE_MAP:
        dev.operational_mode = MODE_MAP[val.lower()]
    elif key == "fan_speed" and val.lower() in FAN_MAP:
        dev.fan_speed = FAN_MAP[val.lower()]
    elif key == "swing_mode" and val.lower() in SWING_MAP:
        dev.swing_mode = SWING_MAP[val.lower()]
    elif key == "vertical_swing_angle":
        raw = int(val)
        dev.vertical_swing_angle = AC.SwingAngle(raw)
    elif key == "eco":
        dev.eco = parse_bool(val)
    elif key == "rate_select" and val.lower() in GEAR_MAP:
        dev.rate_select = GEAR_MAP[val.lower()]
    elif key == "turbo":
        dev.turbo = parse_bool(val)
    elif key == "breeze_away":
        dev.breeze_away = parse_bool(val)
    elif key == "purifier":
        dev.purifier = parse_bool(val)
    elif key == "sound":
        dev.sound = parse_bool(val)
    else:
        return False
    return True


def _make_dev(cfg: dict) -> AC:
    dev = AC(ip=cfg["ip"], port=int(cfg.get("port", 6444)), device_id=int(cfg["id"]))
    for flag in ("enable_group1_data_requests", "enable_group2_data_requests", "enable_group5_data_requests"):
        if hasattr(dev, flag):
            setattr(dev, flag, True)
    return dev


async def run(args: list[str]) -> dict:
    t0 = time.monotonic()
    cfg = json.loads(CFG_PATH.read_text(encoding="utf-8"))
    dev = _make_dev(cfg)
    try:
        await dev.authenticate(cfg["token"], cfg["key"])
        await dev.refresh()
    except Exception:
        from midea_discover_ip import rediscover_and_save
        new_ip = await rediscover_and_save(cfg, timeout=3.0)
        if not new_ip:
            raise
        dev = _make_dev(cfg)
        await dev.authenticate(cfg["token"], cfg["key"])
        await dev.refresh()

    if args and args[0] == "set":
        display_req: bool | None = None
        toggle_display_now = False
        changed_state = False
        for item in args[1:]:
            if "=" not in item:
                continue
            k, v = (part.strip() for part in item.split("=", 1))
            if k == "display_on":
                display_req = parse_bool(v)
            elif k == "toggle_display":
                toggle_display_now = True
            elif apply_pair(dev, k, v):
                changed_state = True
        if changed_state:
            await dev.apply()
            await dev.refresh()
        if toggle_display_now or (
            display_req is not None and display_req != bool(dev.display_on)
        ):
            await dev.toggle_display()

    sync_ms = int((time.monotonic() - t0) * 1000)
    return serialize_state(dev, cfg, sync_ms)


def main() -> int:
    try:
        state = asyncio.run(asyncio.wait_for(run(sys.argv[1:]), timeout=15.0))
        print(json.dumps(state))
        return 0
    except Exception as exc:
        print(json.dumps({"online": False, "error": str(exc)}))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
