#!/usr/bin/env python3
"""Automated screenshots of an ALIS world through the real mc.rs server and client.

Starts the standalone mc.rs server on WORLD (created with the ALIS pack and preset if new),
starts the mc.rs client off-screen with its control socket, then for every spot: switch to
spectator, teleport, find the ground with `block` queries, settle and capture.

  python3 tools/capture/shoot.py WORLD SEED OUTDIR name:x,z[:yaw[:pitch[:height]]] ...

`height` is metres above ground (default 1.6, eye level). Needs the client built with
`--features control` and the server binary `mcrs` (see docs/MCRS_NATIVE.md).
"""
import json
import os
import shutil
import socket
import subprocess
import sys
import time

ALIS = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MCRS = os.path.join(ALIS, "vendor", "mcrs")
BIN = os.path.join(MCRS, "target", "debug")
NAME = "Alis"


def offline_ops(folder):
    import hashlib
    import uuid
    h = bytearray(hashlib.md5(("OfflinePlayer:" + NAME).encode()).digest())
    h[6] = (h[6] & 0x0F) | 0x30
    h[8] = (h[8] & 0x3F) | 0x80
    with open(os.path.join(folder, "ops.json"), "w") as f:
        json.dump([{"uuid": str(uuid.UUID(bytes=bytes(h))), "name": NAME, "level": 4,
                    "bypassesPlayerLimit": False}], f)


class Control:
    def __init__(self, path):
        for _ in range(600):
            try:
                self.sock = socket.socket(socket.AF_UNIX)
                self.sock.connect(path)
                break
            except OSError:
                time.sleep(0.5)
        else:
            raise SystemExit("the client control socket never opened")
        self.buf = b""

    def ask(self, line):
        self.sock.sendall((line + "\n").encode())
        while b"\n" not in self.buf:
            chunk = self.sock.recv(65536)
            if not chunk:
                raise SystemExit("the client closed the control socket")
            self.buf += chunk
        reply, self.buf = self.buf.split(b"\n", 1)
        return json.loads(reply)


def main():
    world, seed, out = sys.argv[1], sys.argv[2], sys.argv[3]
    spots = []
    for arg in sys.argv[4:]:
        name, rest = arg.split(":", 1)
        parts = rest.split(":")
        x, z = (float(v) for v in parts[0].split(","))
        yaw = float(parts[1]) if len(parts) > 1 else 0.0
        pitch = float(parts[2]) if len(parts) > 2 else 10.0
        height = float(parts[3]) if len(parts) > 3 else 1.6
        spots.append((name, x, z, yaw, pitch, height))
    os.makedirs(out, exist_ok=True)
    run = "/tmp/alis-capture"
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(os.path.join(run, "shots"))
    offline_ops(run)
    env = dict(os.environ, BEVY_ASSET_ROOT=MCRS, MCRS_WORKSPACE_ROOT=MCRS, MCRS_LOCAL_PACKS="alis",
               MCRS_WORLD_PRESET="alis:alis", MCRS_WORLD_SEED=seed, MCRS_ONLINE_MODE="off",
               MCRS_DEFAULT_GAMEMODE="creative", MCRS_COMPUTE_THREADS="3")
    server = subprocess.Popen([os.path.join(BIN, "mcrs"), world], cwd=run, env=env,
                              stdout=open(os.path.join(run, "server.log"), "w"), stderr=subprocess.STDOUT)
    time.sleep(15)
    sock = os.path.join(run, "control.sock")
    cenv = dict(env, MCRS_SERVER="127.0.0.1:25565", MCRS_USERNAME=NAME, MCRS_OFFSCREEN="1280x720",
                MCRS_VIEW=os.environ.get("MCRS_VIEW", "8"), MCRS_SCREENSHOT_DIR=os.path.join(run, "shots"),
                MCRS_ASYNC="4", MCRS_GAME_DIR=run)
    client = subprocess.Popen([os.path.join(BIN, "mcrs_minecraft_client"), "--control", sock], cwd=run, env=cenv,
                              stdout=open(os.path.join(run, "client.log"), "w"), stderr=subprocess.STDOUT)
    try:
        ctl = Control(sock)
        for _ in range(240):
            if ctl.ask("ready").get("ready"):
                break
            time.sleep(1)
        for _ in range(240):  # the own player must be in the world before commands apply
            if "player" in ctl.ask("player"):
                break
            time.sleep(1)
        print("player", ctl.ask("player"))
        ctl.ask("command gamemode spectator")
        for name, x, z, yaw, pitch, height in spots:
            ctl.ask(f"command tp @s {x} 140 {z}")
            time.sleep(12)  # columns generate and stream in
            ground = None
            for y in range(140, 40, -1):
                for _ in range(40):  # the column may still be streaming in
                    reply = ctl.ask(f"block {int(x)} {y} {int(z)}")
                    if "not loaded" not in json.dumps(reply):
                        break
                    time.sleep(1)
                block = json.dumps(reply)
                if y == 140 and os.environ.get("SHOOT_DEBUG"):
                    print("probe", block)
                canopy = any(k in block for k in ("leaves", "_log", "vine", "mushroom_block", "_wood"))
                if (not canopy and "minecraft:air" not in block and "unavailable" not in block.lower()
                        and '"block"' in block):
                    ground = y
                    break
            eye = (ground if ground is not None else 70) + 1 + height
            ctl.ask(f"command tp @s {x} {eye} {z} {yaw} {pitch}")
            time.sleep(10)
            before = set(os.listdir(os.path.join(run, "shots")))
            open(os.path.join(run, "shots", "capture"), "w").close()
            for _ in range(60):
                new = [f for f in os.listdir(os.path.join(run, "shots")) if f.endswith(".png") and f not in before]
                if new:
                    time.sleep(1)
                    shutil.copy(os.path.join(run, "shots", new[0]), os.path.join(out, f"{name}.png"))
                    print(f"{name}: ground {ground}, eye {eye:.1f} -> {out}/{name}.png")
                    break
                time.sleep(0.5)
            else:
                print(f"{name}: no capture")
    finally:
        client.terminate()
        client.wait(30)
        server.terminate()  # SIGTERM: the server saves the world on a clean shutdown
        server.wait(60)


if __name__ == "__main__":
    main()
