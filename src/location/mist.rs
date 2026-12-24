//! Volumetric twilight mist over the clearing.
//!
//! One fog volume with a procedural 3D density texture: dense near the ground, thin
//! higher up, broken into slow drifting wisps. The sun (a `VolumetricLight`) shining
//! through the canopy turns the thin upper haze into light shafts.
//! Raymarched in volume space, so it never cuts against the ground or the billboards.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::FogVolume;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::Autoplay;

/// Volume box: the clearing and the forest walls around it, 8 m tall.
const CENTRE: Vec3 = vec3(0.0, 4.0, -1.0);
const SIZE: Vec3 = vec3(34.0, 8.0, 34.0);
/// Density texture resolution (x, y, z); y spans the full volume height.
const RES: (u32, u32, u32) = (48, 32, 48);
/// Mist thickness scale near the ground, in metres.
const GROUND: f32 = 0.9;

fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65536.0
}

/// Smooth value noise, tiling with `period` cells on x and z.
fn noise(p: Vec3, period: i32) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let s = f * f * (3.0 - 2.0 * f);
    let at = |dx: i32, dy: i32, dz: i32| {
        let wrap = |v: f32, d: i32| (v as i32 + d).rem_euclid(period);
        hash(wrap(i.x, dx), i.y as i32 + dy, wrap(i.z, dz))
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = lerp(at(0, 0, 0), at(1, 0, 0), s.x);
    let x10 = lerp(at(0, 1, 0), at(1, 1, 0), s.x);
    let x01 = lerp(at(0, 0, 1), at(1, 0, 1), s.x);
    let x11 = lerp(at(0, 1, 1), at(1, 1, 1), s.x);
    lerp(lerp(x00, x10, s.y), lerp(x01, x11, s.y), s.z)
}

fn density() -> Image {
    let (w, h, d) = RES;
    let mut data = Vec::with_capacity((w * h * d) as usize);
    for z in 0..d {
        for y in 0..h {
            for x in 0..w {
                let height = (y as f32 + 0.5) / h as f32 * SIZE.y;
                let p = vec3(x as f32, y as f32 * 0.5, z as f32) / 6.0;
                // Two octaves of wisps; the period keeps the texture tiling as it scrolls.
                let wisps = 0.65 * noise(p, (w / 6) as i32) + 0.35 * noise(p * 2.0, (w / 3) as i32);
                let ground = (-height / GROUND).exp();
                let haze = 0.05 + 0.03 * (-height / 4.0).exp();
                let v = ground * (0.25 + 1.1 * wisps).min(1.0) + haze * (0.5 + wisps);
                data.push((v.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
    }
    let mut image = Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: d },
        TextureDimension::D3,
        data,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    // Wrap sideways so the drift can scroll forever; clamp vertically so the dense
    // ground layer never bleeds into the top of the volume.
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

#[derive(Component)]
pub(super) struct Mist;

pub(super) fn spawn(commands: &mut Commands, images: &mut Assets<Image>) {
    commands.spawn((
        Mist,
        FogVolume {
            fog_color: Color::srgb(0.62, 0.6, 0.86),
            density_factor: 0.32,
            density_texture: Some(images.add(density())),
            absorption: 0.18,
            scattering: 0.42,
            scattering_asymmetry: 0.62,
            light_tint: Color::srgb(1.0, 0.86, 0.7),
            ..default()
        },
        Transform::from_translation(CENTRE).with_scale(SIZE),
    ));
}

/// The mist creeps along the breeze (from the door toward the player) and slowly sideways.
pub(super) fn drift(time: Res<Time>, auto: Option<Res<Autoplay>>, mut clock: Local<f32>, mut fog: Single<&mut FogVolume, With<Mist>>) {
    *clock += if auto.is_some() { 0.05 } else { time.delta_secs().min(0.05) };
    let t = *clock;
    fog.density_texture_offset = vec3(0.004 * t + 0.01 * (t * 0.05).sin(), 0.0, -0.007 * t);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mist_is_dense_low_and_thin_high() {
        let image = density();
        let (w, h, _) = RES;
        let data = image.data.as_ref().unwrap();
        let layer = |y: u32| (0..w).map(|x| data[(y * w + x) as usize] as f32).sum::<f32>() / w as f32;
        assert!(layer(0) > 4.0 * layer(h / 2), "ground {} vs mid {}", layer(0), layer(h / 2));
        assert!(layer(h - 1) > 0.0, "the haze above must stay for light shafts");
    }
}
