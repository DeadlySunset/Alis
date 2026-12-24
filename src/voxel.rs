//! Sparse voxel volume and a face-culled mesher.
//! ponytail: HashMap volume + per-face quads, no greedy merge / AO. Swap for
//! section storage (16³ palettes) and a greedy mesher when scenes grow past ~100k voxels.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use mcrs_voxel::BlockPos;

/// Unit-cube faces: outward normal and CCW corners.
const FACES: [(IVec3, [Vec3; 4]); 6] = [
    (IVec3::X, [vec3(1., 0., 1.), vec3(1., 0., 0.), vec3(1., 1., 0.), vec3(1., 1., 1.)]),
    (IVec3::NEG_X, [vec3(0., 0., 0.), vec3(0., 0., 1.), vec3(0., 1., 1.), vec3(0., 1., 0.)]),
    (IVec3::Y, [vec3(0., 1., 1.), vec3(1., 1., 1.), vec3(1., 1., 0.), vec3(0., 1., 0.)]),
    (IVec3::NEG_Y, [vec3(0., 0., 0.), vec3(1., 0., 0.), vec3(1., 0., 1.), vec3(0., 0., 1.)]),
    (IVec3::Z, [vec3(0., 0., 1.), vec3(1., 0., 1.), vec3(1., 1., 1.), vec3(0., 1., 1.)]),
    (IVec3::NEG_Z, [vec3(1., 0., 0.), vec3(0., 0., 0.), vec3(0., 1., 0.), vec3(1., 1., 0.)]),
];

/// Index into the scene's material palette. Own ids, not Minecraft block states.
pub type Mat = u8;

#[derive(Default)]
pub struct Volume {
    pub voxels: HashMap<BlockPos, Mat>,
}

impl Volume {
    pub fn set(&mut self, p: IVec3, m: Mat) {
        self.voxels.insert(p.into(), m);
    }

    pub fn filled(&self, p: IVec3) -> bool {
        self.voxels.contains_key(&p.into())
    }

    /// One mesh per material; faces touching any filled voxel are culled.
    pub fn meshes(&self) -> HashMap<Mat, Mesh> {
        const UV: [[f32; 2]; 4] = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];

        #[derive(Default)]
        struct Buf {
            pos: Vec<[f32; 3]>,
            nrm: Vec<[f32; 3]>,
            uv: Vec<[f32; 2]>,
            idx: Vec<u32>,
        }
        let mut bufs: HashMap<Mat, Buf> = HashMap::new();
        for (p, &m) in &self.voxels {
            let p = **p;
            for (dir, corners) in FACES {
                if self.filled(p + dir) {
                    continue;
                }
                let b = bufs.entry(m).or_default();
                let base = b.pos.len() as u32;
                for (c, uv) in corners.iter().zip(UV) {
                    b.pos.push((p.as_vec3() + *c).to_array());
                    b.nrm.push(dir.as_vec3().to_array());
                    b.uv.push(uv);
                }
                b.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
        bufs.into_iter()
            .map(|(m, b)| {
                let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, b.pos)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, b.nrm)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, b.uv)
                    .with_inserted_indices(Indices::U32(b.idx));
                (m, mesh)
            })
            .collect()
    }
}

/// Merge axis-aligned boxes (centre, full size, linear RGBA) into one vertex-coloured
/// mesh, positioned relative to `origin`. Used for non-grid geometry such as the forest.
pub fn cuboids(boxes: impl IntoIterator<Item = ([f32; 3], [f32; 3], [f32; 4])>, origin: Vec3) -> Mesh {
    let (mut pos, mut nrm, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, (c, s, rgba)) in boxes.into_iter().enumerate() {
        // Inflate each box by a different 1–8 mm so coplanar faces of touching boxes
        // never share a depth (z-fighting flickers as the camera moves).
        let grow = 0.001 * (1 + i % 8) as f32;
        let (c, s) = (Vec3::from(c) - origin, Vec3::from(s) + grow);
        for (dir, corners) in FACES {
            let base = pos.len() as u32;
            for k in corners {
                pos.push((c + (k - 0.5) * s).to_array());
                nrm.push(dir.as_vec3().to_array());
                col.push(rgba);
            }
            idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_faces_are_culled() {
        let mut v = Volume::default();
        v.set(IVec3::ZERO, 0);
        v.set(IVec3::X, 0);
        let mesh = &v.meshes()[&0];
        // Two cubes side by side: 10 visible faces, 4 vertices each.
        assert_eq!(mesh.count_vertices(), 40);
    }
}
