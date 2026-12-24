//! Rasterise the generator's boxes into mc.rs sections.
//!
//! The location is authored in metres as axis-aligned boxes (`forest.tsv`). The world is
//! a mc.rs [`SparseVolume`] (paletted 16³ sections) of ALIS block ids at `per_metre`
//! voxels per metre: voxel `(i, j, k)` spans `[i, i+1) / per_metre` metres.

use std::time::{Duration, Instant};

use mcrs_minecraft_volume::BlockVolumeMut;
use mcrs_minecraft_volume_paletted::SparseVolume;
use mcrs_voxel::{BlockPos, BlockStateId, BoundingBox, SectionPos};

use super::blocks::BlockTable;

/// An axis-aligned box in metres: centre, full size, sRGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MetreBox {
    pub centre: [f32; 3],
    pub size: [f32; 3],
    pub srgb: [u8; 3],
}

/// A region of the location in metres (min inclusive, max exclusive), x/z only;
/// boxes are clipped to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Region {
    pub fn contains(&self, x: f32, z: f32) -> bool {
        x >= self.min[0] && x < self.max[0] && z >= self.min[1] && z < self.max[1]
    }

    /// The parts of `b` outside the region, as up to four boxes (for the non-voxel path).
    pub fn outside(&self, b: &MetreBox) -> Vec<MetreBox> {
        let lo = [b.centre[0] - b.size[0] / 2.0, b.centre[2] - b.size[2] / 2.0];
        let hi = [b.centre[0] + b.size[0] / 2.0, b.centre[2] + b.size[2] / 2.0];
        let piece = |x0: f32, x1: f32, z0: f32, z1: f32| {
            (x1 > x0 && z1 > z0).then_some(MetreBox {
                centre: [(x0 + x1) / 2.0, b.centre[1], (z0 + z1) / 2.0],
                size: [x1 - x0, b.size[1], z1 - z0],
                srgb: b.srgb,
            })
        };
        let (mx0, mx1) = (self.min[0].clamp(lo[0], hi[0]), self.max[0].clamp(lo[0], hi[0]));
        let (mz0, mz1) = (self.min[1].clamp(lo[1], hi[1]), self.max[1].clamp(lo[1], hi[1]));
        [
            piece(lo[0], mx0, lo[1], hi[1]),
            piece(mx1, hi[0], lo[1], hi[1]),
            piece(mx0, mx1, lo[1], mz0),
            piece(mx0, mx1, mz1, hi[1]),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

pub struct World {
    pub volume: SparseVolume,
    pub per_metre: u32,
    /// Sections that hold at least one non-air block.
    pub sections: Vec<SectionPos>,
    pub voxels: u64,
    pub elapsed: Duration,
}

/// Voxel span covered by `[lo, hi)` metres: voxels whose centre lies inside; a box thinner
/// than one voxel still claims the voxel holding its centre.
fn span(lo: f32, hi: f32, n: f32) -> (i32, i32) {
    let a = (lo * n - 0.5).ceil() as i32;
    let b = (hi * n - 0.5).ceil() as i32;
    if b > a { (a, b) } else { let c = ((lo + hi) / 2.0 * n).floor() as i32; (c, c + 1) }
}

/// Rasterise `boxes` clipped to `region` into a new mc.rs world. Later boxes overwrite
/// earlier ones, matching the generator's painter order.
pub fn voxelize(boxes: &[MetreBox], region: Region, per_metre: u32, table: &BlockTable) -> World {
    let started = Instant::now();
    let n = per_metre as f32;
    let mut volume = SparseVolume::unbounded();
    let mut touched = std::collections::BTreeSet::new();
    let mut voxels = 0u64;
    for b in boxes {
        let Some(state) = table.of_colour(b.srgb) else { continue };
        let lo = |a: usize| b.centre[a] - b.size[a] / 2.0;
        let hi = |a: usize| b.centre[a] + b.size[a] / 2.0;
        let (x0, x1) = span(lo(0).max(region.min[0]), hi(0).min(region.max[0]), n);
        let (z0, z1) = span(lo(2).max(region.min[1]), hi(2).min(region.max[1]), n);
        if hi(0) <= region.min[0] || lo(0) >= region.max[0] || hi(2) <= region.min[1] || lo(2) >= region.max[1] {
            continue;
        }
        let (y0, y1) = span(lo(1), hi(1), n);
        for y in y0..y1 {
            for z in z0..z1 {
                for x in x0..x1 {
                    let at = BlockPos::new(x, y, z);
                    let section = SectionPos::from(at);
                    if touched.insert((section.x, section.y, section.z)) {
                        volume.insert(section, BlockStateId::AIR);
                    }
                    if volume.set_block(at, state).is_ok() {
                        voxels += 1;
                    }
                }
            }
        }
    }
    // One ring of air sections around the content, so the mesher sees loaded neighbours
    // and culls/keeps boundary faces correctly.
    let filled: Vec<_> = touched.iter().copied().collect();
    for (x, y, z) in &filled {
        for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
            let key = (x + dx, y + dy, z + dz);
            if touched.insert(key) {
                volume.insert(SectionPos::new(key.0, key.1, key.2), BlockStateId::AIR);
            }
        }
    }
    World {
        volume,
        per_metre,
        sections: filled.into_iter().map(|(x, y, z)| SectionPos::new(x, y, z)).collect(),
        voxels,
        elapsed: started.elapsed(),
    }
}

/// Bounds of the world in blocks, for reporting.
pub fn bounds(world: &World) -> Option<BoundingBox> {
    let min = world.sections.iter().map(|s| s.min_block()).reduce(|a, b| BlockPos::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)))?;
    let max = world.sections.iter().map(|s| s.blocks().max).reduce(|a, b| BlockPos::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)))?;
    Some(BoundingBox::from_corners(min, max))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcrs_minecraft_volume::BlockVolume;

    fn table() -> BlockTable {
        BlockTable::load().unwrap()
    }

    #[test]
    fn boxes_land_on_the_right_voxels() {
        let t = table();
        let moss = [0x4c, 0x77, 0x4c];
        // A 1 m cube from (0,0,0) at 1/4 m is 4³ voxels; a 2 cm sheet still claims a layer.
        let boxes = [
            MetreBox { centre: [0.5, 0.5, 0.5], size: [1.0; 3], srgb: moss },
            MetreBox { centre: [0.5, 1.01, 0.5], size: [1.0, 0.02, 1.0], srgb: [0x27, 0x36, 0x38] },
        ];
        let region = Region { min: [-10.0, -10.0], max: [10.0, 10.0] };
        let w = voxelize(&boxes, region, 4, &t);
        assert_eq!(w.voxels, 64 + 16);
        let get = |x, y, z| w.volume.block(BlockPos::new(x, y, z)).unwrap_or(BlockStateId::AIR);
        assert_eq!(get(0, 0, 0), t.of_colour(moss).unwrap());
        assert_eq!(get(3, 3, 3), t.of_colour(moss).unwrap());
        assert_eq!(get(4, 0, 0), BlockStateId::AIR);
        assert_eq!(get(1, 4, 1), t.of_colour([0x27, 0x36, 0x38]).unwrap());
    }

    #[test]
    fn region_clips_and_outside_keeps_the_rest() {
        let b = MetreBox { centre: [0.0, 0.0, 0.0], size: [10.0, 1.0, 10.0], srgb: [0x27, 0x36, 0x38] };
        let r = Region { min: [-1.0, -2.0], max: [1.0, 2.0] };
        let area: f32 = r.outside(&b).iter().map(|p| p.size[0] * p.size[2]).sum();
        assert!((area - (100.0 - 8.0)).abs() < 1e-4);
        let w = voxelize(&[b], r, 4, &table());
        assert_eq!(w.voxels, (2 * 4) * (4 * 4) * 4);
    }
}
