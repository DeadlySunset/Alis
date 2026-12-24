//! Wind-driven ground plants: stems, flowers, mushrooms and tufts bend at their base.
//! The canopy stays static: swaying leaf boxes cast moving shadows and cut through each
//! other, which read as flicker across the trees.
//!
//! Every plant box is an entity on one shared unit cube with a per-colour material,
//! so Bevy batches them into a handful of instanced draws.
//! ponytail: CPU transforms (~1k plants); move to a vertex shader if foliage grows 10×.

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{Autoplay, GLOW, cuboids, srgb};
use crate::forest::Block;

#[derive(Component)]
pub(super) struct Sway {
    phase: f32,
    /// Bend in radians.
    amp: f32,
}

/// Ground plants: thin boxes (stems, petals, mushrooms, tufts). All boxes of one plant share x, z.
pub(super) fn sways(b: &Block) -> bool {
    b.group == "grove" && b.size[0] < 0.6 && b.size[2] < 0.6
}

pub(super) fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, blocks: &[Block]) {
    let cube = meshes.add(cuboids([([0.0; 3], [1.0; 3], [1.0; 4])], Vec3::ZERO));
    let mut palette: HashMap<[u8; 3], Handle<StandardMaterial>> = HashMap::new();
    let mut material = |c: [u8; 3]| {
        palette
            .entry(c)
            .or_insert_with(|| {
                let glow = GLOW.iter().find(|(g, _)| *g == c).map_or(0.0, |(_, k)| *k);
                materials.add(StandardMaterial {
                    base_color: srgb(c),
                    emissive: LinearRgba::from(srgb(c)) * glow,
                    perceptual_roughness: 0.85,
                    ..default()
                })
            })
            .clone()
    };

    let key = |b: &Block| ((b.centre[0] * 1000.0).round() as i32, (b.centre[2] * 1000.0).round() as i32);
    let mut plants: HashMap<(i32, i32), Vec<&Block>> = HashMap::new();
    for b in blocks.iter().filter(|b| sways(b)) {
        plants.entry(key(b)).or_default().push(b);
    }
    for parts in plants.values() {
        let base = vec3(parts[0].centre[0], 0.0, parts[0].centre[2]);
        let height = parts.iter().map(|b| b.centre[1] + b.size[1] / 2.0).fold(0.1, f32::max);
        commands
            .spawn((
                Sway { phase: base.x * 0.7 + base.z * 0.4, amp: 0.05 + 0.05 * height.min(1.0) },
                Transform::from_translation(base),
                Visibility::default(),
            ))
            .with_children(|plant| {
                for b in parts {
                    // Tiny moving shadows cost a draw per cascade and only add shimmer.
                    plant.spawn((
                        NotShadowCaster,
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(material(b.srgb)),
                        Transform::from_translation(Vec3::from(b.centre) - base).with_scale(Vec3::from(b.size)),
                    ));
                }
            });
    }
}

pub(super) fn sway(time: Res<Time>, auto: Option<Res<Autoplay>>, mut clock: Local<f32>, mut q: Query<(&Sway, &mut Transform)>) {
    *clock += if auto.is_some() { 0.05 } else { time.delta_secs().min(0.05) };
    let t = *clock;
    // Slow gusts on top of a steady breeze from −Z (through the door toward the player).
    let gust = 0.6 + 0.4 * (t * 0.21).sin() * (t * 0.13 + 1.0).sin();
    for (s, mut tr) in &mut q {
        let w = (t * 1.4 + s.phase).sin() * gust;
        tr.rotation = Quat::from_rotation_x(s.amp * (w + 0.35 * gust))
            * Quat::from_rotation_z(s.amp * 0.5 * (t * 1.1 + s.phase * 1.9).sin());
    }
}
