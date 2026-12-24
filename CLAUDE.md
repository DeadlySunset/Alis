# ALIS

Original open-world voxel fantasy RPG in Rust. Native client, own content, own data.
mc.rs (`vendor/mcrs`, git submodule) is a technology base, **not** a compatibility target.

## Principles

- **No Minecraft at runtime or in the repo's own content.** No client JAR, no Mojang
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
  is changed inside `vendor/mcrs` on an ALIS branch of the submodule, never copied.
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

## Build & run

```sh
cargo run                                  # window "ALIS"
ALIS_SCREENSHOT=/tmp/alis.png cargo run    # render, save PNG, exit (visual check)
cargo test                                 # mesher check
```

F12 in the running app saves `screenshots/alis-<ms>.png`.

`.cargo/config.toml` blanks `rustc-wrapper`: the user's global `kiln` wrapper needs
mc.rs's lint driver. To build mc.rs itself: `cd vendor/mcrs && RUSTC_WRAPPER= cargo ...`.

## Layout

- `src/main.rs` — app, lights, camera, screenshot capture.
- `src/voxel.rs` — sparse voxel volume + face-culled mesher (uses `mcrs_voxel::BlockPos`).
- `src/scene.rs` — procedural stage-0 scene and procedural textures/materials.
- `vendor/mcrs` — mc.rs submodule pinned to a commit.
- `docs/ARCHITECTURE.md` — mc.rs audit, reuse plan, Minecraft-removal plan, licenses.

## Verifying visual changes

After any change to rendering or scene content, run the screenshot command and look
at the PNG before reporting done.
