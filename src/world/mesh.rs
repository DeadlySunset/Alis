//! Mesh an ALIS world with mc.rs's mesher and pack the result for mc.rs's terrain renderer.

use std::time::{Duration, Instant};

use mcrs_minecraft_core::CardinalLight;
use mcrs_minecraft_mesh::{Scratch, SectionMesh};
use mcrs_minecraft_mesh_block::block::BlockInfo;
use mcrs_minecraft_mesh_block::smooth_light::SmoothLight;
use mcrs_minecraft_mesh_format::{Draw, DrawKind, Group, QuadFormat};
use mcrs_minecraft_render_layout::SectionDesc;
use mcrs_minecraft_render_terrain::Placement;
use mcrs_minecraft_volume::{Access, BlockVolume, LightVolume, Unavailable, Volume};
use mcrs_minecraft_volume_paletted::{PalettedSection, SparseVolume};
use mcrs_voxel::{BlockPos, BoundingBox, SectionPos};
use rayon::prelude::*;

use super::voxelize::World;

/// The world as the mesher reads it. Light is uniform full sky light until stage 3
/// (mc.rs light engine) fills real sky/block light.
struct Lit<'a>(&'a SparseVolume);

impl Volume for Lit<'_> {
    fn bounds(&self) -> BoundingBox {
        self.0.bounds()
    }
    fn access(&self, at: SectionPos) -> Access {
        self.0.access(at)
    }
}

impl BlockVolume for Lit<'_> {
    type Section<'a> = PalettedSection<'a> where Self: 'a;
    fn section(&self, at: SectionPos) -> Result<PalettedSection<'_>, Unavailable> {
        self.0.section(at)
    }
}

impl LightVolume for Lit<'_> {
    fn light(&self, _: BlockPos) -> Result<u8, Unavailable> {
        Ok(0x0f)
    }
}

pub struct Meshed {
    pub meshes: Vec<SectionMesh>,
    pub elapsed: Duration,
}

impl Meshed {
    pub fn greedy_quads(&self) -> usize {
        self.meshes.iter().map(|m| m.greedy.len()).sum()
    }
    pub fn model_quads(&self) -> usize {
        self.meshes.iter().map(SectionMesh::model_quads).sum()
    }
    pub fn groups(&self) -> usize {
        self.meshes.iter().map(|m| m.groups.len()).sum()
    }
}

/// Mesh every non-empty section; slot `i` is the i-th section of the result.
pub fn mesh(world: &World, catalog: &[BlockInfo]) -> Meshed {
    let started = Instant::now();
    let lit = Lit(&world.volume);
    // Sections mesh independently: one mc.rs scratch per worker thread.
    let meshes = world
        .sections
        .par_iter()
        .enumerate()
        .map_init(Scratch::new, |scratch, (slot, s)| {
            scratch.mesh_section(&lit, catalog, [s.x, s.y, s.z], slot as u32, SmoothLight::On, CardinalLight::Default)
        })
        .collect();
    Meshed { meshes, elapsed: started.elapsed() }
}

/// One upload holding every section at arena offset 0: the groups of all sections are
/// regrouped by draw kind (each kind's groups must be contiguous), and every group's
/// `quad_base` is shifted to its section's place in the shared quad buffers.
pub fn placement(meshed: Meshed) -> Placement {
    let mut buckets: [Vec<Group>; DrawKind::COUNT] = Default::default();
    let (mut greedy, mut models, mut faces, mut sections) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut model_base = 0u32;
    for mesh in meshed.meshes {
        let quad_base = greedy.len() as u32;
        sections.push(SectionDesc { section: mesh.section, scale: 1, face_base: faces.len() as u32 });
        let mut first = 0usize;
        for ((kind, draw), bucket) in DrawKind::ALL.iter().zip(&mesh.draws).zip(&mut buckets) {
            let run = draw.group_count as usize;
            let base = if kind.format == QuadFormat::Greedy { quad_base } else { model_base };
            bucket.extend(mesh.groups.iter().skip(first).take(run).map(|g| Group { quad_base: g.quad_base + base, ..*g }));
            first += run;
        }
        model_base += mesh.model_quads() as u32;
        greedy.extend(mesh.greedy);
        models.extend(mesh.models);
        faces.extend(mesh.faces);
    }
    let mut groups = Vec::new();
    let draws = DrawKind::ALL
        .iter()
        .zip(buckets)
        .map(|(&kind, bucket)| {
            let draw = Draw {
                kind,
                first_group: groups.len() as u32,
                group_count: bucket.len() as u32,
                quad_count: bucket.iter().map(|g| g.quad_count).sum(),
            };
            groups.extend(bucket);
            draw
        })
        .collect();
    Placement {
        quads: (0, greedy),
        vertices: (0, models),
        faces: (0, faces),
        sections: (0, sections),
        groups: vec![(0, groups)],
        draws: Some(draws),
    }
}
