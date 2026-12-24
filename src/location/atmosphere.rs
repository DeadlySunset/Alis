//! Reusable soft discs and hinged voxel wings for the Bevy clearing.
use super::{Anim, Autoplay, LAMPS, Stage, Walk, cuboids};
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
enum Kind {
    Fog, Lamp, Cap, Firefly, Pollen, Threshold, Wing { bird: bool, side: f32 },
}

#[derive(Component)]
pub(super) struct Drift {
    home: Vec3,
    phase: f32,
    kind: Kind,
}

// A radial alpha ramp. No texture assets, screen passes or per-mote lights.
fn disc(rgb: [f32; 3], strength: f32) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for i in 0..16 {
        for j in 0..5 {
            let corners = [(0,0),(0,1),(1,1),(0,0),(1,1),(1,0)];
            for &(a, r) in &corners[..if j == 0 { 3 } else { 6 }] {
                let t = (i+a) as f32 * TAU / 16.0;
                let u = (j+r) as f32 / 5.0;
                positions.push([u*t.cos(), u*t.sin(), 0.0]);
                colors.push([rgb[0], rgb[1], rgb[2], strength*(1.0-u).powi(3)]);
            }
        }
    }
    let count = positions.len();
    debug_assert_eq!(count, 16 * 9 * 3);
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 0.0, 1.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn wing(bird: bool) -> Mesh {
    let dark = [0.038,0.023,0.085,1.0];
    let violet = [0.56,0.29,0.94,1.0];
    let mint = [0.38,1.0,0.87,1.0];
    let mut parts = vec![([0.0,0.0,0.0],[0.018,0.019,0.105],dark)];
    if bird {
        parts.extend([
            ([0.0,0.0,0.0],[0.06,0.06,0.21],dark),
            ([0.0,0.02,-0.1],[0.065,0.06,0.065],dark),
            ([0.09,0.0,0.0],[0.18,0.025,0.105],dark),
            ([0.209,0.0,0.045],[0.112,0.019,0.068],dark),
            ([0.0,0.0,0.13],[0.083,0.02,0.08],dark),
        ]);
    } else {
        parts.extend([
            ([0.048,0.0,-0.024],[0.09,0.012,0.066],violet),
            ([0.084,0.0,-0.062],[0.047,0.013,0.044],mint),
            ([0.039,0.0,0.035],[0.056,0.012,0.043],mint),
        ]);
    }
    cuboids(parts, Vec3::ZERO)
}

pub(super) fn seed(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    blocks: &[crate::forest::Block],
) {
    let mist = meshes.add(disc([0.40,0.43,0.68], 0.075));
    let amber = meshes.add(disc([1.0,0.49,0.12], 0.56));
    let jade = meshes.add(disc([0.12,1.0,0.77], 0.44));
    let spark = meshes.add(disc([1.0,0.91,0.29], 1.0));
    let petal = meshes.add(disc([1.0,0.78,0.91], 0.78));
    let wings = [meshes.add(wing(false)), meshes.add(wing(true))];
    // Billboards and mirrored (negative-scale) wings must not be back-face culled.
    let air = materials.add(StandardMaterial {
        unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, double_sided: true, ..default()
    });
    let solid = materials.add(StandardMaterial { unlit: true, cull_mode: None, double_sided: true, ..default() });
    let mut add = |home: Vec3, kind: Kind, phase: f32, mesh: &Handle<Mesh>| {
        let mat = if matches!(kind, Kind::Wing { .. }) { &solid } else { &air };
        commands.spawn((
            NotShadowCaster,
            Drift { home, kind, phase }, Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()),
            Transform::from_translation(home).with_scale(Vec3::splat(0.001)),
        ));
    };
    for (i, p) in LAMPS.into_iter().enumerate() {
        add(p, Kind::Lamp, i as f32, &amber);
    }
    for b in blocks.iter().filter(|b| b.group == "grove" && b.srgb == [150,255,235]
        && b.centre[0].abs() < 5.5 && b.centre[2].abs() < 8.0) {
        add(Vec3::from(b.centre), Kind::Cap, b.centre[0], &jade);
    }
    // Reproducible scatter for screenshot comparisons.
    let mut state = 245_u32;
    let mut rand = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.0
    };
    // Ground mist: many faint, roundish puffs at scattered depths, so no layer reads as a band.
    let mut fog_rand = {
        let mut s = 77_u32;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223); (s >> 8) as f32 / 16777216.0 }
    };
    for _ in 0..FOG_PUFFS {
        let p = vec3(fog_rand()*11.0-5.5, 0.05+fog_rand()*0.35, fog_rand()*19.0-10.0);
        add(p, Kind::Fog, fog_rand()*TAU, &mist);
    }
    for i in 0..128 {
        let p = vec3(rand()*9.0-4.5, 0.5+rand()*2.9, rand()*13.0-6.5);
        let phase = rand()*TAU;
        if i < 48 {
            add(p, Kind::Firefly, phase, &spark);
        } else if i < 112 {
            add(p, Kind::Pollen, phase, &petal);
        } else {
            add(vec3(p.x*0.19,p.y,-4.55), Kind::Threshold, phase, &amber);
        }
    }
    for (i, p) in [
        vec3(-2.75,1.3,1.45), vec3(2.4,0.86,2.1), vec3(-2.3,1.0,-2.4),
        vec3(2.1,1.6,-3.3), vec3(-3.2,0.82,4.0),
        vec3(0.0,3.8,-3.7), vec3(0.0,4.18,-5.7), vec3(0.0,3.65,-6.5),
    ].into_iter().enumerate() {
        let bird = i >= 5;
        for side in [-1.0,1.0] {
            add(p, Kind::Wing { bird, side }, i as f32 * 1.7, &wings[bird as usize]);
        }
    }
}

const FIREFLY_REACH: f32 = 2.2;
const NEAR: f32 = 0.3;
const FOG_PUFFS: usize = 34;

pub(super) fn drift(
    time: Res<Time>, mut clock: Local<f32>, auto: Option<Res<Autoplay>>,
    walk: Res<Walk>, anim: Res<Anim>, mut effects: Query<(&Drift, &mut Transform, &mut Visibility)>,
) {
    *clock += if auto.is_some() { 0.05 } else { time.delta_secs().min(0.05) };
    let t = *clock;
    let face = Quat::from_euler(EulerRot::YXZ, -walk.yaw, -walk.pitch, 0.0);
    let toward_eye = face * Vec3::Z;
    let eye = vec3(walk.x, super::EYE_HEIGHT, walk.z);
    for (fx, mut tr, mut vis) in &mut effects {
        let a = fx.phase;
        let u = a + t * 0.56;
        tr.translation = fx.home;
        tr.rotation = face;
        let r = match fx.kind {
            Kind::Fog => {
                let v = a + t * 0.07;
                tr.translation += vec3(0.9*(v*0.8).sin(), 0.06*(v*1.3).cos(), 0.5*v.cos());
                // Face the eye around Y only, so the puffs don't tilt with the view.
                tr.rotation = Quat::from_rotation_y(-walk.yaw);
                let size = 2.2 + 0.9 * (a*3.1).sin().abs();
                // Thin out as the player walks into a puff instead of filling the screen.
                let near = ((tr.translation.distance(eye) - 0.5) / 2.5).clamp(0.0, 1.0);
                tr.scale = vec3(size*1.5, size*0.6, 1.0) * near.max(0.02);
                *vis = if near <= 0.0 { Visibility::Hidden } else { Visibility::Inherited };
                continue;
            }
            Kind::Lamp | Kind::Cap => {
                let lamp = matches!(fx.kind, Kind::Lamp);
                tr.translation += toward_eye * if lamp { 0.38 } else { 0.29 };
                (if lamp { 1.65 } else { 0.85 }) * (1.0+0.045*(2.5*t+a).sin())
            }
            Kind::Firefly => {
                tr.translation += vec3(0.49*u.cos(),0.28*(1.6*u).sin(),0.58*u.sin());
                // Shy of the player: scatter away within reach and flare up as they flee.
                let away = tr.translation - eye;
                let near = (1.0 - away.length() / FIREFLY_REACH).max(0.0);
                tr.translation += away.normalize_or_zero() * near * near * 1.4;
                (0.045 + 0.105*(0.5+0.5*(t*(1.25+a*0.14)+a).sin()).powi(2)) * (1.0 + 1.6 * near)
            }
            Kind::Pollen => {
                tr.translation += vec3(0.46*u.sin(),0.39*(u*0.7).cos(),0.25*u.cos());
                0.034 + 0.013*u.sin()
            }
            Kind::Threshold => {
                let k = (a+t*0.39).fract();
                tr.translation.y = k*3.2;
                tr.translation.x += 0.12*u.sin();
                0.001 + anim.door * 0.19 * (k*TAU*0.5).sin()
            }
            Kind::Wing { bird, side } => {
                let mut size = 1.0;
                let (heading, flap) = if bird {
                    let k = (t*0.041 + (a-8.5)*0.024 + 0.04).fract();
                    size = (k.min(1.0-k)*16.0).clamp(0.001,1.0);
                    tr.translation += vec3(26.0*k-7.5, 0.48*(k*TAU).sin(), 0.38*u.sin());
                    (-TAU*0.25, 0.15+0.52*(t*13.0+a).sin())
                } else {
                    let lift = if walk.stage >= Stage::WatchAwake { 0.38 } else { 0.0 };
                    tr.translation += vec3(0.57*u.cos(),lift+0.21*(2.7*u).sin(),0.57*u.sin());
                    (u+TAU*0.5, 0.62+0.59*(t*24.0+a).sin())
                };
                tr.rotation = Quat::from_rotation_y(heading) * Quat::from_rotation_z(side*flap);
                tr.scale = vec3(side,1.0,1.0) * size;
                continue;
            }
        };
        // A mote at the eye is hidden, never shrunk to ~0: a near-singular transform put
        // NaNs in the HDR target, which bloom then spread over the whole frame.
        let distance = tr.translation.distance(eye);
        *vis = if distance < NEAR || r < 0.005 { Visibility::Hidden } else { Visibility::Inherited };
        tr.scale = Vec3::splat(r.max(0.01) * ((distance - NEAR) * 2.0).clamp(0.05, 1.0));
    }
}
