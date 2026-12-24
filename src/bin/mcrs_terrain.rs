//! ALIS → mc.rs terrain renderer adapter (no client JAR, no Minecraft data).
//!
//! Own block catalog (`BlockInfo`) + procedural sprites → mc.rs mesher (`mesh_section`)
//! → mc.rs deferred renderer (`TerrainPlugin` + `Uploads`).
//!
//! `ALIS_TERRAIN=block` (default) draws one block, `ALIS_TERRAIN=chunk` a 16³ test section.
//! `ALIS_SCREENSHOT=out.png` saves a frame after warm-up and exits.
//!
//! Separate binary on purpose: mc.rs's `TerrainPlugin` replaces Bevy's opaque pass,
//! so `bevy_pbr` meshes of the main app cannot share its camera.

use std::num::NonZero;
use std::time::Duration;

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::TextureUsages;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::window::WindowResolution;

use mcrs_minecraft_core::CardinalLight;
use mcrs_minecraft_fog::FogRamp;
use mcrs_minecraft_mesh::Scratch;
use mcrs_minecraft_mesh_block::block::BlockInfo;
use mcrs_minecraft_mesh_block::cube_face::CubeFace;
use mcrs_minecraft_mesh_block::smooth_light::{LightState, SmoothLight};
use mcrs_minecraft_mesh_block::uv_orientation::UvOrientation;
use mcrs_minecraft_mesh_format::pass::Pass;
use mcrs_minecraft_mesh_format::tint::Tint;
use mcrs_minecraft_mesh_format::{Draw, DrawKind};
use mcrs_minecraft_render::TerrainPlugin;
use mcrs_minecraft_render_frame::{CameraOrigin, WorldLight};
use mcrs_minecraft_render_layout::{SectionDesc, SpriteEntry};
use mcrs_minecraft_render_sprites::{AtlasUpdate, STILL, SpriteBudget, SpriteUpload};
use mcrs_minecraft_render_terrain::{Budget, Placement, Upload, Uploads, WorldFog};
use mcrs_minecraft_volume::{Access, BlockVolume, DenseSection, LightVolume, Unavailable, Volume};
use mcrs_voxel::{BlockPos, BlockStateId, BoundingBox, SectionPos};

const LILAC: [f32; 3] = [0.54, 0.51, 0.69];
const SPRITE: u32 = 16;

/// ALIS block ids (indices into `catalog()`); 0 is air.
const IVORY: u16 = 1;
const OBSIDIAN: u16 = 2;
const MOSS: u16 = 3;
const BARK: u16 = 4;
const GLOW: u16 = 5;

fn main() -> AppExit {
    let uploads = Uploads::default();
    let budget = std::sync::Arc::new(Budget {
        quads: 1 << 16,
        models: 1 << 14,
        faces: 1 << 16,
        groups: 1 << 12,
        sections: 1 << 10,
        // Zero here would mean nothing is ever uploaded.
        upload_time: Duration::from_millis(2),
        sprites: SpriteBudget { tint_size: [NonZero::<u32>::MIN.saturating_add(15); 2], upload: 16 << 20 },
    });
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "ALIS — mc.rs terrain".into(),
            resolution: WindowResolution::new(1280, 720),
            ..default()
        }),
        ..default()
    }))
    .add_plugins(TerrainPlugin { budget, uploads: uploads.clone() })
    .insert_resource(WorldFog {
        color: LILAC,
        environmental: FogRamp { start: 18.0, end: 60.0, strength: 1.0 },
        ..default()
    })
    .add_systems(Startup, (camera, move || push_scene(&uploads)))
    .add_systems(PostUpdate, sync_origin);
    // mc.rs's sky plugin normally writes this; without it the lightmap stays black.
    app.sub_app_mut(RenderApp).insert_resource(WorldLight {
        ambient: [0.18, 0.16, 0.24, 1.0],
        sky_light: [0.95, 0.9, 1.0, 1.0],
        block_light: [1.0, 0.8, 0.55, 1.0],
        world_darkness: 0.0,
    });
    if let Ok(path) = std::env::var("ALIS_SCREENSHOT") {
        app.add_systems(Update, move |mut c: Commands, mut n: Local<u32>| {
            *n += 1;
            if *n == 120 {
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone())).observe(
                    |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                        exit.write(AppExit::Success);
                    },
                );
            }
        });
    }
    app.run()
}

fn camera(mut commands: Commands) {
    let chunk = std::env::var("ALIS_TERRAIN").as_deref() == Ok("chunk");
    let (eye, at) = if chunk { (vec3(26.0, 17.0, 28.0), vec3(8.0, 3.0, 8.0)) } else { (vec3(10.6, 10.2, 11.4), vec3(8.5, 8.5, 8.5)) };
    commands.spawn((
        Camera3d {
            depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).into(),
            ..default()
        },
        Msaa::Off,
        Tonemapping::None,
        Transform::from_translation(eye).looking_at(at, Vec3::Y),
    ));
}

/// The terrain projection uses the camera rotation plus `CameraOrigin`, not its translation.
fn sync_origin(cam: Single<&Transform, With<Camera3d>>, mut origin: ResMut<CameraOrigin>) {
    origin.set_if_neq(CameraOrigin::of(cam.translation.as_dvec3()));
}

fn hash(x: u32, y: u32, s: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65536.0
}

/// Procedural 16×16 sprites, sRGB-authored bytes (mc.rs lights in gamma space).
fn sprite(id: u16, x: u32, y: u32) -> [f32; 3] {
    let n = hash(x, y, id as u32);
    let k = |c: [f32; 3], f: f32| c.map(|v| v * f);
    match id {
        IVORY => k([0.93, 0.88, 0.80], 0.86 + 0.14 * n),
        OBSIDIAN => k([0.16, 0.10, 0.24], if (x + 2 * y) % 11 == 0 { 2.2 } else { 0.8 + 0.4 * n }),
        MOSS => if n > 0.9 { [0.42, 0.62, 0.38] } else { k([0.19, 0.38, 0.31], 0.7 + 0.5 * n) },
        BARK => k([0.27, 0.16, 0.24], if x % 4 == 0 { 0.55 } else { 0.85 + 0.3 * hash(x, y / 3, 9) }),
        _ => if hash(x / 3, y / 3, 7) > 0.75 { [0.85, 1.0, 0.95] } else { k([0.40, 1.0, 0.85], 0.8 + 0.2 * n) },
    }
}

/// One layer per ALIS block, full box-filtered mip chain down to 1×1.
fn sprites() -> SpriteUpload {
    let ids = [IVORY, OBSIDIAN, MOSS, BARK, GLOW];
    let mut level: Vec<Vec<[f32; 3]>> = ids
        .iter()
        .map(|&id| (0..SPRITE * SPRITE).map(|i| sprite(id, i % SPRITE, i / SPRITE)).collect())
        .collect();
    let mut mips = Vec::new();
    let mut size = SPRITE;
    loop {
        mips.push(
            level.iter().flatten().flat_map(|c| [c[0], c[1], c[2]].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8).into_iter().chain([255])).collect(),
        );
        if size == 1 {
            break;
        }
        let half = size / 2;
        level = level
            .iter()
            .map(|l| {
                (0..half * half)
                    .map(|i| {
                        let (x, y) = (i % half * 2, i / half * 2);
                        let at = |dx, dy| l[((y + dy) * size + x + dx) as usize];
                        let s = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                        [0, 1, 2].map(|c| s.iter().map(|p| p[c]).sum::<f32>() / 4.0)
                    })
                    .collect()
            })
            .collect();
        size = half;
    }
    SpriteUpload {
        atlases: vec![AtlasUpdate { size: SPRITE, layers: ids.len() as u32, first: 0, mips }],
        table_from: 0,
        table: (0..ids.len() as u32).map(|layer| SpriteEntry { array_layer: layer, animation: STILL }).collect(),
        animations: Vec::new(),
    }
}

fn catalog() -> Vec<BlockInfo> {
    let cube = |sprite: u16, emission: u8| BlockInfo {
        cube: Some([CubeFace { sprite, pass: Pass::Solid as u8, tint: Tint::None, uv: UvOrientation::IDENTITY, emission }; 6]),
        occludes: true,
        sturdy: 0x3f,
        light: LightState {
            occlusion_shade: 0.2,
            solid_render: true,
            light_dampening: 15,
            full_collision: true,
            emission,
            emissive: emission > 0,
        },
        ambient_occlusion: emission == 0,
        ..default()
    };
    // Sprite index = block id - 1 (layer order of `sprites()`).
    vec![BlockInfo::default(), cube(0, 0), cube(1, 0), cube(2, 0), cube(3, 0), cube(4, 15)]
}

/// A single 16³ section of ALIS block ids at section (0,0,0), fully sky-lit.
struct Section(Box<[BlockStateId; 4096]>);

impl Volume for Section {
    fn bounds(&self) -> BoundingBox {
        SectionPos::new(0, 0, 0).blocks()
    }
    fn access(&self, at: SectionPos) -> Access {
        if at == SectionPos::new(0, 0, 0) { Access::Read } else { Access::Outside }
    }
}

impl BlockVolume for Section {
    type Section<'a> = DenseSection<'a>;
    fn section(&self, at: SectionPos) -> Result<DenseSection<'_>, Unavailable> {
        self.access(at).check_read()?;
        Ok(DenseSection(&self.0))
    }
}

impl LightVolume for Section {
    fn light(&self, _: BlockPos) -> Result<u8, Unavailable> {
        Ok(0x0f) // block light 0, sky light 15
    }
}

fn section(pick: impl Fn(i32, i32, i32) -> u16) -> Section {
    let mut blocks = Box::new([BlockStateId::AIR; 4096]);
    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                if let Some(id) = BlockStateId::checked(pick(x, y, z), catalog().len()) {
                    blocks[(y * 256 + z * 16 + x) as usize] = id;
                }
            }
        }
    }
    Section(blocks)
}

/// Looking-Glass test section: chessboard, a bark column, an arch and a glowing block.
fn chunk(x: i32, y: i32, z: i32) -> u16 {
    let board = if (x / 2 + z / 2) % 2 == 0 { OBSIDIAN } else { IVORY };
    match (x, y, z) {
        (_, 0, _) => board,
        (_, 1, _) if (x - 3).pow(2) + (z - 12).pow(2) < 6 => MOSS,
        (3, 1..=8, 12) => BARK,
        (2..=4, 9..=10, 11..=13) => MOSS,
        (5 | 10, 1..=6, 4) => IVORY,
        (5..=10, 7, 4) => IVORY,
        (7..=8, 8, 4) => IVORY,
        (12, 1, 10) | (8, 1, 9) => GLOW,
        _ => 0,
    }
}

fn push_scene(uploads: &Uploads) {
    uploads.push(Upload::Sprites(sprites()));
    let world = if std::env::var("ALIS_TERRAIN").as_deref() == Ok("chunk") {
        section(chunk)
    } else {
        section(|x, y, z| if (x, y, z) == (8, 8, 8) { IVORY } else { 0 })
    };
    let (sec, slot) = ([0, 0, 0], 0u32);
    let mesh = Scratch::default().mesh_section(&world, &catalog(), sec, slot, SmoothLight::On, CardinalLight::Default);
    info!("mc.rs mesher: {} greedy quads, {} model words, {} groups", mesh.greedy.len(), mesh.models.len(), mesh.groups.len());
    // One section at arena offset 0: groups are contiguous, ordered by DrawKind.
    let mut first = 0;
    let draws = DrawKind::ALL
        .iter()
        .zip(&mesh.draws)
        .map(|(&kind, d)| {
            let draw = Draw { kind, first_group: first, group_count: d.group_count, quad_count: d.quad_count };
            first += d.group_count;
            draw
        })
        .collect();
    uploads.push(Upload::Geometry(Placement {
        quads: (0, mesh.greedy),
        vertices: (0, mesh.models),
        faces: (0, mesh.faces),
        sections: (u64::from(slot) * size_of::<SectionDesc>() as u64, vec![SectionDesc { section: sec, scale: 1, face_base: 0 }]),
        groups: vec![(0, mesh.groups)],
        draws: Some(draws),
    }));
}
