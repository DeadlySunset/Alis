#!/usr/bin/env python3
"""Builds the ALIS data pack (datapacks/alis) for mc.rs.

mc.rs local-pack layout: <pack>/pack.mcmeta and namespaces at the pack root (no data/ level).
Biomes reference vanilla placed features by id for the standard underground steps (ores,
lakes, springs, dungeons) and add ALIS vegetation built from vanilla feature *types* (trees
with bending/cherry/dark-oak trunks, huge mushrooms, fallen trees, moss patches, flower
patches). The world preset `alis:alis` is written separately by
`cargo run --bin alis_world_preset`.

Run from the repository root: python3 tools/datapack/build.py
"""
import json
import os

ROOT = "datapacks/alis"
NS = f"{ROOT}/alis/worldgen"


def write(path, data):
    full = f"{NS}/{path}.json"
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, "w") as f:
        json.dump(data, f, indent=2)
        f.write("\n")


def state(block, **props):
    return {"id": f"minecraft:{block}", "properties": props} if props else f"minecraft:{block}"


def log(block):
    return state(block, axis="y")


def leaves(block):
    return state(block, distance="7", persistent="false", waterlogged="false")


# --- placement helpers -------------------------------------------------------

def surface(count=None, rarity=None, heightmap="OCEAN_FLOOR", dry=True):
    """Tree-style placement: one attempt per count in the chunk, on the ground."""
    p = []
    if rarity:
        p.append({"type": "minecraft:rarity_filter", "chance": rarity})
    if count is not None:
        p.append(count if isinstance(count, dict) else {"type": "minecraft:count", "count": count})
    p.append({"type": "minecraft:in_square"})
    if dry:
        p.append({"type": "minecraft:surface_water_depth_filter", "max_water_depth": 0})
    p.append({"type": "minecraft:heightmap", "heightmap": heightmap})
    p.append({"type": "minecraft:biome"})
    return p


def patch(tries=96, spread=7, rarity=None, count=None):
    """Plant-patch placement (26.x style): scatter tries around one point, air only."""
    p = []
    if rarity:
        p.append({"type": "minecraft:rarity_filter", "chance": rarity})
    if count:
        p.append({"type": "minecraft:count", "count": count})
    p += [
        {"type": "minecraft:in_square"},
        {"type": "minecraft:heightmap", "heightmap": "MOTION_BLOCKING"},
        {"type": "minecraft:biome"},
        {"type": "minecraft:count", "count": tries},
        {"type": "minecraft:offset",
         "x": {"type": "minecraft:trapezoid", "min": -spread, "max": spread, "plateau": 0},
         "y": {"type": "minecraft:trapezoid", "min": -3, "max": 3, "plateau": 0},
         "z": {"type": "minecraft:trapezoid", "min": -spread, "max": spread, "plateau": 0}},
        {"type": "minecraft:block_predicate_filter",
         "predicate": {"type": "minecraft:matching_block_tag", "tag": "minecraft:air"}},
    ]
    return p


def checked(sapling):
    """Survival check every vanilla tree placement carries."""
    return [{"type": "minecraft:block_predicate_filter",
             "predicate": {"type": "minecraft:would_survive", "state": state(sapling, stage="0")}}]


def tree(trunk_placer, trunk, foliage_placer, foliage, size, decorators=(), vines=False):
    return {
        "type": "minecraft:tree",
        "below_trunk_provider": "minecraft:soil_beneath_tree",
        "decorators": list(decorators),
        "foliage_placer": foliage_placer,
        "foliage_provider": foliage,
        "ignore_vines": not vines,
        "minimum_size": size,
        "trunk_placer": trunk_placer,
        "trunk_provider": trunk,
    }


VINES = [{"type": "minecraft:trunk_vine"}, {"type": "minecraft:leave_vine", "probability": 0.25}]

# --- Forgotten Forest: features ----------------------------------------------

# Towering dark oaks, taller than vanilla, hung with vines.
write("feature/ancient_dark_oak", tree(
    {"type": "minecraft:dark_oak_trunk_placer", "base_height": 11, "height_rand_a": 5, "height_rand_b": 3},
    log("dark_oak_log"),
    {"type": "minecraft:dark_oak_foliage_placer", "offset": 0, "radius": 1},
    leaves("dark_oak_leaves"),
    {"type": "minecraft:three_layers_feature_size", "limit": 1, "upper_limit": 1, "lower_size": 0, "middle_size": 1, "upper_size": 2},
    VINES, vines=True))

# Big winding trees: cherry trunk placer (forking, bending branches) in dark wood.
write("feature/gnarled_oak", tree(
    {"type": "minecraft:cherry_trunk_placer", "base_height": 9, "height_rand_a": 3, "height_rand_b": 2,
     "branch_count": {"type": "minecraft:weighted_list", "distribution": [
         {"data": 2, "weight": 1}, {"data": 3, "weight": 2}]},
     "branch_horizontal_length": {"type": "minecraft:uniform", "min_inclusive": 3, "max_inclusive": 5},
     "branch_start_offset_from_top": {"min_inclusive": -5, "max_inclusive": -2},
     "branch_end_offset_from_top": {"type": "minecraft:uniform", "min_inclusive": -1, "max_inclusive": 1}},
    log("dark_oak_log"),
    {"type": "minecraft:cherry_foliage_placer", "radius": 4, "offset": 0, "height": 5,
     "wide_bottom_layer_hole_chance": 0.25, "corner_hole_chance": 0.25,
     "hanging_leaves_chance": 0.3, "hanging_leaves_extension_chance": 0.4},
    leaves("dark_oak_leaves"),
    {"type": "minecraft:two_layers_feature_size", "limit": 1, "lower_size": 0, "upper_size": 2},
    VINES, vines=True))

# Bent spruces of various heights for the mid layer.
write("feature/bent_spruce", tree(
    {"type": "minecraft:bending_trunk_placer", "base_height": 8, "height_rand_a": 6, "height_rand_b": 0,
     "min_height_for_leaves": 4, "bend_length": {"type": "minecraft:uniform", "min_inclusive": 1, "max_inclusive": 3}},
    log("spruce_log"),
    {"type": "minecraft:spruce_foliage_placer", "radius": {"type": "minecraft:uniform", "min_inclusive": 2, "max_inclusive": 3},
     "offset": {"type": "minecraft:uniform", "min_inclusive": 0, "max_inclusive": 2},
     "trunk_height": {"type": "minecraft:uniform", "min_inclusive": 1, "max_inclusive": 2}},
    leaves("spruce_leaves"),
    {"type": "minecraft:two_layers_feature_size", "limit": 2, "lower_size": 0, "upper_size": 2}))

# Fallen dark-oak logs with moss and mushrooms on them.
write("feature/fallen_dark_oak", {
    "type": "minecraft:fallen_tree",
    "trunk_provider": log("dark_oak_log"),
    "log_length": {"type": "minecraft:uniform", "min_inclusive": 5, "max_inclusive": 9},
    "stump_decorators": [{"type": "minecraft:trunk_vine"}],
    "log_decorators": [{
        "type": "minecraft:attached_to_logs", "directions": ["up"], "probability": 0.2,
        "block_provider": {"type": "minecraft:weighted", "entries": [
            {"data": "minecraft:moss_carpet", "weight": 4},
            {"data": "minecraft:red_mushroom", "weight": 1},
            {"data": "minecraft:brown_mushroom", "weight": 2}]}}],
})

for name in ["ancient_dark_oak", "gnarled_oak", "bent_spruce"]:
    sapling = "spruce_sapling" if name == "bent_spruce" else "dark_oak_sapling"
    write(f"placed_feature/{name}_checked", {"feature": f"alis:{name}", "placement": checked(sapling)})

# Tree mix; density follows a noise so the forest opens into natural clearings.
write("feature/forgotten_trees", {
    "type": "minecraft:random_selector",
    "default": "alis:ancient_dark_oak_checked",
    "features": [
        {"chance": 0.3, "feature": "alis:gnarled_oak_checked"},
        {"chance": 0.18, "feature": "minecraft:mega_jungle_tree_checked"},
        {"chance": 0.12, "feature": "alis:bent_spruce_checked"},
        {"chance": 0.08, "feature": "minecraft:pale_oak_checked"},
        {"chance": 0.03, "feature": {"feature": "minecraft:huge_brown_mushroom", "placement": []}},
        {"chance": 0.03, "feature": {"feature": "minecraft:huge_red_mushroom", "placement": []}},
        {"chance": 0.02, "feature": {"feature": "alis:fallen_dark_oak", "placement": []}},
    ],
})
write("placed_feature/forgotten_trees", {"feature": "alis:forgotten_trees", "placement": surface(
    count={"type": "minecraft:noise_threshold_count", "noise_level": -0.1, "below_noise": 3, "above_noise": 11})})

write("feature/forgotten_huge_mushrooms", {
    "type": "minecraft:random_selector",
    "default": {"feature": "minecraft:huge_brown_mushroom", "placement": []},
    "features": [{"chance": 0.5, "feature": {"feature": "minecraft:huge_red_mushroom", "placement": []}}],
})
write("placed_feature/forgotten_huge_mushrooms", {"feature": "alis:forgotten_huge_mushrooms", "placement": surface(rarity=3, count=1)})
write("placed_feature/forgotten_fallen_logs", {"feature": "alis:fallen_dark_oak", "placement": surface(rarity=4, count=1)})

# Moss carpets the floor in patches (vanilla moss_patch replaces ground with moss + plants).
write("placed_feature/forgotten_moss", {"feature": "minecraft:moss_patch", "placement": surface(count=2, heightmap="WORLD_SURFACE_WG")})

write("feature/forgotten_fern", {"type": "minecraft:simple_block", "to_place": {"id": "minecraft:fern"}})
write("placed_feature/forgotten_ferns", {"feature": "alis:forgotten_fern", "placement": patch(tries=48, spread=6, count=3)})

# Rare flower glades.
write("block_state_provider/forgotten_glade", {
    "type": "minecraft:noise_threshold",
    "noise": {"base_amplitude": 1.0, "base_octave": 0}, "scale": 0.02, "seed": 7171, "threshold": -0.2,
    "high_chance": 0.33,
    "default_state": "minecraft:lily_of_the_valley",
    "high_states": ["minecraft:allium", "minecraft:pink_tulip", "minecraft:azure_bluet"],
    "low_states": ["minecraft:lily_of_the_valley", "minecraft:white_tulip"],
})
write("feature/forgotten_glade", {"type": "minecraft:simple_block", "to_place": "alis:forgotten_glade"})
write("placed_feature/forgotten_glades", {"feature": "alis:forgotten_glade", "placement": patch(tries=96, spread=8, rarity=14)})

# --- Lavender Meadows: features ----------------------------------------------

write("block_state_provider/lavender_flowers", {
    "type": "minecraft:dual_noise",
    "noise": {"base_amplitude": 1.0, "base_octave": -3}, "scale": 1.0, "seed": 9090,
    "slow_noise": {"base_amplitude": 1.0, "base_octave": -10}, "slow_scale": 1.0,
    "variety": [1, 3],
    "states": ["minecraft:allium", "minecraft:allium", "minecraft:cornflower", "minecraft:pink_tulip",
               "minecraft:azure_bluet", "minecraft:oxeye_daisy", "minecraft:short_grass"],
})
write("feature/lavender_flowers", {"type": "minecraft:simple_block", "to_place": "alis:lavender_flowers"})
write("placed_feature/lavender_flowers", {"feature": "alis:lavender_flowers", "placement": patch(tries=96, spread=7, count=5)})

write("feature/lilac", {"type": "minecraft:simple_block", "to_place": state("lilac", half="lower")})
write("placed_feature/lilac_clumps", {"feature": "alis:lilac", "placement": patch(tries=64, spread=5, count=2)})

write("feature/meadow_tall_grass", {"type": "minecraft:simple_block", "to_place": state("tall_grass", half="lower")})
write("placed_feature/meadow_tall_grass", {"feature": "alis:meadow_tall_grass", "placement": patch(tries=64, spread=7, count=2)})

# Small groves and rare lone trees.
write("feature/meadow_groves", {
    "type": "minecraft:random_selector",
    "default": "minecraft:fancy_oak_checked",
    "features": [{"chance": 0.45, "feature": "minecraft:birch_checked"},
                 {"chance": 0.15, "feature": "minecraft:cherry_checked"}],
})
write("placed_feature/meadow_groves", {"feature": "alis:meadow_groves", "placement": surface(
    rarity=6, count={"type": "minecraft:count", "count": {"type": "minecraft:uniform", "min_inclusive": 2, "max_inclusive": 5}})})
write("placed_feature/meadow_lone_trees", {"feature": "alis:meadow_groves", "placement": surface(rarity=3, count=1)})

# --- biomes ------------------------------------------------------------------

UNDERGROUND = [
    [],
    ["minecraft:lake_lava_underground", "minecraft:lake_lava_surface"],
    ["minecraft:amethyst_geode"],
    ["minecraft:monster_room", "minecraft:monster_room_deep"],
    [],
    [],
    ["minecraft:ore_dirt", "minecraft:ore_gravel", "minecraft:ore_granite_upper", "minecraft:ore_granite_lower",
     "minecraft:ore_diorite_upper", "minecraft:ore_diorite_lower", "minecraft:ore_andesite_upper",
     "minecraft:ore_andesite_lower", "minecraft:ore_tuff", "minecraft:ore_coal_upper", "minecraft:ore_coal_lower",
     "minecraft:ore_iron_upper", "minecraft:ore_iron_middle", "minecraft:ore_iron_small", "minecraft:ore_gold",
     "minecraft:ore_gold_lower", "minecraft:ore_redstone", "minecraft:ore_redstone_lower", "minecraft:ore_diamond",
     "minecraft:ore_diamond_medium", "minecraft:ore_diamond_large", "minecraft:ore_diamond_buried",
     "minecraft:ore_lapis", "minecraft:ore_lapis_buried", "minecraft:ore_copper", "minecraft:underwater_magma",
     "minecraft:disk_sand", "minecraft:disk_clay", "minecraft:disk_gravel"],
    [],
    ["minecraft:spring_water", "minecraft:spring_lava"],
]
FREEZE = [["minecraft:freeze_top_layer"]]


def spawns(creatures):
    return {"argument": {"spawn_costs": {}, "spawns_by_category": {
        "creature": [{"type": f"minecraft:{t}", "count": c, "weight": w} for t, c, w in creatures],
        "ambient": [{"type": "minecraft:bat", "count": 8, "weight": 10}],
        "monster": [{"type": "minecraft:spider", "count": 4, "weight": 100},
                    {"type": "minecraft:zombie", "count": 4, "weight": 95},
                    {"type": "minecraft:skeleton", "count": 4, "weight": 100}],
    }}, "modifier": "overlay"}


def biome(sky, fog, grass, foliage, water, water_fog, vegetation, temperature, downfall, creatures):
    return {
        "attributes": {
            "minecraft:gameplay/natural_mob_spawns": spawns(creatures),
            "minecraft:visual/sky_color": sky,
            "minecraft:visual/fog_color": fog,
            "minecraft:visual/water_fog_color": water_fog,
        },
        "carvers": ["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"],
        "downfall": downfall,
        "effects": {"grass_color": grass, "foliage_color": foliage, "dry_foliage_color": foliage, "water_color": water},
        "features": UNDERGROUND + [vegetation] + FREEZE,
        "has_precipitation": True,
        "temperature": temperature,
    }


write("biome/forgotten_forest", biome(
    sky="#77749e", fog="#756c91", grass="#426653", foliage="#254a40", water="#397e83", water_fog="#16464c",
    vegetation=[
        "minecraft:glow_lichen",
        "alis:forgotten_moss",
        "alis:forgotten_trees",
        "alis:forgotten_huge_mushrooms",
        "alis:forgotten_fallen_logs",
        "minecraft:patch_large_fern",
        "alis:forgotten_ferns",
        "minecraft:patch_grass_taiga",
        "alis:forgotten_glades",
        "minecraft:brown_mushroom_old_growth",
        "minecraft:red_mushroom_old_growth",
        "minecraft:patch_leaf_litter",
        "minecraft:vines",
    ],
    temperature=0.6, downfall=0.85, creatures=[("rabbit", 3, 6), ("fox", 2, 4)]))

write("biome/lavender_meadows", biome(
    sky="#c2bddf", fog="#d8cbe3", grass="#91a77b", foliage="#809b77", water="#73adbd", water_fog="#467d91",
    vegetation=[
        "alis:meadow_groves",
        "alis:meadow_lone_trees",
        "alis:lavender_flowers",
        "alis:lilac_clumps",
        "alis:meadow_tall_grass",
        "minecraft:patch_grass_meadow",
        "minecraft:wildflowers_meadow",
        "minecraft:patch_sugar_cane",
    ],
    temperature=0.7, downfall=0.6, creatures=[("rabbit", 3, 8), ("sheep", 4, 10), ("cow", 4, 6)]))

# World types offered by "Create New World": ALIS first (the screen falls back to the first
# entry when minecraft:normal is absent), vanilla alternatives after it.
tags = f"{ROOT}/minecraft/tags/worldgen/world_preset"
os.makedirs(tags, exist_ok=True)
with open(f"{tags}/normal.json", "w") as f:
    json.dump({"replace": True, "values": ["alis:alis", "minecraft:large_biomes", "minecraft:amplified", "minecraft:flat"]}, f, indent=2)
    f.write("\n")

with open(f"{ROOT}/pack.mcmeta", "w") as f:
    json.dump({"pack": {"description": "ALIS world generation: Forgotten Forest, Lavender Meadows, world preset alis:alis",
                        "min_format": 122, "max_format": 129}}, f, indent=2)
    f.write("\n")
print("wrote", ROOT)
