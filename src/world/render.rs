//! mc.rs terrain renderer in hybrid mode for an ALIS camera.
//!
//! Adds mc.rs's `TerrainPlugin` with the fork's `HybridMeshes`, so the mc.rs world is drawn
//! first and Bevy meshes, transparency, volumetric fog and bloom follow in the same camera
//! and depth. The camera needs [`camera_requirements`].

use std::num::NonZero;
use std::sync::Arc;
use std::time::Duration;

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::TextureUsages;
use mcrs_minecraft_fog::FogRamp;
use mcrs_minecraft_render::{HybridMeshes, TerrainPlugin};
use mcrs_minecraft_render_frame::{CameraOrigin, WorldLight, WorldScale};
use mcrs_minecraft_render_sprites::SpriteBudget;
use mcrs_minecraft_render_terrain::{Budget, Upload, Uploads, WorldFog};

use super::blocks::BlockTable;
use super::mesh;
use super::voxelize::World;

/// Where the world's GPU uploads go.
#[derive(Resource, Clone)]
pub struct WorldUploads(pub Uploads);

pub struct WorldRenderPlugin {
    pub per_metre: u32,
    /// Sky/horizon colour (sRGB); also the world fog colour.
    pub sky: [f32; 3],
    /// Fog start and end in metres.
    pub fog: (f32, f32),
    pub light: WorldLight,
}

impl Plugin for WorldRenderPlugin {
    fn build(&self, app: &mut App) {
        let uploads = Uploads::default();
        let budget = Arc::new(Budget {
            quads: 1 << 20,
            models: 1 << 16,
            faces: 1 << 20,
            groups: 1 << 16,
            sections: 1 << 14,
            upload_time: Duration::from_millis(4),
            sprites: SpriteBudget { tint_size: [NonZero::<u32>::MIN.saturating_add(15); 2], upload: 32 << 20 },
        });
        let n = self.per_metre as f32;
        // Must be present before TerrainPlugin builds: keeps Bevy's opaque pass and bins.
        app.insert_resource(HybridMeshes)
            .add_plugins(TerrainPlugin { budget, uploads: uploads.clone() })
            .insert_resource(WorldUploads(uploads))
            .insert_resource(WorldScale { blocks_per_unit: n })
            .insert_resource(WorldFog {
                color: self.sky,
                environmental: FogRamp { start: self.fog.0 * n, end: self.fog.1 * n, strength: 1.0 },
                ..default()
            })
            .add_systems(PostUpdate, sync_origin.after(TransformSystems::Propagate));
        // mc.rs's sky plugin normally writes this; without it the lightmap stays black.
        app.sub_app_mut(RenderApp).insert_resource(self.light);
    }
}

/// What a camera needs to show the mc.rs world: single-sampled, no tonemapping (mc.rs
/// output is display-referred), and a depth texture the deferred passes can sample.
pub fn camera_requirements() -> (Camera3d, Msaa, Tonemapping) {
    (
        Camera3d { depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).into(), ..default() },
        Msaa::Off,
        Tonemapping::None,
    )
}

/// The terrain projection uses the camera rotation plus `CameraOrigin` in blocks.
fn sync_origin(cam: Single<&GlobalTransform, With<Camera3d>>, scale: Res<WorldScale>, mut origin: ResMut<CameraOrigin>) {
    origin.set_if_neq(CameraOrigin::of(cam.translation().as_dvec3() * f64::from(scale.blocks_per_unit)));
}

/// Statistics of one world build, for the scale study.
#[derive(Debug, Clone, Copy)]
pub struct BuildStats {
    pub per_metre: u32,
    pub voxels: u64,
    pub sections: usize,
    pub voxelize: Duration,
    pub mesh: Duration,
    pub greedy_quads: usize,
    pub groups: usize,
    /// GPU bytes of the uploaded geometry (quads, model words, faces, groups).
    pub gpu_bytes: usize,
}

/// Mesh `world` with mc.rs and queue it, with the block sprites, for the terrain renderer.
pub fn upload(world: &World, table: &BlockTable, uploads: &Uploads) -> BuildStats {
    let meshed = mesh::mesh(world, &table.catalog());
    let stats = BuildStats {
        per_metre: world.per_metre,
        voxels: world.voxels,
        sections: world.sections.len(),
        voxelize: world.elapsed,
        mesh: meshed.elapsed,
        greedy_quads: meshed.greedy_quads(),
        groups: meshed.groups(),
        gpu_bytes: meshed.greedy_quads() * 8
            + meshed.model_quads() * 48
            + meshed.meshes.iter().map(|m| m.faces.len() * 12).sum::<usize>()
            + meshed.groups() * 20,
    };
    uploads.push(Upload::Sprites(table.sprites()));
    uploads.push(Upload::Geometry(mesh::placement(meshed)));
    stats
}
