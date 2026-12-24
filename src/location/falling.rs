//! Leaves and petals tumbling slowly from the canopy onto the clearing, looping forever.

use std::f32::consts::TAU;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{Autoplay, cuboids, srgb};

const COLOURS: [[u8; 3]; 6] = [
    [0x42, 0x68, 0x4a],
    [0x4c, 0x77, 0x4c],
    [0x30, 0x60, 0x52],
    [0xef, 0x85, 0xa4],
    [0xeb, 0x67, 0x8d],
    [0xff, 0xb1, 0xc6],
];
const COUNT: usize = 70;
const TOP: f32 = 7.5;

#[derive(Component)]
pub(super) struct Fall {
    x: f32,
    z: f32,
    speed: f32,
    phase: f32,
}

pub(super) fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let flake = meshes.add(cuboids([([0.0; 3], [1.0; 3], [1.0; 4])], Vec3::ZERO));
    let mats: Vec<_> = COLOURS
        .iter()
        .map(|&c| materials.add(StandardMaterial { base_color: srgb(c), perceptual_roughness: 0.8, double_sided: true, cull_mode: None, ..default() }))
        .collect();
    let mut state = 7_u32;
    let mut rand = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / 16_777_216.0
    };
    for i in 0..COUNT {
        let petal = i % 3 == 0;
        let size = if petal { vec3(0.055, 0.01, 0.05) } else { vec3(0.085, 0.01, 0.065) };
        commands.spawn((
            NotShadowCaster,
            Fall { x: rand() * 9.0 - 4.5, z: rand() * 15.0 - 7.5, speed: 0.22 + rand() * 0.22, phase: rand() * TAU },
            Mesh3d(flake.clone()),
            MeshMaterial3d(mats[if petal { 3 + i % 3 } else { i % 3 }].clone()),
            Transform::from_scale(size),
        ));
    }
}

pub(super) fn fall(time: Res<Time>, auto: Option<Res<Autoplay>>, mut clock: Local<f32>, mut q: Query<(&Fall, &mut Transform)>) {
    *clock += if auto.is_some() { 0.05 } else { time.delta_secs().min(0.05) };
    let t = *clock;
    for (f, mut tr) in &mut q {
        // Height loops from TOP to the ground; each flake starts at its own point of the loop.
        let y = TOP - (t * f.speed + f.phase / TAU * TOP).rem_euclid(TOP);
        let u = t * 0.9 + f.phase;
        tr.translation = vec3(f.x + 0.35 * u.sin() + 0.15 * (u * 2.3).sin(), y.max(0.01), f.z + 0.25 * (u * 0.7).cos());
        tr.rotation = Quat::from_euler(EulerRot::XYZ, 0.9 * (u * 1.7).sin(), u, 0.7 * (u * 1.3).cos());
    }
}
