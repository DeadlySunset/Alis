# ALIS

Original open-world voxel fantasy RPG in Rust. Native client, own content, own data.
mc.rs (`vendor/mcrs`, git submodule) is a technology base, **not** a compatibility target.

## Revised decision (owner, 2026-12-25): ALIS grows out of the full mc.rs game

ALIS takes the **complete** mc.rs implementation — native client, integrated/standalone
server, procedural infinite world (worldgen, chunks, biomes, water, caves, trees), physics,
collision, lighting, day/night, entities, inventory, items, block interaction, effects,
crafting, saves, client–server — and transforms it step by step into ALIS. Minecraft-derived
*code systems* in mc.rs are kept and extended, not removed or re-implemented without a
technical reason. Next steps add ALIS biomes, vegetation, structures, items, UI, atmosphere and
mechanics **into this world**, not into isolated hand-bounded demo scenes.

- For development and checking base functionality the stock mc.rs client may read resources
  from the local Minecraft installation (its normal JAR mechanism).
- **Never commit, publish or redistribute Mojang/third-party proprietary assets** (JAR
  contents, texture/model/sound files). Gameplay screenshots of the client may be published
  (the owner asked for real screenshots on GitHub). Own textures and models remain the
  long-term goal.
- The earlier stand-alone ALIS scene (forest, hybrid renderer, ALIS block table) is kept on
  `master` as reference; mc.rs-native work happens on `feature/mcrs-native-foundation`.

This supersedes the 2026-12-24 rule "no Minecraft at runtime" below where they conflict.

## The main architectural decision (owner, 2026-12-24)

ALIS exists in part to explore and reveal what mc.rs can do as the base of an
independent voxel game. **Using mc.rs is one of the project's main goals.** A main game
that loses nothing when mc.rs is removed is not acceptable.

Priorities, in order: **1** maximum reuse of mc.rs · **2** extensibility and
performance · **3** independence from Minecraft and the Mojang JAR · **4** visual
quality · **5** speed of development. Spending more time on infrastructure is fine.

- Before writing any engine-level system (world storage, meshing, lighting, physics,
  collision, worldgen, streaming, saves, entities, pathfinding, networking), study what
  mc.rs already has. Do not build a duplicate from scratch before that study.
- Missing in mc.rs → design it inside our fork (`vendor/mcrs`, `DeadlySunset/mcrs`).
- Present but tied to Minecraft data → separate the dependency in the fork and plug in
  ALIS data (own block table, own ids, own assets).
- Bevy stays: it is mc.rs's own base technology.
- Never remove a working version of the game until its replacement is verified.

Stages: **1** mc.rs foundation (fork, hybrid render, ALIS block table, clearing on real
sections, voxel scale study) · **2** all static geometry · **3** mc.rs lighting ·
**4** physics and collisions · **5** worldgen and own biomes · **6** chunk streaming and
saves · **7** entities and pathfinding · **8** client–server.

## Principles

- **(Superseded 2026-12-25 for development, see above.) No Mojang content in the repo.** No client JAR, no Mojang
  textures/models/sounds/fonts, no vanilla registries, ids, data packs or protocol.
  ALIS must run with no Minecraft, Java or launcher installed. Do not add
  Minecraft-specific test commands (`/drinkme` etc.).
- **All visual content is generated** — by code (procedural meshes, textures, materials,
  layouts) or by AI tools whose output is checked into `assets/` with its generator.
  Never require hand modelling, hand painting or hand-built levels.
- **Own identifiers.** ALIS blocks/materials/items use ALIS ids (`alis:*` or plain
  numeric palettes), never `minecraft:*`.
- **Reuse mc.rs by layer, not wholesale.** See `docs/ARCHITECTURE.md` for the
  reuse/adapt/rewrite table. Generic crates are path dependencies; anything we change
  is changed inside `vendor/mcrs` (the `DeadlySunset/mcrs` fork), never copied.
- **Don't import mc.rs IP risk.** Its worldgen crates were written outside its
  clean-room rule and `assets/mcrs/*` is data extracted from Minecraft: ALIS does not
  depend on or ship either.
- **Small stages.** Build only what the current stage needs; no speculative modules.
- Style: Victorian Gothic, dark fairytale, botanical fantasy, dreamcore, detailed
  voxel art; inspiration — Lewis Carroll's *Through the Looking-Glass*.

## Publishing (standing rule for every session)

The owner has authorised the **public** GitHub repository
`https://github.com/DeadlySunset/Alis` and ongoing publication of ALIS sources.

- After each logically complete change: review `git diff` and the exact files being
  committed, run the relevant tests, make a small meaningful commit, push immediately.
- Stable work goes to the default branch `master`; unfinished experiments go to a separate branch.
- Before every push, check what is published for secrets, tokens, keys, `.env`,
  personal data, absolute local paths, and third-party/Minecraft assets. Never publish
  `target/`, caches, IDE files, logs, saves, JARs or binaries.
- Commit as `DeadlySunset <91965508+DeadlySunset@users.noreply.github.com>` (set in
  local git config). Never force-push or rewrite published history.
- Keep `README.md` current with real build status as development goes.
- If a push fails: keep the local commits, state the reason, retry once access is back.
- At the end of each stage report the repo URL, the pushed SHA, check results and the
  remaining problems.
- ALIS has no licence yet — don't add one without the owner's decision.

## Stack

Rust (nightly pinned in `rust-toolchain.toml`, same as mc.rs), Bevy 0.20.1 (same as
mc.rs), wgpu 30, WGSL/WESL, Metal on macOS; Windows/Linux later.

## Native mc.rs game (branch feature/mcrs-native-foundation)

```sh
./alis                                          # mc.rs client + integrated server, ALIS pack + preset
python3 tools/datapack/build.py                 # regenerate datapacks/alis (biomes, features)
cargo run --bin alis_world_preset               # regenerate the alis:alis biome layout from mc.rs
python3 tools/capture/shoot.py WORLD SEED OUT name:x,z[:yaw[:pitch[:h]]]...   # real screenshots
python3 tools/capture/persist_check.py WORLD SEED                              # save/reload check
```

- Worlds: `~/Library/Application Support/alis/saves` (never touch mc.rs's own saves).
  Test world `ALIS Test (seed 8)`: forest at spawn, meadows at -408,-280.
- Biome previews: `vendor/mcrs/target/debug/mcrs_minecraft_worldgen_preview --assets assets
  --vanilla ~/Library/Caches/mcrs/vanilla/<sha> --local-pack alis --preset alis:alis --seed N
  --from X,Z --to X,Z --out DIR` (run from `vendor/mcrs`).
- Build mc.rs binaries with `CARGO_INCREMENTAL=0 RUSTC_WRAPPER=` (incremental caches grow ~10 GB).
- Gameplay screenshots of the client may be published (they show the local JAR's textures,
  which is fine as screenshots); JAR contents and texture files are never committed.
- Details: `docs/MCRS_NATIVE.md` (architecture), `docs/WORLDGEN.md` (stage 02).

## Build & run

```sh
cargo run                                         # first location, window "ALIS"
ALIS_AUTOPLAY=/tmp/walk cargo run                 # scripted walkthrough → start/watch/open/crossed.png, exit 0 on success
ALIS_SCREENSHOT=/tmp/alis.png cargo run           # one frame after warm-up, then exit
ALIS_FPS=1 cargo run                              # frame rate every 2 s
ALIS_SCENE=foundation cargo run                   # stage-0 procedural voxel scene
ALIS_SCALE=4|8 cargo run --bin mcrs_terrain       # hybrid render: mc.rs world + Bevy meshes
cargo test                                        # loader, walk rules, blocks, voxelizer
ALIS_VOXEL=4|8 cargo run                          # mc.rs ground scale (default 8)
ALIS_RENDER=bevy cargo run                        # previous all-Bevy path
node tools/forest/build.cjs                       # only when forest.js geometry changes
```

F12 in the running app saves `screenshots/alis-<ms>.png` (untracked).

- `target/` is `vendor/mcrs/target`, shared with mc.rs: same lockfile versions, rustflags
  and dependency profile, so dependencies compile once. Keep those in sync with mc.rs.
- `.cargo/config.toml` blanks `rustc-wrapper`: the user's global `kiln` wrapper needs
  mc.rs's lint driver. To build mc.rs itself: `cd vendor/mcrs && RUSTC_WRAPPER= cargo ...`.
- When filtering cargo output, use `set -o pipefail` so the real exit status survives.
- The Mac has 8 GB RAM and little free disk: one heavy build at a time; check `df -h ~`
  before builds. `vendor/mcrs/target/debug/incremental` is safe to delete if space runs out.

## Layout

- `src/main.rs` — app, scene selection, screenshot capture.
- `src/location.rs` — first location: meshes per group, lights, fog, bloom, UI, controls, autoplay.
- `src/location/` — atmosphere modules, each with its own spawn + update system:
  `atmosphere.rs` (fireflies, pollen, butterflies, birds, halos, portal motes),
  `mist.rs` (volumetric mist; sun shafts through it),
  `vegetation.rs` (wind in ground plants), `falling.rs` (leaves, petals),
  `hud.rs` (title/hint fade), `teapot.rs` (pouring teapot,
  floating flask).
- `src/walk.rs` — first-walk rules (stages, triggers, collision, prompts), engine-free + tests.
- `src/forest.rs` + `src/forest.tsv` — geometry loader and generated table (keep together).
- `src/voxel.rs` — sparse voxel volume, face-culled mesher, `cuboids` box merger.
- `src/scene.rs` — stage-0 procedural scene and textures.
- `src/lib.rs`, `src/world/` — the ALIS world on mc.rs: `blocks.rs` (ALIS block table →
  mc.rs `BlockDefinitions`, mesher catalog, sprites), `voxelize.rs` (boxes → mc.rs
  `SparseVolume`), `mesh.rs` (mc.rs mesher → one `Placement`), `render.rs`
  (`WorldRenderPlugin`: hybrid mc.rs `TerrainPlugin`, `WorldScale`, camera requirements).
- `assets/blocks/alis.blocks.json` — the ALIS block table.
- `src/bin/mcrs_terrain.rs` — hybrid render experiment (mc.rs world + Bevy meshes).
- `tools/forest/` — deterministic generator `forest.js`, WebGL2 reference `ALIS.html`.
- `assets/fonts/` — Cormorant Garamond (OFL; has Cyrillic, lacks `✧`).
- `art/concept/` — concept art (visual targets only).
- `docs/ARCHITECTURE.md` — mc.rs audit, reuse plan, verified results, licences.
- `docs/screenshots/{alis,mcrs,prototype}/` — real frames, published for remote review.

## Verifying visual changes

After any change to rendering or scene content, run the autoplay or screenshot command,
look at the PNGs, and refresh `docs/screenshots/` before committing. Never present the
Bevy PBR path as the mc.rs integration — label which renderer made each frame.

Pitfalls seen so far: a mesh scaled to ~0 next to the camera put NaNs into the HDR target
and bloom blacked out the whole frame (hide such objects instead); coplanar box faces
z-fight (`cuboids` inflates each box by 1–8 mm); moving canopy shadows read as flicker.
