#!/usr/bin/env python3
"""Save/reload check on a real mc.rs server: place a block (/fill), stop the server cleanly, start it
again on the same world and read the block back through the client.

  python3 tools/capture/persist_check.py WORLD SEED
"""
import os
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from shoot import BIN, MCRS, NAME, Control, offline_ops  # noqa: E402


def session(world, seed, run, actions):
    os.makedirs(run, exist_ok=True)
    offline_ops(run)
    env = dict(os.environ, BEVY_ASSET_ROOT=MCRS, MCRS_WORKSPACE_ROOT=MCRS, MCRS_LOCAL_PACKS="alis",
               MCRS_WORLD_PRESET="alis:alis", MCRS_WORLD_SEED=seed, MCRS_ONLINE_MODE="off", MCRS_COMPUTE_THREADS="3")
    server = subprocess.Popen([os.path.join(BIN, "mcrs"), world], cwd=run, env=env,
                              stdout=open(os.path.join(run, "server.log"), "a"), stderr=subprocess.STDOUT)
    time.sleep(15)
    sock = os.path.join(run, "control.sock")
    if os.path.exists(sock):
        os.remove(sock)
    client = subprocess.Popen([os.path.join(BIN, "mcrs_minecraft_client"), "--control", sock], cwd=run,
                              env=dict(env, MCRS_SERVER="127.0.0.1:25565", MCRS_USERNAME=NAME,
                                       MCRS_OFFSCREEN="640x360", MCRS_VIEW="4", MCRS_GAME_DIR=run),
                              stdout=open(os.path.join(run, "client.log"), "a"), stderr=subprocess.STDOUT)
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
        return actions(ctl)
    finally:
        client.terminate()
        client.wait(30)
        server.terminate()
        server.wait(60)


def read_block(ctl, pos):
    for _ in range(60):
        reply = ctl.ask(f"block {pos}")
        if "not loaded" not in str(reply):
            return reply
        time.sleep(1)
    return reply


def main():
    world, seed = sys.argv[1], sys.argv[2]
    pos = "5 140 5"
    run = "/tmp/alis-persist"

    def place(ctl):
        print("tp:", ctl.ask("command tp @s 5 142 5"))
        time.sleep(8)
        print("player:", ctl.ask("player"))
        print("fill:", ctl.ask(f"command fill {pos} {pos} minecraft:amethyst_block"))
        time.sleep(2)
        return read_block(ctl, pos)

    def check(ctl):
        ctl.ask("command tp @s 5 142 5")
        time.sleep(8)
        return read_block(ctl, pos)

    before = session(world, seed, run, place)
    after = session(world, seed, run, check)
    print("placed:", before)
    print("after restart:", after)
    ok = "amethyst_block" in str(after)
    print("PERSISTED" if ok else "NOT PERSISTED")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
