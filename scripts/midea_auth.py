#!/usr/bin/env python3
"""Midea Cloud login and LAN discovery helper (credentials read from stdin JSON)."""

import asyncio
import json
import sys

from msmart.cloud import SmartHomeCloud
from msmart.discover import Discover


async def do_login(email: str, password: str, region: str = "US") -> dict:
    # 1. Verify cloud credentials first for clear error reporting.
    cloud = SmartHomeCloud(region=region, account=email, password=password)
    await cloud.login()

    # 2. Discover LAN devices and authenticate V3 token/key via cloud.
    devices = await Discover.discover(
        timeout=6,
        region=region,
        account=email,
        password=password,
        auto_connect=True,
    )
    out = []
    for dev in devices:
        token = getattr(dev, "token", None)
        key = getattr(dev, "key", None)
        dev_id = getattr(dev, "id", None) or getattr(dev, "device_id", "")
        out.append({
            "name": getattr(dev, "name", None) or "Midea AC",
            "ip": str(getattr(dev, "ip", "") or ""),
            "port": int(getattr(dev, "port", 6444) or 6444),
            "device_id": str(dev_id or ""),
            "token": token.hex() if isinstance(token, (bytes, bytearray)) else str(token or ""),
            "key": key.hex() if isinstance(key, (bytes, bytearray)) else str(key or ""),
        })
    return {"ok": True, "devices": out}


def main() -> int:
    try:
        payload = json.loads(sys.stdin.read() or "{}")
        email = str(payload.get("email", "")).strip()
        password = str(payload.get("password", ""))
        region = str(payload.get("region", "US")).strip() or "US"
        if not email or not password:
            print(json.dumps({"ok": False, "error": "Ingresa correo y contraseña."}))
            return 1
        res = asyncio.run(asyncio.wait_for(do_login(email, password, region), timeout=25.0))
        print(json.dumps(res))
        return 0
    except Exception as exc:
        print(json.dumps({"ok": False, "error": str(exc)}))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
