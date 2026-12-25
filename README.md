# ALIS

**An independent open-world voxel fantasy RPG built with Rust, Bevy and mc.rs.**

Victorian Gothic · dark fairytale · botanical fantasy · dreamcore — inspired by
Lewis Carroll's *Through the Looking-Glass*.

![Concept art — the Forest of Forgotten Names](art/concept/forest.png)

*Concept art (AI-generated visual target, not in-game footage).*

## Status — branch `feature/mcrs-native-foundation`

ALIS now grows out of the **full mc.rs game** (our fork `DeadlySunset/mcrs`, branch `alis`):
native client, integrated server, infinite procedural world. Stage 02 adds the first ALIS
biomes to that world through a data pack and the `alis:alis` world preset
([docs/WORLDGEN.md](docs/WORLDGEN.md)).

```sh
./alis        # mc.rs client + integrated server with the ALIS data pack and world preset
```

| Forgotten Forest | Lavender Meadows |
|---|---|
| ![forest](docs/screenshots/worldgen/forgotten-forest.png) | ![meadows](docs/screenshots/worldgen/lavender-meadows.png) |

*Screenshots of the mc.rs client; for development it renders with the textures of a local
Minecraft installation (never committed). ALIS's own textures and models come later.*

The stand-alone ALIS scene of the earlier stages is described below and kept on `master`.

## Earlier status (master)


**Stage 0 — Foundation** and **first location** (in progress).

| Item | State |
|---|---|
| mc.rs pinned as submodule (`vendor/mcrs` @ `220e38c`) | ✅ |
| Architecture & licence audit of mc.rs | ✅ [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| mc.rs native client builds and starts on macOS (reference only; it needs the Minecraft JAR) | ✅ verified |
| ALIS native app builds and runs on macOS (Apple Silicon, Metal) | ✅ verified |
| First location "Forest of Forgotten Names": cup → watch → white door, walkable | ✅ verified by automated walkthrough |
| Atmosphere: volumetric ground mist (Bevy `FogVolume`, procedural 3D density), fireflies that scatter from the player, pollen, voxel butterflies and birds, lamp/mushroom halos, portal motes, bloom, falling leaves and petals, wind in the plants, fading hints, mossy stone path | ✅ |
| Floating teapot that tilts and pours into the cup; the amethyst flask floats in the infusion | ✅ |
| Fork `DeadlySunset/mcrs` (branch `alis`) as the engine submodule | ✅ |
| ALIS block table loaded by mc.rs's own block-definition loader (`alis:*`, 57 blocks) | ✅ |
| Hybrid render: mc.rs world + Bevy meshes, one camera, shared depth, transparency, bloom, volumetric fog | ✅ verified (`mcrs_terrain`) |
| All static geometry of the first location on mc.rs sections (4.6 M voxels at 1/8 m, 2 395 sections, mc.rs mesher + renderer) | ✅ Bevy keeps animated parts, bloom glass and sub-voxel detail |
| mc.rs light engine | ⏳ next (stage 3) |

Native build, automated walkthrough (`ALIS_AUTOPLAY`):

| Start | The cup | Watch awake | Door open |
|---|---|---|---|
| ![start](docs/screenshots/alis/forest-start.png) | ![cup](docs/screenshots/alis/forest-cup.png) | ![watch](docs/screenshots/alis/forest-watch.png) | ![open](docs/screenshots/alis/forest-open.png) |

Hybrid render (`ALIS_SCALE=4|8 cargo run --bin mcrs_terrain`): mc.rs's terrain renderer
draws ALIS blocks from mc.rs paletted sections; Bevy meshes share its camera and depth.

| 1/4 m voxels | 1/8 m voxels |
|---|---|
| ![quarter](docs/screenshots/mcrs/hybrid-quarter-metre.png) | ![eighth](docs/screenshots/mcrs/hybrid-eighth-metre.png) |
| ![quarter ground](docs/screenshots/mcrs/ground-quarter-metre.png) | ![eighth ground](docs/screenshots/mcrs/ground-eighth-metre.png) |

ALIS ships no Minecraft code paths, assets, JAR, registries or protocol, and needs no
Minecraft, Java or launcher. All visual content is generated procedurally or with AI
tools. The mc.rs crates ALIS uses are only the ones with no Minecraft dependencies.

## Build & run (macOS)

Requires `rustup` (the pinned nightly installs automatically) and Xcode Command
Line Tools.

```sh
git clone --recursive https://github.com/DeadlySunset/Alis.git
cd Alis
cargo run                                   # the first location in the "ALIS" window
ALIS_AUTOPLAY=/tmp/walk cargo run           # play the walkthrough, save start/cup/watch/open/crossed PNGs
ALIS_SCREENSHOT=/tmp/alis.png cargo run     # render one frame to PNG and exit
ALIS_FPS=1 cargo run                        # log frame rate every 2 s
ALIS_SCENE=foundation cargo run             # stage-0 procedural voxel test scene
ALIS_VOXEL=4 cargo run                      # mc.rs ground at 1/4 m (default 1/8)
ALIS_RENDER=bevy cargo run                  # previous all-Bevy path
ALIS_SCALE=8 cargo run --bin mcrs_terrain   # hybrid render experiment
cargo test
```

Browser prototype of the first location (WebGL2, no build): open
`tools/forest/ALIS.html`. Regenerate its geometry with `node tools/forest/build.cjs`
(Node is only needed when the geometry changes).

Controls: **WASD** walk · mouse drag or **← →** look · **E** act · **R** restart.

The first build compiles Bevy and takes a while; `target/` lives in `vendor/mcrs/target`
so ALIS and mc.rs share compiled dependencies.

## Layout

- `src/` — ALIS app (Bevy 0.20.1): `location.rs` (first location), `walk.rs` (its rules), `forest.rs` (geometry loader), `voxel.rs`, `scene.rs`.
- `assets/fonts/` — Cormorant Garamond (SIL OFL 1.1, see `OFL.txt`).
- `src/forest.tsv` — generated geometry of the first location (`tools/forest/forest.js`).
- `vendor/mcrs` — [mc.rs](https://github.com/PfauLabs/mcrs) engine, git submodule.
- `docs/ARCHITECTURE.md` — what is reused from mc.rs and how Minecraft is removed.
- `art/concept/` — concept art.

## Licence

No licence has been chosen for ALIS's own code and content yet: all rights reserved
until the author decides. Third-party code keeps its own licence — mc.rs is
`MIT OR Apache-2.0` (see `vendor/mcrs/LICENSE-*`, including `LICENSE-VALENCE-MIT`),
Bevy and wgpu are `MIT OR Apache-2.0`.
