//! ALIS entry point. Default scene: the first location (`location.rs`).
//! `ALIS_SCENE=foundation` shows the stage-0 procedural voxel test scene instead.
//!
//! `ALIS_SCREENSHOT=out.png cargo run` renders, saves one frame and exits.
//! `ALIS_AUTOPLAY=dir cargo run` plays the first walk and saves key frames.
//! `ALIS_FPS=1` logs the frame rate every 2 s.
//! F12 saves `screenshots/alis-<ms>.png` interactively.

mod forest;
mod location;
mod scene;
mod voxel;
mod walk;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

/// Frames to wait before an automatic capture, so pipelines have compiled.
const CAPTURE_AFTER_FRAMES: u32 = 90;

#[derive(Resource)]
struct AutoCapture(String);

fn main() -> AppExit {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "ALIS".into(),
            resolution: (1280, 720).into(),
            ..default()
        }),
        ..default()
    }))
    .add_systems(Update, screenshot_key);

    if std::env::var("ALIS_SCENE").as_deref() == Ok("foundation") {
        app.insert_resource(ClearColor(Color::srgb(0.05, 0.03, 0.09)))
            .insert_resource(GlobalAmbientLight { color: Color::srgb(0.55, 0.45, 0.85), brightness: 120.0, ..default() })
            .add_systems(Startup, setup)
            .add_systems(Update, orbit);
    } else {
        app.add_plugins(location::ForestPlugin);
    }

    if std::env::var_os("ALIS_FPS").is_some() {
        app.add_systems(Update, log_fps);
    }
    if let Ok(path) = std::env::var("ALIS_SCREENSHOT") {
        app.insert_resource(AutoCapture(path))
            .add_systems(Update, auto_capture);
    }
    app.run()
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let palette: Vec<_> = scene::materials(&mut images)
        .into_iter()
        .map(|m| materials.add(m))
        .collect();
    for (mat, mesh) in scene::build_volume().meshes() {
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(palette[mat as usize].clone())));
    }

    // Cold moonlight.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.7, 0.75, 1.0),
            illuminance: 2500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-8.0, 20.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for (pos, color) in scene::GLOWS {
        commands.spawn((
            PointLight { color, intensity: 60_000.0, range: 14.0, shadow_maps_enabled: true, ..default() },
            Transform::from_translation(pos),
        ));
    }
    // A warm candle in front of the mirror arch.
    commands.spawn((
        PointLight { color: Color::srgb(1.0, 0.65, 0.35), intensity: 80_000.0, range: 16.0, ..default() },
        Transform::from_xyz(0.5, 2.0, -3.0),
    ));

    commands.spawn((
        Camera3d::default(),
        DistanceFog {
            color: Color::srgb(0.08, 0.05, 0.14),
            falloff: FogFalloff::Linear { start: 18.0, end: 55.0 },
            ..default()
        },
        Transform::from_xyz(16.0, 10.0, 18.0).looking_at(vec3(0.0, 3.0, -1.0), Vec3::Y),
    ));
}

/// Slow orbit, frozen in capture mode so screenshots are reproducible.
fn orbit(time: Res<Time>, auto: Option<Res<AutoCapture>>, mut cam: Single<&mut Transform, With<Camera3d>>) {
    if auto.is_some() {
        return;
    }
    let a = 0.85 + time.elapsed_secs() * 0.08;
    **cam = Transform::from_xyz(a.cos() * 24.0, 10.0, a.sin() * 24.0).looking_at(vec3(0.0, 3.0, -1.0), Vec3::Y);
}

fn screenshot_key(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, time: Res<Time>) {
    if keys.just_pressed(KeyCode::F12) {
        let _ = std::fs::create_dir_all("screenshots");
        let path = format!("screenshots/alis-{}.png", time.elapsed().as_millis());
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
}

fn auto_capture(mut commands: Commands, auto: Res<AutoCapture>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame != CAPTURE_AFTER_FRAMES {
        return;
    }
    info!("capturing {}", auto.0);
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(auto.0.clone()))
        .observe(|_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
            exit.write(AppExit::Success);
        });
}

/// `ALIS_FPS=1`: log the average frame rate and worst frame every 2 s.
fn log_fps(time: Res<Time>, mut acc: Local<(f32, u32, f32)>) {
    let dt = time.delta_secs();
    *acc = (acc.0 + dt, acc.1 + 1, acc.2.max(dt));
    if acc.0 >= 2.0 {
        info!("fps {:.1}, worst frame {:.1} ms", acc.1 as f32 / acc.0, acc.2 * 1000.0);
        *acc = (0.0, 0, 0.0);
    }
}
