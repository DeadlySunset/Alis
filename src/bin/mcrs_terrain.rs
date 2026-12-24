//! Hybrid render experiment: mc.rs's terrain renderer and Bevy meshes in one camera.
//!
//! The world is an ALIS block table on mc.rs paletted sections, meshed by mc.rs and drawn
//! by mc.rs's deferred renderer (no JAR). Bevy then draws, in the same camera and depth:
//! an opaque cube sunk into the floor and partly hidden by a pillar, a translucent orb in
//! front of a wall, an unlit emissive lantern and a spinning lit cube — under HDR, bloom,
//! volumetric fog and shadows.
//!
//! `ALIS_SCALE=1|4|8` voxels per metre (default 4). `ALIS_SCREENSHOT=out.png` saves a frame
//! and exits. Needs the fork's `HybridMeshes` (keeps Bevy's opaque pass, stores depth).

use std::num::NonZero;
use std::sync::Arc;
use std::time::Duration;

use alis::world::blocks::BlockTable;
use alis::world::mesh;
use alis::world::voxelize::{MetreBox, Region, voxelize};
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::{FogVolume, VolumetricFog, VolumetricLight};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::TextureUsages;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::window::WindowResolution;
use mcrs_minecraft_fog::FogRamp;
use mcrs_minecraft_render::{HybridMeshes, TerrainPlugin};
use mcrs_minecraft_render_frame::{CameraOrigin, WorldLight, WorldScale};
use mcrs_minecraft_render_sprites::SpriteBudget;
use mcrs_minecraft_render_terrain::{Budget, Upload, Uploads, WorldFog};

const SKY: [f32; 3] = [0.36, 0.37, 0.57];

fn scale() -> u32 {
    std::env::var("ALIS_SCALE").ok().and_then(|s| s.parse().ok()).filter(|n| [1, 2, 4, 8, 16].contains(n)).unwrap_or(4)
}

/// The test room in metres: floor, back wall, a pillar, a low step (ALIS colours).
fn room() -> Vec<MetreBox> {
    let b = |c: [f32; 3], s: [f32; 3], hex: u32| {
        let [_, r, g, bl] = hex.to_be_bytes();
        MetreBox { centre: c, size: s, srgb: [r, g, bl] }
    };
    vec![
        b([0.0, -0.25, 0.0], [8.0, 0.5, 8.0], 0x4c774c),
        b([0.0, 1.5, -3.0], [8.0, 3.0, 0.5], 0x8a7a88),
        b([1.0, 1.0, 0.5], [0.5, 2.0, 0.5], 0x44303f),
        b([-1.5, 0.125, 1.0], [2.0, 0.25, 1.5], 0x938593),
        b([-2.5, 0.5, -2.5], [0.5, 1.0, 0.5], 0xffbd66),
    ]
}

fn main() -> AppExit {
    let n = scale();
    let uploads = Uploads::default();
    let budget = Arc::new(Budget {
        quads: 1 << 18,
        models: 1 << 14,
        faces: 1 << 18,
        groups: 1 << 14,
        sections: 1 << 12,
        upload_time: Duration::from_millis(4),
        sprites: SpriteBudget { tint_size: [NonZero::<u32>::MIN.saturating_add(15); 2], upload: 32 << 20 },
    });
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window { title: format!("ALIS — hybrid mc.rs + Bevy, 1/{n} m"), resolution: WindowResolution::new(1280, 720), ..default() }),
        ..default()
    }))
    // Must exist before TerrainPlugin builds: keep Bevy's opaque pass and its bins.
    .insert_resource(HybridMeshes)
    .add_plugins(TerrainPlugin { budget, uploads: uploads.clone() })
    .insert_resource(WorldScale { blocks_per_unit: n as f32 })
    .insert_resource(ClearColor(Color::srgb(SKY[0], SKY[1], SKY[2])))
    .insert_resource(WorldFog { color: SKY, environmental: FogRamp { start: 18.0 * n as f32, end: 60.0 * n as f32, strength: 1.0 }, ..default() })
    .insert_resource(GlobalAmbientLight { color: Color::srgb(0.62, 0.64, 0.83), brightness: 400.0, ..default() })
    .add_systems(Startup, (scene, move || push_world(&uploads, n)))
    .add_systems(Update, spin)
    .add_systems(PostUpdate, sync_origin.after(TransformSystems::Propagate));
    app.sub_app_mut(RenderApp).insert_resource(WorldLight {
        ambient: [0.22, 0.2, 0.3, 1.0],
        sky_light: [0.9, 0.88, 1.0, 1.0],
        block_light: [1.0, 0.8, 0.55, 1.0],
        world_darkness: 0.0,
    });
    if let Ok(path) = std::env::var("ALIS_SCREENSHOT") {
        app.add_systems(Update, move |mut c: Commands, mut frames: Local<u32>| {
            *frames += 1;
            if *frames == 150 {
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

fn push_world(uploads: &Uploads, n: u32) {
    let table = BlockTable::load().expect("ALIS block table");
    let world = voxelize(&room(), Region { min: [-4.0, -4.0], max: [4.0, 4.0] }, n, &table);
    let meshed = mesh::mesh(&world, &table.catalog());
    info!(
        "1/{n} m: {} voxels in {} sections, voxelize {:?}, mesh {:?}, {} greedy quads",
        world.voxels,
        world.sections.len(),
        world.elapsed,
        meshed.elapsed,
        meshed.greedy_quads()
    );
    uploads.push(Upload::Sprites(table.sprites()));
    uploads.push(Upload::Geometry(mesh::placement(meshed)));
}

#[derive(Component)]
struct Spin;

fn scene(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        Camera3d { depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).into(), ..default() },
        // mc.rs output is display-referred and single-sampled.
        Msaa::Off,
        Tonemapping::None,
        Hdr,
        Bloom { intensity: 0.2, ..Bloom::NATURAL },
        VolumetricFog { ambient_intensity: 0.05, step_count: 48, ..default() },
        DistanceFog { color: Color::srgb(SKY[0], SKY[1], SKY[2]), falloff: FogFalloff::Linear { start: 18.0, end: 60.0 }, ..default() },
        Transform::from_xyz(3.2, 2.2, 5.2).looking_at(vec3(0.0, 0.6, -0.5), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 3000.0, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.85, 0.7), ..default() },
        VolumetricLight,
        Transform::from_xyz(-4.0, 8.0, -6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        FogVolume { density_factor: 0.25, fog_color: Color::srgb(0.6, 0.6, 0.85), ..default() },
        Transform::from_xyz(0.0, 2.0, 0.0).with_scale(vec3(10.0, 4.0, 10.0)),
    ));
    // Opaque, sunk 0.3 m into the floor and straddling the pillar's line of sight.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.8, 0.8, 0.8))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.85, 0.2, 0.25), perceptual_roughness: 0.5, ..default() })),
        Transform::from_xyz(0.6, 0.1, -0.3),
    ));
    // Translucent orb in front of the wall.
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.5).mesh().uv(32, 18))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgba(0.5, 0.8, 1.0, 0.4), alpha_mode: AlphaMode::Blend, ..default() })),
        Transform::from_xyz(-0.8, 1.2, -2.2),
    ));
    // Unlit emissive lantern core (blooms).
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.25, 0.25, 0.25))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::linear_rgb(6.0, 3.6, 1.4), unlit: true, ..default() })),
        Transform::from_xyz(-1.5, 0.5, 1.0),
    ));
    // Animated: spins on the step.
    commands.spawn((
        Spin,
        Mesh3d(meshes.add(Cuboid::new(0.4, 0.4, 0.4))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.95, 0.85, 0.5), metallic: 0.6, perceptual_roughness: 0.3, ..default() })),
        Transform::from_xyz(-2.0, 0.55, 0.8),
    ));
}

fn spin(time: Res<Time>, mut q: Query<&mut Transform, With<Spin>>) {
    for mut t in &mut q {
        t.rotation = Quat::from_euler(EulerRot::YXZ, time.elapsed_secs() * 1.2, 0.4, 0.3);
    }
}

/// The terrain projection uses the camera rotation plus `CameraOrigin` in blocks.
fn sync_origin(cam: Single<&GlobalTransform, With<Camera3d>>, scale: Res<WorldScale>, mut origin: ResMut<CameraOrigin>) {
    origin.set_if_neq(CameraOrigin::of(cam.translation().as_dvec3() * f64::from(scale.blocks_per_unit)));
}
