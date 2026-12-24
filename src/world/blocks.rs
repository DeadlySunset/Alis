//! The ALIS block table, fed into mc.rs.
//!
//! `assets/blocks/alis.blocks.json` lists material families and colours (ALIS data, `alis:*`
//! ids). From it we build what mc.rs's systems consume:
//! - [`BlockDefinitions`] through mc.rs's own loader (light emission/dampening, collision,
//!   friction…) for the light engine and physics of later stages;
//! - the mesher catalog ([`BlockInfo`] per state id);
//! - one procedural 16×16 sprite per block for the terrain renderer.
//!
//! State id = index in the table; id 0 is `alis:air`.

use std::collections::HashMap;

use mcrs_minecraft_block::definition::{BlockDefinitions, build_block_definitions};
use mcrs_minecraft_mesh_block::block::BlockInfo;
use mcrs_minecraft_mesh_block::cube_face::CubeFace;
use mcrs_minecraft_mesh_block::smooth_light::LightState;
use mcrs_minecraft_mesh_block::uv_orientation::UvOrientation;
use mcrs_minecraft_mesh_format::pass::Pass;
use mcrs_minecraft_mesh_format::tint::Tint;
use mcrs_minecraft_render_layout::SpriteEntry;
use mcrs_minecraft_render_sprites::{AtlasUpdate, STILL, SpriteUpload};
use mcrs_voxel::BlockStateId;
use serde::Deserialize;
use serde_json::json;

pub const SPRITE: u32 = 16;

#[derive(Deserialize)]
struct TableFile {
    families: Vec<Family>,
}

#[derive(Deserialize)]
struct Family {
    name: String,
    pattern: Pattern,
    colors: Vec<String>,
    #[serde(default)]
    light: u8,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    Plain,
    Speckle,
    Moss,
    Stone,
    Bark,
    Glaze,
    Glow,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub id: String,
    pub srgb: [u8; 3],
    pub pattern: Pattern,
    /// Block light emission, 0–15 (mc.rs light levels).
    pub light: u8,
}

pub struct BlockTable {
    /// Index = state id; 0 is air.
    pub blocks: Vec<Block>,
    by_colour: HashMap<[u8; 3], BlockStateId>,
}

#[derive(Debug)]
pub enum TableError {
    Json(serde_json::Error),
    Colour(String),
    TooMany,
}

fn hex(s: &str) -> Option<[u8; 3]> {
    let v = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
    let [_, r, g, b] = v.to_be_bytes();
    Some([r, g, b])
}

impl BlockTable {
    pub fn load() -> Result<Self, TableError> {
        Self::parse(include_str!("../../assets/blocks/alis.blocks.json"))
    }

    pub fn parse(src: &str) -> Result<Self, TableError> {
        let file: TableFile = serde_json::from_str(src).map_err(TableError::Json)?;
        let mut blocks = vec![Block { id: "alis:air".into(), srgb: [0; 3], pattern: Pattern::Plain, light: 0 }];
        for family in file.families {
            for (i, c) in family.colors.iter().enumerate() {
                let srgb = hex(c).ok_or_else(|| TableError::Colour(c.clone()))?;
                blocks.push(Block { id: format!("alis:{}_{i}", family.name), srgb, pattern: family.pattern, light: family.light.min(15) });
            }
        }
        if blocks.len() > usize::from(u16::MAX) {
            return Err(TableError::TooMany);
        }
        let by_colour = blocks
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(i, b)| Some((b.srgb, BlockStateId::checked(i as u16, blocks.len())?)))
            .collect();
        Ok(Self { blocks, by_colour })
    }

    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.len() <= 1
    }

    pub fn of_colour(&self, srgb: [u8; 3]) -> Option<BlockStateId> {
        self.by_colour.get(&srgb).copied()
    }

    /// mc.rs block definitions built by mc.rs's loader from ALIS data.
    ///
    /// The schema still requires some Minecraft gameplay components (redstone,
    /// note-block instrument, explosion/mining); they get neutral values here.
    pub fn definitions(&self) -> Result<BlockDefinitions, String> {
        let names: Vec<&str> = self.blocks.iter().map(|b| b.id.as_str()).collect();
        let files = self.blocks.iter().enumerate().map(|(i, b)| {
            let air = i == 0;
            let full = json!([{ "origin": [-8, 0, -8], "size": [16, 16, 16] }]);
            let shape = if air { json!([]) } else { full };
            let file = json!({
                "format_version": "alis-1",
                "minecraft:block": {
                    "description": { "identifier": b.id, "protocol_id": i, "base_state_id": i, "default_state_id": i },
                    "components": {
                        "minecraft:light_emission": b.light,
                        "minecraft:light_dampening": if air { 0 } else { 15 },
                        "minecraft:friction": 0.6,
                        "minecraft:map_color": format!("#{:02x}{:02x}{:02x}", b.srgb[0], b.srgb[1], b.srgb[2]),
                        "minecraft:collision_box": shape,
                        "minecraft:selection_box": shape,
                        "minecraft:destructible_by_explosion": { "explosion_resistance": 1 },
                        "minecraft:redstone_conductivity": { "redstone_conductor": false },
                        "minecraft:movable": { "movement_type": "push_pull" },
                        "minecraft:instrument_sound": { "down": "harp" },
                        "minecraft:destructible_by_mining": true,
                        "mcrs:use_shape_for_light_occlusion": false,
                        "mcrs:occlusion_shape": shape,
                        "mcrs:emissive_rendering": b.light > 0
                    },
                    "permutations": []
                }
            });
            (format!("{}.json", b.id), file.to_string().into_bytes())
        });
        build_block_definitions(&names, files).map(|(defs, _)| defs).map_err(|e| format!("{e:?}"))
    }

    /// Mesher catalog: index = state id, one full cube per block, sprite = id − 1.
    pub fn catalog(&self) -> Vec<BlockInfo> {
        let mut catalog = vec![BlockInfo::default()];
        catalog.extend(self.blocks.iter().enumerate().skip(1).map(|(i, b)| {
            let face = CubeFace { sprite: (i - 1) as u16, pass: Pass::Solid as u8, tint: Tint::None, uv: UvOrientation::IDENTITY, emission: b.light };
            BlockInfo {
                cube: Some([face; 6]),
                occludes: true,
                sturdy: 0x3f,
                light: LightState {
                    occlusion_shade: 0.2,
                    solid_render: true,
                    light_dampening: 15,
                    full_collision: true,
                    emission: b.light,
                    emissive: b.light > 0,
                },
                ambient_occlusion: b.light == 0,
                ..Default::default()
            }
        }));
        catalog
    }

    /// sRGB texels (alpha 255) of a block's sprite, row-major.
    pub fn texels(&self, id: usize) -> Vec<[f32; 3]> {
        let Some(b) = self.blocks.get(id) else { return vec![[0.0; 3]; (SPRITE * SPRITE) as usize] };
        let base = b.srgb.map(|c| f32::from(c) / 255.0);
        (0..SPRITE * SPRITE).map(|i| texel(b.pattern, base, i % SPRITE, i / SPRITE, id as u32)).collect()
    }

    /// All block sprites as one texture-array upload with a box-filtered mip chain.
    pub fn sprites(&self) -> SpriteUpload {
        let mut level: Vec<Vec<[f32; 3]>> = (1..self.len()).map(|id| self.texels(id)).collect();
        let layers = level.len() as u32;
        let mut mips = Vec::new();
        let mut size = SPRITE;
        loop {
            mips.push(level.iter().flatten().flat_map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8).into_iter().chain([255])).collect());
            if size == 1 {
                break;
            }
            let half = size / 2;
            level = level
                .iter()
                .map(|l| {
                    (0..half * half)
                        .map(|i| {
                            let (x, y) = (i % half * 2, i / half * 2);
                            let at = |dx: u32, dy: u32| l[((y + dy) * size + x + dx) as usize];
                            let s = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                            [0, 1, 2].map(|c| s.iter().map(|p| p[c]).sum::<f32>() / 4.0)
                        })
                        .collect()
                })
                .collect();
            size = half;
        }
        SpriteUpload {
            atlases: vec![AtlasUpdate { size: SPRITE, layers, first: 0, mips }],
            table_from: 0,
            table: (0..layers).map(|layer| SpriteEntry { array_layer: layer, animation: STILL }).collect(),
            animations: Vec::new(),
        }
    }
}

fn hash(x: u32, y: u32, s: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65536.0
}

/// Procedural texel: a small, quiet variation around the block's colour, so the voxel
/// grid stays readable at 1/4–1/8 m.
fn texel(pattern: Pattern, c: [f32; 3], x: u32, y: u32, seed: u32) -> [f32; 3] {
    let n = hash(x, y, seed);
    let k = |f: f32| c.map(|v| v * f);
    match pattern {
        Pattern::Plain => c,
        Pattern::Speckle => k(0.85 + 0.25 * n),
        Pattern::Moss => k(if n > 0.93 { 1.25 } else { 0.82 + 0.3 * hash(x / 2, y / 2, seed) }),
        Pattern::Stone => {
            let crack = (x + 3 * y + seed) % 13 == 0;
            k(if crack { 0.7 } else { 0.9 + 0.18 * hash(x / 3, y / 3, seed) })
        }
        Pattern::Bark => k(if x % 4 == 0 { 0.6 } else { 0.85 + 0.25 * hash(x, y / 3, seed) }),
        Pattern::Glaze => k(0.94 + 0.08 * n),
        Pattern::Glow => k(0.9 + 0.15 * n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcrs_loads_the_alis_table() {
        let table = BlockTable::load().unwrap();
        let defs = table.definitions().unwrap();
        assert_eq!(defs.state_count(), table.len());
        let lantern = defs.default_state("alis:lantern_0").unwrap();
        assert_eq!(defs.state(lantern).light_emission, 14);
        assert_eq!(defs.state(BlockStateId::AIR).light_dampening, 0);
        assert_eq!(table.catalog().len(), table.len());
        assert_eq!(table.sprites().table.len(), table.len() - 1);
    }

    #[test]
    fn colours_map_to_blocks() {
        let table = BlockTable::load().unwrap();
        let moss = table.of_colour([0x4c, 0x77, 0x4c]).unwrap();
        assert_eq!(table.blocks[moss.index()].id, "alis:moss_3");
        assert!(table.of_colour([1, 2, 3]).is_none());
    }
}
