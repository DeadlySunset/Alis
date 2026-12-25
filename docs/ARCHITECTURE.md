# ALIS architecture — stage 0 (foundation)

Audit of mc.rs at **`220e38c093934ff864111e37db85de6a9dba237d`** (`vendor/mcrs`, 0.6.0,
Minecraft 26.4 target, Bevy 0.20.1, wgpu 30, nightly-2026-09-02).
Paths below are relative to `vendor/mcrs/`.

## 00. Revised decision: transform the full mc.rs game into ALIS (2026-12-25)

The owner wants mc.rs used as fully as possible: the native client, the server and the real
procedural world with every implemented system (worldgen, biomes, water, caves, trees,
physics, collision, lighting, day/night, entities, inventory, items, block interaction,
effects, crafting, saves, client–server). Minecraft code systems stay and are extended or
replaced gradually. Local use of the Minecraft JAR through the client's stock mechanism is
allowed for development; Mojang assets are never committed or redistributed. Work continues on
`feature/mcrs-native-foundation`; the stand-alone ALIS scene stays on `master` as reference.

## 0. Main decision: mc.rs is the engine of ALIS (2026-12-24)

Owner's decision, binding for all sessions (also in `CLAUDE.md`): ALIS is built to
explore mc.rs as the base of an independent voxel game; maximum reuse of mc.rs is
priority 1, ahead of extensibility/performance, Minecraft independence, visuals and
development speed. Existing mc.rs systems are studied before anything is written;
missing ones are built in the fork; Minecraft-bound ones are decoupled in the fork and
fed ALIS data.

**Audit that led to it.** After stage 0 and the first location the main game used
exactly one mc.rs item (`mcrs_voxel::BlockPos`, only in the stage-0 test scene). The
playable forest ran on Bevy PBR with its own box merger, analytic collisions and no
chunks, light engine, saves or networking; mc.rs worked only in the separate
`mcrs_terrain` binary. Removing mc.rs would have cost one line. The stages below fix that.

| Stage | Goal |
|---|---|
| 1 | Fork; hybrid render (mc.rs world + Bevy objects, one camera, shared depth); ALIS block table; part of the clearing on real mc.rs sections; 1/4 vs 1/8 m voxel study |
| 2 | All static geometry on mc.rs |
| 3 | mc.rs lighting (sky + block + coloured light) |
| 4 | mc.rs collision and physics |
| 5 | World generation and own biomes |
| 6 | Chunk streaming and saves |
| 7 | Entities and pathfinding |
| 8 | Client–server |

## 1. Integration choice

**Git submodule pinned to a commit**, used through Cargo `path` dependencies from the
ALIS root crate (`Cargo.toml`, `[workspace] exclude = ["vendor"]`).

- Why not a crates.io/git Cargo dependency: we will modify engine sources; a submodule
  gives us a real working tree with history, upstream `git pull`/rebase and our own
  branch.
- Why not copying crates into ALIS: loses upstream history and makes merges manual.
- **Fork:** `https://github.com/DeadlySunset/mcrs` (public fork of `PfauLabs/mcrs`).
  `.gitmodules` points at the fork, branch `alis`, which starts at the audited upstream
  revision `220e38c`. The fork's `main` and other branches are left as they are.
- Inside `vendor/mcrs`: remote `origin` = the fork, `upstream` = `PfauLabs/mcrs`.
  Engine changes for ALIS are commits on `alis`, pushed to the fork, then the submodule
  pointer is bumped in ALIS.
- Syncing with upstream: `git -C vendor/mcrs fetch upstream && git -C vendor/mcrs rebase
  upstream/main` (or merge) on `alis`, rebuild, run ALIS checks, push, bump the pointer.
- mc.rs crates keep `*.workspace = true` fields; Cargo resolves them against
  `vendor/mcrs/Cargo.toml`, so ALIS can depend on any crate by path without edits.
- ALIS uses the same toolchain file and the same Bevy version, so any mc.rs crate is
  type compatible with ALIS systems (one `bevy_ecs`, one `glam 0.33`).

## 2. How the mc.rs native client is built

```
main.rs → native::run()
  1. mcrs_minecraft_client_jar::vanilla_data(InstalledOrDownloaded)   ← hard exit if missing
     downloads client.jar 26.4 (piston-data.mojang.com, sha1-pinned, 42.6 MB)
     or reuses ~/Library/Application Support/minecraft/versions/26.4/26.4.jar,
     unpacks the data pack to ~/Library/Caches/mcrs/vanilla/<sha1>/
  2. vanilla::register — background fetch: resource files from the JAR into an
     in-memory Bevy Dir; fonts + panorama from resources.download.minecraft.net;
     Bedrock entity files from github.com/Mojang/bedrock-samples
  3. DefaultPlugins + ClientPlugins (assets, input, camera, sky) + GUI plugins
     + ClientCorePlugins (network, registries) + LocalServerPlugin (singleplayer
     = a full integrated mc.rs server over the Minecraft protocol)
  4. ClientTerrainPlugin — glue: block registry → BlockInfo catalog + sprite atlas
     → mesher → render_terrain uploads
```

There is no code path that starts the client without the Mojang JAR: `ClientJar::At`
also checks the pinned Mojang SHA-1. Singleplayer is a local server speaking the
Minecraft protocol to the client.

## 3. Renderer

Not `bevy_pbr`. A custom wgpu 30 deferred voxel renderer that lives inside Bevy's
render sub-app and hooks Core3d sets (`render_frame/src/world_pass.rs`,
`mcrs_minecraft_render/src/terrain_plugin.rs`): own G-buffer, Hi-Z occlusion,
GPU culling, arenas, lightmap, sky, fog, world text. Shaders are WESL (`wesl 0.6`)
plus a few WGSL, under `render_layout/src/shaders/include`, `mcrs_minecraft_render/src/shaders`,
`render_frame/src/shaders`, `light_render/src/shaders`, `entity_gpu/src/shaders`.

Input contract (`render_terrain/src/upload.rs`): a queue of
`Upload::{Sprites(SpriteUpload), Geometry(Placement), Tints{..}}`. Sprites are texture
array layers + a sprite table; geometry is packed greedy quads from the mesher.
**Neither type mentions Minecraft** — `render_terrain` depends only on Bevy, wgpu,
bytemuck and other `render_*`/`mesh_format`/`fog` crates. The Minecraft part is who
fills the queue: `client_terrain` (~4.8k lines) builds the catalog from vanilla block
definitions and the Java resource pack.

Mesher (`mesh/mcrs_minecraft_mesh`): `Scratch::mesh_section(world: &(impl BlockVolume +
LightVolume), catalog: &[BlockInfo], …)`. State ids are `u16` indices into our own
catalog; 16³ sections; 0–15 light nibbles; tint slots; fluids. A plain 16³ `u16`
array already works as a volume (test in `section_mesh.rs`). Deps: `mcrs_voxel`,
`mesh_block`, `mesh_format`, `glam`, `mcrs_minecraft_core`, `mcrs_minecraft_volume`.

## 4. Minecraft dependency map

| Dependency | Where it enters | Needed by |
|---|---|---|
| Client JAR (data pack + resource pack) | `data/registry/mcrs_minecraft_client_jar`, `app/mcrs_minecraft_client/src/native.rs:119`, `vanilla.rs` | client boot, registries, block models, textures, server |
| Mojang asset CDN (fonts, panorama) | `client_jar/src/asset_object.rs`, `index_objects.json` | GUI font, title screen |
| Bedrock samples (entity geometry) | `client_jar/build.rs`, `bedrock_objects.json` | entity rendering |
| Vanilla block/item corpus | `assets/mcrs/{block_definition,item_definition,reports,…}` (generated from the game) | `mcrs_minecraft_block`, items, light engine, physics shapes |
| Generated key enums (`minecraft:*`) | `*_key` crates (`@generated`) | everything above data layer |
| Minecraft protocol | `wire/*`, `data/protocol/*`, `network/*` | client↔server, even singleplayer |
| Mojang auth / servers | `network`, `session` | online mode |
| Java resource-pack format | `resource_set`, `block_model`, `model_file`, `resource_pack` | block/item models |
| Minecraft GUI atlas & font | `render/gui/*`, `app/gui/*` | all screens |

## 5. Reuse plan

| Component | Verdict | Reason |
|---|---|---|
| `render_terrain`, `render_deferred`, `render_frame`, `render_format`, `render_layout`, `render_sprites`, `render_probe`, `mcrs_minecraft_render` (terrain/sky plugins) | **Reuse** | Inputs are generic uploads; deps are only Bevy, wgpu, mesh_format, fog |
| WESL shaders | **Reuse, then restyle** | Generic deferred voxel shading; retune lightmap/fog/sky for the ALIS look |
| `mcrs_minecraft_mesh`, `mesh_block`, `mesh_format` | **Reuse** | Mesh a `u16` palette against our `BlockInfo` catalog |
| `mcrs_voxel`, `numeric`, `trig`, `mcrs_molang*`, `fog`, `metrics` | **Reuse** | No Minecraft deps (`mcrs_voxel` already used by ALIS) |
| `mcrs_engine_link`, `mcrs_engine_store`, `mcrs_engine_cell` | **Reuse** | Generic ECS/threading plumbing |
| `mcrs_minecraft_volume`, `chunk`, `core` | **Adapt** | Generic section storage, but `core` drags wire/VarInt; trim in the fork |
| collision crates, `pathfind` | **Adapt** | Nearly generic; replace `entity_key`/`team` |
| `light_engine` | **Adapt** | Replace `BlockDefinitions` flags with the ALIS block table |
| `client_capture` (`MCRS_CAPTURE`, offscreen, trigger file) | **Adapt** | Mechanism is generic, its deps are not |
| `worldgen_density_jit`, `noise`, `random` | **Avoid for now** | Tied to data-pack schema & vanilla seeds; mc.rs worldgen is outside its clean room (IP risk). ALIS writes its own generators |
| `block_model`, `resource_set`, `item_model` | **Rewrite** | Java resource-pack baker; `resource_set` depends on `client_jar` |
| `mcrs_minecraft_block`, `*_key` | **Rewrite** | Generated Minecraft keys + extracted corpus → ALIS block table |
| `client_terrain`, `client_light`, `mcrs_minecraft_client` app, `vanilla.rs` | **Rewrite** | Glue requiring JAR, registries, protocol |
| `client_jar`, `registry*`, `datapack`, `wire/*`, `protocol*`, `network/*`, `engine/host`, `vanilla/*`, `session` | **Drop** | Mojang data, protocol, login, servers |
| `font`, `gui_*`, `render_panorama`, entity library/view | **Rewrite** | Minecraft font, GUI atlas, Bedrock entity assets |
| `assets/mcrs/*` | **Drop** | Data extracted from Minecraft |

## 6. Plan to remove Minecraft dependencies

ALIS never builds the mc.rs client app. It builds its own app from the reusable crates:

1. **Stage 0 (done):** see 6a. **Stage 1:** see 6b. ALIS window + procedural voxel scene on Bevy 0.20.1 `bevy_pbr`
   (same Bevy as mc.rs), `mcrs_voxel` positions, own materials, screenshot capture.
   This is a stand-in renderer, not the target.
2. **Stage 1 — mc.rs terrain renderer with ALIS data:** add `render_terrain` +
   `mcrs_minecraft_render` plugins to ALIS; write `alis_terrain` (replacement for
   `client_terrain`): ALIS block table → `Vec<BlockInfo>`, procedural textures →
   `SpriteUpload`, `mesh_section` over our 16³ sections → `Upload::Geometry`.
   Remove `bevy_pbr` once the stage-0 scene renders through mc.rs.
3. **Trim the fork:** cut `mcrs_minecraft_core`'s wire dependency, replace
   `mcrs_minecraft_random` in `mesh_block` variant picking, rename what we touch.
4. Own block/material registry, light-engine adaptation, collision/physics adaptation.
5. Own GUI/font (procedural or AI-generated; SDF font from an OFL font).
6. Networking only if/when multiplayer is designed — an ALIS protocol, not Minecraft's.

## 6a. Verified results (2026-12-24, MacBook Apple Silicon, 8 GB, macOS 26.5, Metal)

- `vendor/mcrs` client: `RUSTC_WRAPPER= cargo build -p mcrs_minecraft_client` — 27 min, 8.4 GB `target/`.
  Run with `BEVY_ASSET_ROOT=. MCRS_WORKSPACE_ROOT=.` (cargo sets them; a direct binary run
  doesn't). It downloads the 26.4 JAR, bakes 1686 item models, uploads 1749 sprites and
  shows the title screen. `MCRS_CAPTURE` times out without a world ("no columns loaded").
- `src/bin/mcrs_terrain.rs`: the mc.rs mesher and `TerrainPlugin` draw ALIS blocks with
  procedural sprites, no JAR: 1 block → 6 greedy quads, 16³ test section → 83 quads.
  What it takes: `TerrainPlugin { budget, uploads }`; a camera with `Msaa::Off`,
  `Tonemapping::None` and a sampled depth texture; `CameraOrigin` set every frame;
  `WorldLight` inserted into the render sub-app (otherwise the lightmap stays black);
  `WorldFog`. No patch to mc.rs is needed.
- **Constraint:** `TerrainPlugin` removes Bevy's main opaque pass, so `bevy_pbr` meshes
  can't share its camera. The location runs on the PBR path until its geometry is moved
  onto mc.rs terrain; detail smaller than a block will need mc.rs's model quads or an
  entity pass that writes the G-buffer.
- Emissive ALIS blocks don't light their surroundings yet: the adapter's `LightVolume`
  returns a constant. Next step: the mc.rs light engine with an ALIS block table.

## 6b. Stage 1 results (2026-12-25)

**Hybrid render** (fork `DeadlySunset/mcrs@62284df`, branch `alis`). Order per frame:
mc.rs world chain (upload → cull → sky → G-buffer → Hi-Z → lighting → overlay → forward →
present) → Bevy opaque/alpha-mask (loads colour and depth) → Bevy transparent → volumetric
fog → bloom → upscaling. Fork changes: forward pass stores depth (`StoreOp::Store`); the
world chain runs `.before(main_opaque_pass_3d)`; resource `HybridMeshes` keeps Bevy's opaque
pass and bins; resource `WorldScale { blocks_per_unit }` scales the relative view matrix.
The unmodified mc.rs client still compiles against the patched fork
(`cargo check -p mcrs_minecraft_client`, 2026-12-25); without `HybridMeshes` it behaves as before
except that the forward pass now keeps depth.
Camera: `Msaa::Off`, `Tonemapping::None` (mc.rs output is display-referred; tonemapping it
again darkens and desaturates), depth usage `RENDER_ATTACHMENT | TEXTURE_BINDING`, `Hdr` ok.
Projection, near plane and reverse-Z are Bevy's own on both sides, so depths compare.
Verified on screen (`docs/screenshots/mcrs/hybrid-*.png`): terrain hides Bevy meshes and
Bevy meshes hide terrain; a cube sunk into the floor; a translucent orb shows the wall;
unlit HDR emissive blooms; volumetric fog depth-tests the world; animation works.
Known limits: terrain is lit by mc.rs's lightmap, so Bevy lights and shadows don't reach it
(stage 3); translucent terrain writes no depth, so Bevy meshes behind water would draw on
top; only one 3D camera; MSAA off (use FXAA/SMAA, not TAA).

**ALIS block table on mc.rs.** `assets/blocks/alis.blocks.json` (57 blocks, `alis:*`). mc.rs's
own `build_block_definitions` loads it (generated Bedrock-style JSON per block) into a real
`BlockDefinitions`; the same table gives the mesher catalog and sprites. Couplings to fix in
the fork later: air is detected by vanilla key indices (`Block::Air/CaveAir/VoidAir`); the
schema makes Minecraft gameplay components mandatory (redstone, instrument, explosion).

**Main game on mc.rs** (`cargo run`). The walkway ground (x −5.5…5.5, z −7.5…9.5 m: tiles,
path stones, moss) is rasterised into an mc.rs `SparseVolume` (paletted 16³ sections),
meshed by mc.rs's `Scratch::mesh_section`, uploaded as one `Placement` and drawn by mc.rs's
`TerrainPlugin`. Everything else stays Bevy for now. `ALIS_RENDER=bevy` keeps the previous
all-Bevy path; `ALIS_VOXEL=4|8` picks the scale.

**Voxel scale study** (same walkway, MacBook M1 8 GB, debug build with optimised deps):

| | 1/4 m | 1/8 m |
|---|---|---|
| voxels | 13 736 | 100 913 |
| sections (non-empty) | 30 | 80 |
| voxelize | 2.8 ms | 23 ms |
| mc.rs mesher | 37 ms | 121 ms |
| greedy quads | 270 | 1 269 |
| draw groups | 107 | 316 |
| GPU geometry | 86 KB | 357 KB |
| process RSS (whole game) | 165 MB | 177 MB |
| fps (whole game) | ≈14 | ≈14 |

The all-Bevy path measured ≈14 fps and 200 MB at the same time: the machine was loaded
(Spotlight indexing ~100% CPU, Discord, IntelliJ), so fps is background-bound and shows no
measurable cost of the mc.rs world at either scale; it must be re-measured on an idle
machine. Visually, 1/4 m merges the path stones into one slab and loses the moss gaps; 1/8 m
keeps individual stones (`docs/screenshots/mcrs/ground-*.png`). Default for now: 1/8 m.
Not fixed: stage 2 (all static geometry, ~100× the volume) decides with real numbers.

## 6c. Stage 2: all static geometry on mc.rs (2026-12-25)

`location::on_mcrs` sends every static, voxel-sized box to mc.rs sections: ground, trees
(trunks, roots, branches, crowns), door frame, cup and infusion, clock body, lamp frames —
7 645 of 10 170 boxes, nearly all of the scene's volume. Bevy keeps what mc.rs can't or
shouldn't draw: animated parts (door leaf, clock hands, teapot, flask, swaying plants),
emissive glass that must bloom above 1.0 (lamp glass, portal) and detail thinner than ¾ of
a voxel (lamp rods, vines, clock marks). Sections are meshed in parallel (rayon, one mc.rs
`Scratch` per worker).

| whole static scene | 1/4 m | 1/8 m | all-Bevy path |
|---|---|---|---|
| voxels | 580 651 | 4 607 005 | – |
| sections | 487 | 2 395 | – |
| voxelize | 75 ms | 0.6–1.0 s | – |
| mesh (parallel) | 88 ms | 0.43–0.60 s | – |
| greedy quads | 30 280 | 54 172 | – |
| draw groups | 2 456 | 10 886 | – |
| GPU geometry | 3.2 MB | 12.5 MB | – |
| process RSS | 236 MB | 239 MB | 215 MB |
| fps / worst frame | 18 / 69 ms | 18 / 68 ms | 19 / 67 ms |

All three run at the same frame rate with the same worst frame, so the frame is bound by
something other than world geometry (machine under load: IntelliJ ~100% CPU); the mc.rs
world costs no measurable frame time even at 4.6 M voxels, and paletted sections keep the
1/8 m world only ~3 MB above 1/4 m in RSS. **Decision: 1/8 m is the ALIS voxel scale**
(detail: path stones, cup rims, burls survive; cost: ~1 s of startup build, 12.5 MB GPU).
Known gaps until stage 3: terrain is lit by uniform sky light (no canopy shadow, no lamp
light on the ground); Bevy shadows and volumetric shafts come only from Bevy meshes.

## 7. Screenshot mechanism

- ALIS: `ALIS_SCREENSHOT=/path/out.png cargo run` — fixed camera, waits 90 frames for
  pipelines, saves via Bevy `Screenshot` + `save_to_disk`, exits with status 0.
  F12 saves interactively into `screenshots/`.
- mc.rs (reference): `MCRS_CAPTURE=/abs/out.png` (+`MCRS_RESOLUTION`), F2, trigger
  file `capture` in `MCRS_SCREENSHOT_DIR`; feature `scene` for scripted frames.

## 8. Licenses

- **mc.rs:** `MIT OR Apache-2.0` (workspace-wide; no crate declares otherwise).
  `LICENSE-VALENCE-MIT` covers code derived from Valence (`mcrs_minecraft_resource`,
  `mcrs_minecraft_text`) — keep it if ALIS ships those crates.
- **Bevy 0.20, wgpu 30, glam:** `MIT OR Apache-2.0`.
- Notable transitive licenses in mc.rs's lockfile: cranelift/regalloc2
  (Apache-2.0 WITH LLVM-exception), ICU (Unicode-3.0), webpki-roots
  (CDLA-Permissive-2.0), encase (MIT-0), notify (CC0), ring (Apache-2.0 AND ISC),
  tikv-jemalloc-sys / tracy-client-sys (BSD). No GPL/MPL found among cached crates;
  run `cargo deny check licenses` before any release.
- **Not code, but legally relevant:** `assets/mcrs/*` is extracted Minecraft data;
  mc.rs worldgen crates were written outside its clean-room rule. ALIS uses neither.
- Redistribution: ship the MIT and Apache-2.0 texts (and `LICENSE-VALENCE-MIT` if
  applicable) with binaries; keep copyright notices.

## 9. Self-build requirements (macOS)

- Mac with Metal; Xcode Command Line Tools.
- `rustup` — the pinned nightly installs from `rust-toolchain.toml` automatically.
  mc.rs needs nightly for the `-Z` flags / cranelift backend in its `.cargo/config.toml`;
  ALIS pins the same nightly to stay compatible with mc.rs crates.
- `git clone --recursive` (or `git submodule update --init`).
- Disk: a few GB for ALIS `target/`; the full mc.rs client build needs much more.
- Nothing from Minecraft, Java or any launcher.
