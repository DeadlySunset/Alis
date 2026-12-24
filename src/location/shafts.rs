//! Light shafts falling through the canopy along the sun direction: additive crossed quads
//! with alpha fading toward both ends and both edges. No screen-space pass.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use super::{Autoplay, SUN_FROM, SUN_TO};

/// Where each shaft meets the ground (x, z), its width and strength.
const SHAFTS: [(f32, f32, f32, f32); 7] = [
    (-1.3, 3.2, 0.9, 0.55),
    (1.4, 0.6, 1.3, 0.45),
    (-0.4, -2.6, 0.8, 0.6),
    (2.5, 4.6, 0.7, 0.4),
    (-2.4, -0.4, 1.1, 0.4),
    (0.7, 6.4, 1.0, 0.35),
    (0.2, -4.4, 1.4, 0.5),
];
const LENGTH: f32 = 12.0;

#[derive(Component)]
pub(super) struct Shaft {
    width: f32,
    phase: f32,
}

/// Unit shaft: from y = 0 down to y = −1, x and z in [−0.5, 0.5] (two crossed quads).
fn mesh(rgb: [f32; 3]) -> Mesh {
    let (cols, rows) = ([-0.5f32, 0.0, 0.5], [0.0f32, -0.25, -0.8, -1.0]);
    let (col_a, row_a) = ([0.0f32, 1.0, 0.0], [0.0f32, 1.0, 0.8, 0.0]);
    let (mut pos, mut col, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for plane in 0..2 {
        let base = pos.len() as u32;
        for (r, y) in rows.iter().enumerate() {
            for (c, x) in cols.iter().enumerate() {
                pos.push(if plane == 0 { [*x, *y, 0.0] } else { [0.0, *y, *x] });
                nrm.push(if plane == 0 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] });
                col.push([rgb[0], rgb[1], rgb[2], col_a[c] * row_a[r]]);
            }
        }
        for r in 0..3u32 {
            for c in 0..2u32 {
                let i = base + r * 3 + c;
                idx.extend([i, i + 3, i + 1, i + 1, i + 3, i + 4]);
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx))
}

pub(super) fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let dir = (SUN_TO - SUN_FROM).normalize();
    let rotation = Quat::from_rotation_arc(Vec3::NEG_Y, dir);
    let unit = meshes.add(mesh([1.0, 0.78, 0.52]));
    for (i, &(x, z, width, strength)) in SHAFTS.iter().enumerate() {
        let material = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, strength * 0.13),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            double_sided: true,
            fog_enabled: false,
            ..default()
        });
        let ground = vec3(x, 0.0, z);
        commands.spawn((
            Shaft { width, phase: i as f32 * 1.9 },
            Mesh3d(unit.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(ground - dir * LENGTH).with_rotation(rotation).with_scale(vec3(width, LENGTH, width)),
        ));
    }
}

/// Shafts breathe slowly, as leaves move across the sun.
pub(super) fn shimmer(time: Res<Time>, auto: Option<Res<Autoplay>>, mut clock: Local<f32>, mut q: Query<(&Shaft, &mut Transform)>) {
    *clock += if auto.is_some() { 0.05 } else { time.delta_secs().min(0.05) };
    let t = *clock;
    for (s, mut tr) in &mut q {
        let k = 0.75 + 0.25 * (t * 0.5 + s.phase).sin() * (t * 0.31 + s.phase * 0.7).cos();
        tr.scale.x = s.width * k;
        tr.scale.z = s.width * k;
    }
}
