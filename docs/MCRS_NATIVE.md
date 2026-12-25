# Turning the native mc.rs game into ALIS

Research of 2026-12-25 on the fork `DeadlySunset/mcrs` (branch `alis`). Paths are relative
to `vendor/mcrs`. "Unverified" marks what was read in code but not yet run.

## Running it

```sh
cd vendor/mcrs
MCRS_VIEW=12 RUSTC_WRAPPER= cargo run -p mcrs_minecraft_client --bin mcrs_minecraft_client
```

Title screen → Singleplayer → Create New World: the integrated mc.rs server generates the world
(vanilla worldgen, parity-tested). Worlds live in `~/Library/Application Support/mcrs/saves`.
The client reads textures and models from the local Minecraft 26.4 JAR (development only —
never commit its contents). Suggested knobs for an 8 GB Mac: `MCRS_VIEW=8..12`,
`MCRS_ASYNC=4`, `MCRS_JOIN_DISTANCE=2`, `MCRS_MESH=256`, `MCRS_MESH_FLIGHT=256`, `MCRS_UPLOAD=4`.

## What the game has today (code + docs)

| Works | Missing / partial |
|---|---|
| infinite vanilla worldgen: noise, biomes, caves, carvers, features, structures | sound, particles, weather rendering |
| sky, block and coloured light; day/night clock drives the sky | water/lava flow (fluids) |
| block placing; breaking (bare-hand speed); drops via loot tables | tools digging faster |
| inventory, creative inventory, hotbar, containers (generic menus) | crafting, smelting, eating |
| health, food bar, death and respawn | fall damage, plant growth, redstone |
| pig, cow, sheep, chicken AI (panic, stroll, look) via `/summon` | natural mob spawning; client draws only pig, frog, player models |
| chat, commands with suggestions, game modes | container/chunk-entity persistence |
| Anvil saves, autosave | |

## Extension points

1. **Data packs (server, no rebuild).** A pack in `assets/mcrs/datapacks/<name>/`
   (`pack.mcmeta`, namespaces at the pack root, no `data/` level) is enabled with
   `MCRS_LOCAL_PACKS=<name>` (`mcrs_minecraft_server_settings/src/world_settings.rs:51`,
   `mcrs_minecraft_datapack/src/root.rs`). It can override and add loot tables, tags,
   configured/placed features (all 59 vanilla feature types compile), structures and NBT
   templates, noise settings, density functions, dimensions and world presets
   (`MCRS_WORLD_PRESET=alis:alis` for a new world). Recipes load but nothing crafts yet.
2. **Biomes.** The biome registry is data-driven, but the overworld multi-noise preset is
   Rust (`mcrs_minecraft_biome/src/parameter_list.rs`). ALIS biomes therefore come with an ALIS
   world preset/dimension that uses an inline multi-noise `biomes` list. The client takes
   grass/foliage/water colours, fog and sky from the synced biome and environment data.
3. **Resource packs (client).** `vanilla::register(&mut app, packs)` already stacks extra
   packs over the JAR (`mcrs_minecraft_client/src/vanilla.rs:107`, `resource_set.rs:233`);
   `native.rs:161` passes none. ~20 lines add an ALIS pack directory: textures, models,
   blockstates, item models, colormaps, fonts, lang. Replacing the JAR base entirely needs a new
   `register` path later.
4. **New `alis:*` blocks and items.** The registry is closed at compile time: `Block`/`Item`
   are generated enums from `assets/mcrs/reports/registries.json`
   (`tools/mcrs_minecraft_keys_generator`), definitions must match enum order and contiguous
   state ids, and the client tint table is keyed by vanilla names. Path: an ALIS overlay that
   appends to `registries.json`, regenerates keys, adds block/item definition JSON, a
   resource-pack model and a loot table — and is re-applied after snapshot updates.
5. **Client plugins.** `native::run` lives in the binary; public pieces are `ClientPlugins`,
   `ClientCorePlugins`, `ClientTerrainPlugin`, the GUI plugins and `LocalServerPlugin`.
   Planned fork patch: move `run` into the library as `run_with(extend_client, extend_server)`
   so an `alis` binary adds its own plugin groups without copying 650 lines. Extra Bevy meshes
   in the world camera use the fork's `HybridMeshes` (+ the `pbr` feature); bloom and
   volumetric fog need an `Hdr` camera patch (unverified with the client's present pass).
6. **Server gameplay.** `LocalServerPlugin.extend_server: fn(&mut App)` runs after
   `MinecraftServerPlugins` (`local_server.rs:48`); members can be disabled. Public points:
   `add_command`/`CommandEvent`, `ChatEvent`, `Join`/`Leave`, `UseItemOnRequest` observers,
   `BlockBroken`, `DimensionBlockRules`/`BlockDrops`, inventory `RequestCheck`/`open_menu`,
   `Died`/`RespawnRequest`, `register_persisted::<T>` for per-player state (quests).
   Simulation distance (server default 10) is not forwarded from client options; set it from
   `extend_server`.

## What moves over from the stand-alone ALIS work

| ALIS piece (master) | Where it goes in the native game |
|---|---|
| Procedural textures (`world/blocks.rs` patterns) | generator writing PNGs into the ALIS resource pack, overriding chosen textures with ALIS art |
| ALIS block table (`assets/blocks`) | the `registries.json` overlay + block definitions for new `alis:*` blocks |
| Forest generator (`tools/forest`) | the clearing rebuilt at block scale as an NBT structure / jigsaw piece in the ALIS data pack, placed by mc.rs worldgen |
| Atmosphere (fireflies, pollen, butterflies, falling leaves, halos) | client plugin with Bevy meshes via `HybridMeshes` |
| Volumetric mist, bloom | client camera patch (`Hdr`) + Bevy post effects, after verification with the present pass |
| Cup → watch → door quest | server plugin (`UseItemOnRequest`, persisted quest component) + client HUD prompts |
| Cormorant font, Russian prompts | resource-pack font and lang |
| Hybrid render and `WorldScale` fork patches | reused for Bevy extras in the client camera |

## Roadmap (cheapest first)

1. ALIS data pack skeleton (`assets/mcrs/datapacks/alis`) loaded with `MCRS_LOCAL_PACKS=alis`.
2. ALIS world preset with ALIS biomes (inline multi-noise) and their colours/fog.
3. Fork patch `run_with` + `alis` binary with client/server plugin hooks.
4. ALIS resource pack loaded over the JAR (own textures, font, lang).
5. Atmosphere and HUD plugins in the client; quest gameplay on the server.
6. New `alis:*` blocks/items through the registry overlay.
7. Full ALIS resource pack replacing the JAR; crafting, fluids and other mechanics as ALIS
   plugins or upstream contributions.
