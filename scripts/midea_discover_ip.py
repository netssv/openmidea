#!/usr/bin/env python3
"""LAN-only Midea DHCP IP rediscovery helper (no cloud credentials needed)."""

import asyncio
import json
import os
import sys
from pathlib import Path

from msmart.discover import Discover

CFG_PATH = Path.home() / ".config" / "midea" / "device.json"


async def find_ip_for_id(device_id: str, timeout: float = 3.0) -> str | None:
    target = str(device_id or "").strip()
    if not target:
        return None
    devices = await Discover.discover(timeout=timeout, auto_connect=False)
    for dev in devices:
        dev_id = str(getattr(dev, "id", None) or getattr(dev, "device_id", "") or "")
        ip = str(getattr(dev, "ip", "") or "").strip()
        if dev_id == target and ip:
            return ip
    return None


def update_device_ip(cfg: dict, new_ip: str) -> None:
    if not new_ip or not all(str(cfg.get(k, "")).strip() for k in ("id", "token", "key")):
        return
    cfg["ip"] = new_ip
    tmp = CFG_PATH.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")
    os.chmod(tmp, 0o600)
    tmp.replace(CFG_PATH)
    os.chmod(CFG_PATH, 0o600)


async def rediscover_and_save(cfg: dict, timeout: float = 3.0) -> str | None:
    new_ip = await find_ip_for_id(str(cfg.get("id", "")), timeout=timeout)
    if new_ip and new_ip != str(cfg.get("ip", "")).strip():
        update_device_ip(cfg, new_ip)
        return new_ip
    return None


def main() -> int:
    try:
        cfg = json.loads(CFG_PATH.read_text(encoding="utf-8"))
        ip = asyncio.run(asyncio.wait_for(rediscover_and_save(cfg, timeout=4.0), timeout=8.0))
        print(json.dumps({"ok": bool(ip or cfg.get("ip")), "ip": ip or cfg.get("ip", ""), "updated": bool(ip)}))
        return 0
    except Exception as exc:
        print(json.dumps({"ok": False, "error": str(exc)}))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
