//! Writes the `alis:alis` world preset into the ALIS data pack.
//!
//! mc.rs keeps the overworld biome layout as Rust code (the `minecraft:overworld`
//! multi-noise preset), so a data pack cannot add biomes to it. This tool takes that exact
//! layout from mc.rs, swaps the climate points of chosen donor biomes for ALIS biomes, and
//! writes the result as an inline multi-noise biome list. Terrain, caves, rivers, structures
//! and every other biome stay vanilla; ALIS biomes appear wherever their donors' climates do,
//! so they follow the seed like any biome.
//!
//! Run from the repository root: `cargo run --bin alis_world_preset`.

use std::collections::BTreeMap;
use std::path::Path;

use mcrs_minecraft_biome::climate::Parameter;
use mcrs_minecraft_biome::overworld_preset::overworld_parameter_list;
use serde_json::{Value, json};

/// Donor biome → ALIS biome. Donors keep their climate niche; the ALIS biome takes it over.
const SWAPS: [(&str, &str); 4] = [
    // Temperate, humid, mid-weirdness forests.
    ("minecraft:dark_forest", "alis:forgotten_forest"),
    // Temperate, mild, open flowery land.
    ("minecraft:flower_forest", "alis:lavender_meadows"),
    ("minecraft:sunflower_plains", "alis:lavender_meadows"),
    // Gentle grassy slopes below the mountains: rolling lavender hills.
    ("minecraft:meadow", "alis:lavender_meadows"),
];

const OUT: &str = "datapacks/alis/alis/worldgen/world_preset/alis.json";

/// mc.rs stores climate parameters quantised by 10 000.
fn range(p: Parameter) -> Value {
    let (min, max) = (p.min as f64 / 10_000.0, p.max as f64 / 10_000.0);
    if p.min == p.max { json!(min) } else { json!([min, max]) }
}

fn main() -> std::io::Result<()> {
    let swaps: BTreeMap<&str, &str> = SWAPS.into_iter().collect();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let biomes: Vec<Value> = overworld_parameter_list()
        .points()
        .map(|(point, biome)| {
            let name = biome.to_string();
            let name = swaps.get(name.as_str()).map_or(name.clone(), |s| (*s).to_owned());
            *counts.entry(name.clone()).or_default() += 1;
            json!({
                "biome": name,
                "parameters": {
                    "temperature": range(point.temperature),
                    "humidity": range(point.humidity),
                    "continentalness": range(point.continentalness),
                    "erosion": range(point.erosion),
                    "weirdness": range(point.weirdness),
                    "depth": range(point.depth),
                    "offset": point.offset as f64 / 10_000.0,
                }
            })
        })
        .collect();
    let preset = json!({
        "dimensions": {
            "minecraft:overworld": {
                "type": "minecraft:overworld",
                "generator": {
                    "type": "minecraft:noise",
                    "biome_source": { "type": "minecraft:multi_noise", "biomes": biomes },
                    "settings": "minecraft:overworld"
                }
            },
            "minecraft:the_nether": {
                "type": "minecraft:the_nether",
                "generator": {
                    "type": "minecraft:noise",
                    "biome_source": { "type": "minecraft:multi_noise", "preset": "minecraft:nether" },
                    "settings": "minecraft:nether"
                }
            },
            "minecraft:the_end": {
                "type": "minecraft:the_end",
                "generator": { "type": "minecraft:noise", "biome_source": { "type": "minecraft:the_end" }, "settings": "minecraft:end" }
            }
        }
    });
    let out = Path::new(OUT);
    std::fs::create_dir_all(out.parent().unwrap_or(Path::new(".")))?;
    std::fs::write(out, serde_json::to_string(&preset)?)?;
    let total: usize = counts.values().sum();
    println!("wrote {OUT}: {total} climate points");
    for name in ["alis:forgotten_forest", "alis:lavender_meadows"] {
        println!("  {name}: {} points", counts.get(name).copied().unwrap_or(0));
    }
    Ok(())
}
