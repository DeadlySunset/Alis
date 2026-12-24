//! The floating teapot pours into the porcelain cup on a loop; the flask floats in the infusion.

use std::f32::consts::TAU;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{Autoplay, Part, cuboids};

/// Body centre of the teapot in `forest.tsv` (its rotation pivot).
pub(super) const TEAPOT: Vec3 = vec3(-4.0, 2.05, 2.0);
/// Flask centre in `forest.tsv` (its float pivot).
pub(super) const POTION: Vec3 = vec3(-2.8, 1.04, 2.0);
/// Spout tip relative to the teapot centre, before tilting.
const SPOUT: Vec3 = vec3(0.89, 0.25, 0.0);
/// Infusion surface height inside the cup.
const SURFACE: f32 = 0.98;
const TILT: f32 = -0.62;
const CYCLE: f32 = 12.0;
/// Shifts the loop so the autoplay "cup" frame lands mid-pour.
const OFFSET: f32 = 8.4;

#[derive(Component)]
pub(super) struct Stream;

pub(super) fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let tea = LinearRgba::from(Color::srgb_u8(0x5f, 0xae, 0x98));
    commands.spawn((
        Stream,
        NotShadowCaster,
        Mesh3d(meshes.add(cuboids([([0.0; 3], [1.0; 3], [1.0; 4])], Vec3::ZERO))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.37, 0.68, 0.6, 0.8),
            emissive: tea * 0.6,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.2,
            ..default()
        })),
        Transform::from_scale(Vec3::ZERO),
        Visibility::Hidden,
    ));
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Tilt of the teapot (radians, negative = spout down) at loop time `p` in [0, CYCLE).
fn tilt(p: f32) -> f32 {
    TILT * match p {
        p if p < 5.0 => 0.0,
        p if p < 6.5 => smooth((p - 5.0) / 1.5),
        p if p < 9.5 => 1.0 + 0.04 * ((p - 6.5) * 5.0).sin(),
        p if p < 11.0 => 1.0 - smooth((p - 9.5) / 1.5),
        _ => 0.0,
    }
}

pub(super) fn pour(
    time: Res<Time>,
    auto: Option<Res<Autoplay>>,
    mut clock: Local<f32>,
    mut parts: Query<(&Part, &mut Transform), Without<Stream>>,
    stream: Single<(&mut Transform, &mut Visibility), With<Stream>>,
) {
    *clock += if auto.is_some() { 0.05 } else { time.delta_secs().min(0.05) };
    let t = *clock;
    let p = (t + OFFSET).rem_euclid(CYCLE);
    let angle = tilt(p);
    let pouring = angle < TILT * 0.75;
    let hover = vec3(0.0, 0.04 * (t * 1.3).sin(), 0.02 * (t * 0.7).cos());
    let lean = Quat::from_rotation_z(angle) * Quat::from_rotation_x(0.04 * (t * 0.9).sin());

    // The flask bobs harder while tea falls into the cup.
    let stir = if pouring { 2.2 } else { 1.0 };
    let drift = vec3(0.1 * (t * 0.4).cos(), 0.022 * stir * (t * 1.7).sin(), 0.1 * (t * 0.4).sin());
    let rock = Quat::from_rotation_y(t * 0.25)
        * Quat::from_rotation_z(0.1 * stir * (t * 1.1).sin())
        * Quat::from_rotation_x(0.08 * stir * (t * 0.9 + 1.0).sin());

    for (part, mut tr) in &mut parts {
        match part.0 {
            "teapot" => {
                tr.translation = TEAPOT + hover;
                tr.rotation = lean;
            }
            "potion" => {
                tr.translation = POTION + drift;
                tr.rotation = rock;
            }
            _ => {}
        }
    }

    let (mut tr, mut vis) = stream.into_inner();
    *vis = if pouring { Visibility::Inherited } else { Visibility::Hidden };
    let tip = TEAPOT + hover + lean * SPOUT;
    let length = (tip.y - SURFACE).max(0.05);
    let wobble = 1.0 + 0.15 * (t * 23.0).sin();
    tr.translation = vec3(tip.x + 0.02, SURFACE + length / 2.0, tip.z);
    tr.scale = vec3(0.045 * wobble, length, 0.045 * wobble);
    tr.rotation = Quat::from_rotation_y((t * 3.0).rem_euclid(TAU));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spout_pours_into_the_cup() {
        let tip = TEAPOT + Quat::from_rotation_z(TILT) * SPOUT;
        // Inside the cup's opening (centre −2.8, inner radius ≈ 0.65) and above the infusion.
        assert!((tip.x - POTION.x).abs() < 0.6, "tip x {}", tip.x);
        assert!(tip.y > SURFACE + 0.3, "tip y {}", tip.y);
        // Level at rest, fully tilted mid-pour.
        assert_eq!(tilt(1.0), 0.0);
        assert!((tilt(8.0) - TILT).abs() < 0.05);
    }
}
