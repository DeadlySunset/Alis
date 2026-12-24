//! Stage 0 test scene: every voxel and every texel is generated here, no external assets.
//! Motif: a Looking-Glass chessboard, a gothic lancet arch holding a mirror,
//! a twisted violet tree and glowing mushrooms.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::voxel::{Mat, Volume};

const OBSIDIAN: Mat = 0;
const IVORY: Mat = 1;
const STONE: Mat = 2;
const BARK: Mat = 3;
const LEAF: Mat = 4;
const STEM: Mat = 5;
const GLOW_CAP: Mat = 6;
const MIRROR: Mat = 7;

/// Deterministic integer hash → [0, 1).
fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65536.0
}

pub fn build_volume() -> Volume {
    let mut v = Volume::default();

    // Chessboard of 3×3 squares.
    for x in -12..12_i32 {
        for z in -12..12_i32 {
            let dark = (x.div_euclid(3) + z.div_euclid(3)) % 2 == 0;
            v.set(ivec3(x, -1, z), if dark { OBSIDIAN } else { IVORY });
        }
    }

    // Equilateral (lancet) arch: each side is an arc centred on the opposite springer.
    let (half, spring, r) = (4_i32, 7_i32, 8.0_f32);
    for z in -7..=-6 {
        for x in -half..=half {
            for y in 0..=spring + 8 {
                let pillar = x.abs() == half && y < spring;
                let c = if x <= 0 { half } else { -half } as f32;
                let d = ((x as f32 - c).powi(2) + ((y - spring) as f32).powi(2)).sqrt();
                let ring = y >= spring && (d - r).abs() < 0.75;
                let inside = (x.abs() < half && y < spring) || (y >= spring && d < r - 0.75);
                if pillar || ring {
                    v.set(ivec3(x, y, z), STONE);
                } else if inside && z == -6 {
                    v.set(ivec3(x, y, z), MIRROR);
                }
            }
        }
    }

    // Twisted tree.
    let base = ivec3(6, 0, 3);
    let mut top = Vec3::ZERO;
    for y in 0..11 {
        let off = vec3((y as f32 * 0.55).sin() * 1.4, 0.0, (y as f32 * 0.4).cos() * 0.8);
        top = base.as_vec3() + off + Vec3::Y * y as f32;
        for dx in 0..2 {
            for dz in 0..2 {
                v.set(top.round().as_ivec3() + ivec3(dx, 0, dz), BARK);
            }
        }
    }
    for (i, crown) in [top + vec3(0.5, 1.5, 0.5), top + vec3(-2.5, 0.0, 1.0), top + vec3(2.0, -1.0, -1.5)]
        .into_iter()
        .enumerate()
    {
        let rad = 3.4 - i as f32 * 0.6;
        let c = crown.round().as_ivec3();
        let n = rad.ceil() as i32;
        for p in (-n..=n).flat_map(|x| (-n..=n).flat_map(move |y| (-n..=n).map(move |z| ivec3(x, y, z)))) {
            let q = c + p;
            let jitter = hash(q.x, q.y, q.z) * 1.2;
            if (p.as_vec3().length() + jitter) < rad + 0.4 {
                v.set(q, LEAF);
            }
        }
    }

    // Glowing mushrooms: stem + domed cap.
    for (at, h, rad) in [(ivec3(-7, 0, 4), 4, 2.6_f32), (ivec3(-9, 0, -2), 6, 3.2), (ivec3(-4, 0, 8), 2, 1.6)] {
        for y in 0..h {
            v.set(at + IVec3::Y * y, STEM);
        }
        let n = rad.ceil() as i32;
        for x in -n..=n {
            for z in -n..=n {
                for y in 0..=n {
                    let d = vec3(x as f32, y as f32 * 1.6, z as f32).length();
                    if d < rad + 0.3 && !(y == 0 && d < rad - 1.0) {
                        v.set(at + ivec3(x, h + y, z), GLOW_CAP);
                    }
                }
            }
        }
    }
    v
}

/// Light anchors for the mushroom caps (world positions, colour).
pub const GLOWS: [(Vec3, Color); 3] = [
    (vec3(-6.5, 3.5, 4.5), Color::srgb(0.3, 0.9, 1.0)),
    (vec3(-8.5, 5.5, -1.5), Color::srgb(0.3, 0.9, 1.0)),
    (vec3(-3.5, 1.8, 8.5), Color::srgb(0.6, 1.0, 0.9)),
];

fn texture(f: impl Fn(i32, i32) -> [f32; 3]) -> Image {
    const N: i32 = 16;
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let [r, g, b] = f(x, y);
            data.extend([r, g, b].map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8));
            data.push(255);
        }
    }
    let mut img = Image::new(
        Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::nearest();
    img
}

fn tint(base: [f32; 3], k: f32) -> [f32; 3] {
    base.map(|c| c * k)
}

pub fn materials(images: &mut Assets<Image>) -> Vec<StandardMaterial> {
    let mut tex = |f: &dyn Fn(i32, i32) -> [f32; 3]| Some(images.add(texture(f)));
    let n = |x, y, s| hash(x, y, s);
    vec![
        // OBSIDIAN: black-violet glass with faint veins.
        StandardMaterial {
            base_color_texture: tex(&|x, y| tint([0.10, 0.06, 0.16], 0.8 + 0.4 * n(x, y, 1) + if (x + y * 2) % 11 == 0 { 0.8 } else { 0.0 })),
            perceptual_roughness: 0.25,
            reflectance: 0.6,
            ..default()
        },
        // IVORY: pale bone with speckles.
        StandardMaterial {
            base_color_texture: tex(&|x, y| tint([0.86, 0.82, 0.74], 0.85 + 0.15 * n(x, y, 2))),
            perceptual_roughness: 0.6,
            ..default()
        },
        // STONE: blue-grey ashlar bricks.
        StandardMaterial {
            base_color_texture: tex(&|x, y| {
                let mortar = y % 8 == 0 || (x + if y / 8 % 2 == 0 { 0 } else { 8 }) % 16 == 0;
                if mortar { [0.12, 0.12, 0.15] } else { tint([0.36, 0.38, 0.46], 0.75 + 0.3 * n(x, y, 3)) }
            }),
            perceptual_roughness: 0.9,
            ..default()
        },
        // BARK: near-black plum with vertical grooves.
        StandardMaterial {
            base_color_texture: tex(&|x, y| tint([0.22, 0.12, 0.14], if x % 4 == 0 { 0.5 } else { 0.8 + 0.3 * n(x, y / 3, 4) })),
            perceptual_roughness: 0.95,
            ..default()
        },
        // LEAF: violet foliage with teal glints.
        StandardMaterial {
            base_color_texture: tex(&|x, y| if n(x, y, 5) > 0.92 { [0.3, 0.8, 0.75] } else { tint([0.36, 0.16, 0.48], 0.6 + 0.5 * n(x, y, 6)) }),
            perceptual_roughness: 0.7,
            ..default()
        },
        // STEM: pale lilac flesh.
        StandardMaterial {
            base_color_texture: tex(&|x, y| tint([0.78, 0.72, 0.82], 0.85 + 0.15 * n(x, y, 7))),
            perceptual_roughness: 0.8,
            ..default()
        },
        // GLOW_CAP: bioluminescent cyan with pale spots.
        StandardMaterial {
            base_color_texture: tex(&|x, y| if n(x / 3, y / 3, 8) > 0.8 { [0.95, 0.95, 1.0] } else { tint([0.1, 0.55, 0.7], 0.8 + 0.3 * n(x, y, 9)) }),
            emissive: LinearRgba::rgb(0.2, 1.6, 2.2),
            perceptual_roughness: 0.5,
            ..default()
        },
        // MIRROR: polished silver with a faint lilac shimmer.
        StandardMaterial {
            base_color: Color::srgb(0.85, 0.85, 0.92),
            metallic: 1.0,
            perceptual_roughness: 0.08,
            emissive: LinearRgba::rgb(0.08, 0.06, 0.14),
            ..default()
        },
    ]
}
