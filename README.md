# ALIS

**An independent open-world voxel fantasy RPG built with Rust, Bevy and mc.rs.**

Victorian Gothic · dark fairytale · botanical fantasy · dreamcore — inspired by
Lewis Carroll's *Through the Looking-Glass*.

![Concept art — the Forest of Forgotten Names](art/concept/forest.png)

*Concept art (AI-generated visual target, not in-game footage).*

## Status

**Stage 0 — Foundation (in progress).**

| Item | State |
|---|---|
| mc.rs pinned as submodule (`vendor/mcrs` @ `220e38c`) | ✅ |
| Architecture & licence audit of mc.rs | ✅ [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| ALIS native app (`cargo run`), procedural voxel scene, screenshot capture | 🛠 written, **first build not yet verified** |
| First location: "Forest of Forgotten Names" (cup → watch → white door) | 🛠 geometry + WebGL2 prototype in `tools/forest`, native port in progress |
| mc.rs terrain renderer driven by ALIS data (no Minecraft JAR) | ⏳ next |

ALIS ships no Minecraft code paths, assets, JAR, registries or protocol, and needs no
Minecraft, Java or launcher. All visual content is generated procedurally or with AI
tools. The mc.rs crates ALIS uses are only the ones with no Minecraft dependencies.

## Build & run (macOS)

Requires `rustup` (the pinned nightly installs automatically) and Xcode Command
Line Tools.

```sh
git clone --recursive https://github.com/DeadlySunset/Alis.git
cd Alis
cargo run                                   # opens the "ALIS" window
ALIS_SCREENSHOT=/tmp/alis.png cargo run     # render one frame to PNG and exit
cargo test
```

Browser prototype of the first location (WebGL2, no build): open
`tools/forest/ALIS.html`. Regenerate its geometry with `node tools/forest/build.cjs`
(Node is only needed when the geometry changes).

## Layout

- `src/` — ALIS app (Bevy 0.20.1).
- `src/forest.tsv` — generated geometry of the first location (`tools/forest/forest.js`).
- `vendor/mcrs` — [mc.rs](https://github.com/PfauLabs/mcrs) engine, git submodule.
- `docs/ARCHITECTURE.md` — what is reused from mc.rs and how Minecraft is removed.
- `art/concept/` — concept art.

## Licence

No licence has been chosen for ALIS's own code and content yet: all rights reserved
until the author decides. Third-party code keeps its own licence — mc.rs is
`MIT OR Apache-2.0` (see `vendor/mcrs/LICENSE-*`, including `LICENSE-VALENCE-MIT`),
Bevy and wgpu are `MIT OR Apache-2.0`.
