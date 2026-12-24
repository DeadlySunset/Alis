//! First location, "Forest of Forgotten Names": geometry from `forest.tsv`, rules from `walk.rs`.
//!
//! `ALIS_AUTOPLAY=<dir>` plays the reference walkthrough through the real systems and saves
//! `start.png`, `cup.png`, `watch.png`, `open.png`, `crossed.png` into `<dir>`, then exits.

mod atmosphere;
mod falling;
mod hud;
mod mist;
mod teapot;
mod vegetation;

use std::collections::HashMap;
use std::f32::consts::PI;
use std::path::PathBuf;

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::light::{CascadeShadowConfigBuilder, VolumetricFog, VolumetricLight};
use bevy::camera::Hdr;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

use crate::forest;
use alis::world::blocks::BlockTable;
use alis::world::render::{WorldRenderPlugin, WorldUploads, camera_requirements, upload};
use alis::world::voxelize::{MetreBox, Region, voxelize};
use mcrs_minecraft_render_frame::WorldLight;
use crate::voxel::cuboids;
use crate::walk::{Beat, EYE_HEIGHT, Input, Stage, WALKTHROUGH, Walk};

const LILAC_FOG: Color = Color::srgb(0.36, 0.37, 0.57);
const DOOR_HINGE: Vec3 = vec3(-0.875, 1.62, -5.0);
const WATCH_CENTRE: Vec3 = vec3(3.55, 1.25, -0.56);
/// Door leaf swings toward the player, away from the walkway.
const DOOR_OPEN: f32 = -1.75;
/// Emissive palette: mushrooms, mushroom caps, lamp glass / portal, amethyst flask, its neck.
const GLOW: [([u8; 3], f32); 5] = [
    ([0x66, 0xff, 0xda], 0.9),
    ([0x96, 0xff, 0xeb], 0.9),
    ([0xff, 0xbd, 0x66], 5.0),
    ([0xb0, 0x7c, 0xff], 1.6),
    ([0xd9, 0xb8, 0xff], 1.2),
];
const GOLD: [u8; 3] = [0xdc, 0x9c, 0x49];
/// Lamp positions from the generator (x, y, z).
/// Low sun behind the door: light position and aim.
const SUN_FROM: Vec3 = vec3(-4.0, 14.0, -18.0);
const SUN_TO: Vec3 = vec3(0.0, 0.0, 2.0);
const LAMPS: [Vec3; 4] = [vec3(-2.6, 3.45, 3.0), vec3(-3.0, 2.8, -2.0), vec3(2.5, 3.6, -4.0), vec3(3.0, 3.3, 5.0)];

/// The part of the clearing whose ground lives in mc.rs sections (stage 1): the walkway.
const MCRS_GROUND: Region = Region { min: [-5.5, -7.5], max: [5.5, 9.5] };

/// Voxels per metre of the mc.rs world, or `None` with `ALIS_RENDER=bevy` (the previous,
/// all-Bevy path, kept until the mc.rs one is verified). `ALIS_VOXEL=4|8`, default 8.
fn mcrs_voxels() -> Option<u32> {
    if std::env::var("ALIS_RENDER").as_deref() == Ok("bevy") {
        return None;
    }
    Some(std::env::var("ALIS_VOXEL").ok().and_then(|v| v.parse().ok()).filter(|n| [2, 4, 8, 16].contains(n)).unwrap_or(8))
}

#[derive(Resource, Clone, Copy)]
struct McrsWorld {
    per_metre: u32,
}

pub struct ForestPlugin;

impl Plugin for ForestPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(LILAC_FOG))
            .insert_resource(GlobalAmbientLight { color: Color::srgb(0.62, 0.64, 0.83), brightness: 535.0, ..default() })
            .init_resource::<Walk>()
            .init_resource::<Anim>()
            .add_systems(Startup, setup)
            .add_systems(Update, (control, animate, show, atmosphere::drift).chain())
            .add_systems(Update, (vegetation::sway, falling::fall, mist::drift, hud::fade, teapot::pour));
        if let Some(per_metre) = mcrs_voxels() {
            let sky = LILAC_FOG.to_srgba();
            app.insert_resource(McrsWorld { per_metre }).add_plugins(WorldRenderPlugin {
                per_metre,
                sky: [sky.red, sky.green, sky.blue],
                fog: (5.0, 29.0),
                light: WorldLight {
                    ambient: [0.14, 0.12, 0.2, 1.0],
                    sky_light: [0.6, 0.6, 0.8, 1.0],
                    block_light: [1.0, 0.78, 0.5, 1.0],
                    world_darkness: 0.0,
                },
            });
        }
        if let Ok(dir) = std::env::var("ALIS_AUTOPLAY") {
            app.insert_resource(Autoplay { dir: dir.into(), cue: 0, done: 0, pending: false })
                .add_systems(Update, autoplay.before(control));
        }
    }
}

#[derive(Resource, Default)]
struct Anim {
    door: f32,
    hands: f32,
}

#[derive(Component)]
struct Part(&'static str);

#[derive(Component)]
struct Prompt;

#[derive(Component)]
struct PortalLight;

fn srgb(c: [u8; 3]) -> Color {
    Color::srgb_u8(c[0], c[1], c[2])
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
    mcrs: Option<Res<McrsWorld>>,
    world_uploads: Option<Res<WorldUploads>>,
) {
    let blocks = forest::load().unwrap_or_else(|line| panic!("forest.tsv: malformed line {line}"));
    atmosphere::seed(&mut commands, &mut meshes, &mut materials, &blocks);
    vegetation::spawn(&mut commands, &mut meshes, &mut materials, &blocks);
    falling::spawn(&mut commands, &mut meshes, &mut materials);
    mist::spawn(&mut commands, &mut images);
    teapot::spawn(&mut commands, &mut meshes, &mut materials);

    // Partition by (group, material kind) so animated groups stay separate entities.
    #[derive(Hash, PartialEq, Eq, Clone, Copy)]
    enum Kind {
        Plain,
        Gold,
        Glow(usize),
    }
    let mut parts: HashMap<(&'static str, Kind), Vec<_>> = HashMap::new();
    // Stage 1: the walkway ground goes to mc.rs sections; Bevy keeps the rest of it.
    let mut ground = Vec::new();
    let mut clipped = Vec::new();
    let blocks: Vec<forest::Block> = blocks
        .into_iter()
        .filter(|b| {
            if mcrs.is_none() || b.group != "floor" {
                return true;
            }
            let m = MetreBox { centre: b.centre, size: b.size, srgb: b.srgb };
            let inside = MCRS_GROUND.contains(b.centre[0] - b.size[0] / 2.0, b.centre[2] - b.size[2] / 2.0)
                && MCRS_GROUND.contains(b.centre[0] + b.size[0] / 2.0 - 1e-4, b.centre[2] + b.size[2] / 2.0 - 1e-4);
            let touches = !MCRS_GROUND.outside(&m).iter().any(|p| p.size == m.size);
            if touches {
                ground.push(m);
            }
            if !inside && touches {
                clipped.extend(MCRS_GROUND.outside(&m).into_iter().map(|p| forest::Block { group: b.group, centre: p.centre, size: p.size, srgb: p.srgb }));
            }
            !touches
        })
        .collect();
    let blocks: Vec<forest::Block> = blocks.into_iter().chain(clipped).collect();
    if let (Some(mcrs), Some(world_uploads)) = (mcrs.as_deref(), world_uploads.as_deref()) {
        match BlockTable::load() {
            Ok(table) => {
                let world = voxelize(&ground, MCRS_GROUND, mcrs.per_metre, &table);
                let stats = upload(&world, &table, &world_uploads.0);
                info!("mc.rs world: {stats:?}");
            }
            Err(e) => error!("ALIS block table: {e:?}"),
        }
    }

    for b in blocks.iter().filter(|b| !vegetation::sways(b)) {
        let kind = match GLOW.iter().position(|(c, _)| *c == b.srgb) {
            Some(i) => Kind::Glow(i),
            None if b.srgb == GOLD => Kind::Gold,
            None => Kind::Plain,
        };
        // sRGB hex → linear vertex colour (Bevy shades in linear space).
        let rgba = LinearRgba::from(srgb(b.srgb)).to_f32_array();
        parts.entry((b.group, kind)).or_default().push((b.centre, b.size, rgba));
    }

    let plain = materials.add(StandardMaterial { perceptual_roughness: 0.92, ..default() });
    let unlit = materials.add(StandardMaterial { unlit: true, ..default() });
    let gold = materials.add(StandardMaterial { metallic: 0.7, perceptual_roughness: 0.38, ..default() });
    let glow: Vec<_> = GLOW
        .iter()
        .map(|(c, k)| {
            materials.add(StandardMaterial {
                emissive: LinearRgba::from(srgb(*c)) * *k,
                perceptual_roughness: 0.6,
                ..default()
            })
        })
        .collect();

    for ((group, kind), boxes) in parts {
        let pivot = match group {
            "door" => DOOR_HINGE,
            "minute" | "hour" => WATCH_CENTRE,
            "teapot" => teapot::TEAPOT,
            "potion" => teapot::POTION,
            _ => Vec3::ZERO,
        };
        let material = match kind {
            Kind::Plain => plain.clone(),
            Kind::Gold => gold.clone(),
            Kind::Glow(i) => glow[i].clone(),
        };
        let (mesh, material) = if group == "portal" { (portal_glow(&boxes), unlit.clone()) } else { (cuboids(boxes, pivot), material) };
        commands.spawn((Part(group), Mesh3d(meshes.add(mesh)), MeshMaterial3d(material), Transform::from_translation(pivot)));
    }

    // Warm low sun from behind the door, casting the forest's shadows.
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.8, 0.66), illuminance: 2650.0, shadow_maps_enabled: true, ..default() },
        // Tight cascades over the walkable clearing: sharper, steadier tree shadows.
        // Shines through the mist: the canopy's shadow map carves the light shafts.
        VolumetricLight,
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 7.0, maximum_distance: 32.0, ..default() }.build(),
        Transform::from_translation(SUN_FROM).looking_at(SUN_TO, Vec3::Y),
    ));
    for at in LAMPS {
        commands.spawn((
            PointLight { color: Color::srgb(1.0, 0.72, 0.4), intensity: 72_000.0, range: 7.0, ..default() },
            Transform::from_translation(at),
        ));
    }
    commands.spawn((
        PortalLight,
        PointLight { color: Color::srgb(1.0, 0.7, 0.4), intensity: 0.0, range: 10.0, shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(0.0, 1.7, -5.6),
    ));

    let camera = commands.spawn((
        Camera3d::default(),
        // HDR target so emissive caps, lamps and the portal bloom softly.
        Hdr,
        Bloom { intensity: 0.22, ..Bloom::NATURAL },
        VolumetricFog { ambient_color: Color::srgb(0.55, 0.55, 0.85), ambient_intensity: 0.06, step_count: 48, jitter: 0.6 },
        // The prototype's focal length 1.52 → vertical FOV ≈ 66.7°.
        Projection::Perspective(PerspectiveProjection { fov: 2.0 * (1.0f32 / 1.52).atan(), ..default() }),
        DistanceFog { color: LILAC_FOG, falloff: FogFalloff::Linear { start: 5.0, end: 29.0 }, ..default() },
        Transform::default(),
    )).id();
    if mcrs.is_some() {
        commands.entity(camera).insert(camera_requirements());
    }

    let font = fonts.add(Font::from_bytes(include_bytes!("../assets/fonts/CormorantGaramond.ttf").to_vec()));
    let text = |size: f32| TextFont { font: font.clone().into(), font_size: size.into(), ..default() };
    let row = |pct: f32| Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        bottom: Val::Percent(pct),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let (title_colour, hint_colour) = (Color::srgb(1.0, 0.96, 0.85), Color::srgb(0.93, 0.93, 0.93));
    commands.spawn((row(93.0), children![(Text::new("A L I S   ·   ЛЕС ЗАБЫТЫХ ИМЁН"), text(16.0), TextColor(title_colour), hud::FadeAfter { delay: 6.0, base: title_colour })]));
    commands.spawn((
        row(11.0),
        children![(
            Node { padding: UiRect::axes(Val::Px(22.0), Val::Px(11.0)), ..default() },
            BackgroundColor(Color::srgba(0.086, 0.07, 0.15, 0.86)),
            children![(Prompt, Text::new(""), text(26.0), TextColor(Color::srgb(1.0, 0.96, 0.85)))],
        )],
    ));
    commands.spawn((
        row(4.0),
        children![(
            Text::new("W A S D   идти      мышь с зажатой кнопкой или ← →   осмотр      E   действие      R   заново"),
            text(17.0),
            TextColor(hint_colour),
            hud::FadeAfter { delay: 3.0, base: hint_colour },
        )],
    ));
}

/// The light beyond the door: a sunset seen through it, gold low, rose, then lilac high.
/// Slices of the portal box with HDR vertex colours, so bloom picks up the warm bottom.
fn portal_glow(boxes: &[([f32; 3], [f32; 3], [f32; 4])]) -> Mesh {
    const STOPS: [(f32, [f32; 3]); 4] = [(0.0, [3.2, 1.9, 0.7]), (0.35, [2.4, 1.15, 0.9]), (0.7, [1.5, 0.85, 1.4]), (1.0, [0.8, 0.7, 1.5])];
    let colour = |k: f32| {
        let i = STOPS.iter().rposition(|(at, _)| *at <= k).unwrap_or(0).min(STOPS.len() - 2);
        let ((a, ca), (b, cb)) = (STOPS[i], STOPS[i + 1]);
        let t = ((k - a) / (b - a)).clamp(0.0, 1.0);
        [0, 1, 2].map(|c| ca[c] + (cb[c] - ca[c]) * t)
    };
    const SLICES: usize = 16;
    let slices = boxes.iter().flat_map(|&(c, s, _)| {
        (0..SLICES).map(move |i| {
            let k = (i as f32 + 0.5) / SLICES as f32;
            let [r, g, b] = colour(k);
            ([c[0], c[1] - s[1] / 2.0 + s[1] * k, c[2]], [s[0], s[1] / SLICES as f32, s[2]], [r, g, b, 1.0])
        })
    });
    cuboids(slices.collect::<Vec<_>>(), Vec3::ZERO)
}

fn control(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    auto: Option<Res<Autoplay>>,
    mut walk: ResMut<Walk>,
    mut anim: ResMut<Anim>,
) {
    if auto.is_some() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *walk = Walk::default();
        *anim = Anim::default();
        return;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        walk.act();
    }
    if buttons.pressed(MouseButton::Left) {
        walk.look(motion.delta.x, motion.delta.y);
    }
    let axis = |pos: KeyCode, neg: KeyCode| keys.pressed(pos) as i8 as f32 - keys.pressed(neg) as i8 as f32;
    let input = Input {
        forward: axis(KeyCode::KeyW, KeyCode::KeyS),
        right: axis(KeyCode::KeyD, KeyCode::KeyA),
        turn: axis(KeyCode::ArrowRight, KeyCode::ArrowLeft),
    };
    walk.step(input, time.delta_secs());
}

/// Door swing and clock hands; both are derived from the quest stage.
fn animate(time: Res<Time>, auto: Option<Res<Autoplay>>, walk: Res<Walk>, mut anim: ResMut<Anim>) {
    // Autoplay advances in fixed 50 ms ticks so captures are reproducible.
    let dt = if auto.is_some() { 0.05 } else { time.delta_secs().min(0.05) };
    let target = if walk.stage >= Stage::DoorOpen { 1.0 } else { 0.0 };
    anim.door += (target - anim.door).clamp(-dt, dt) * 1.2;
    if walk.stage >= Stage::WatchAwake {
        anim.hands += dt;
    }
}

fn show(
    walk: Res<Walk>,
    anim: Res<Anim>,
    mut cam: Single<&mut Transform, With<Camera3d>>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility), Without<Camera3d>>,
    mut prompt: Single<&mut Text, With<Prompt>>,
    mut portal: Single<&mut PointLight, With<PortalLight>>,
) {
    **cam = Transform::from_xyz(walk.x, EYE_HEIGHT, walk.z)
        .with_rotation(Quat::from_euler(EulerRot::YXZ, -walk.yaw, -walk.pitch, 0.0));
    let ease = anim.door * anim.door * (3.0 - 2.0 * anim.door);
    for (part, mut t, mut vis) in &mut parts {
        match part.0 {
            "potion" => *vis = if walk.stage == Stage::Start { Visibility::Inherited } else { Visibility::Hidden },
            // Once stepped through, the light is around the player, not a slab at the eye.
            "portal" => *vis = if walk.stage == Stage::Crossed { Visibility::Hidden } else { Visibility::Inherited },
            "door" => t.rotation = Quat::from_rotation_y(DOOR_OPEN * ease),
            // Minute hand sweeps a turn every 4 s, hour hand twelve times slower.
            "minute" => t.rotation = Quat::from_rotation_z(-anim.hands * PI / 2.0),
            "hour" => t.rotation = Quat::from_rotation_z(-anim.hands * PI / 24.0),
            _ => {}
        }
    }
    portal.intensity = 250_000.0 * ease;
    if prompt.0 != walk.prompt() {
        prompt.0 = walk.prompt().into();
    }
}

#[derive(Resource)]
struct Autoplay {
    dir: PathBuf,
    /// Index into `script()`, steps done in the current cue, capture in flight.
    cue: usize,
    done: u32,
    pending: bool,
}

enum Cue {
    Beat(Beat),
    /// Wait until animations settle, then save `<name>.png`.
    Shot(&'static str),
}

/// Reference walkthrough plus a step back from the opened door to frame the passage.
fn script() -> Vec<Cue> {
    let step = |forward: f32, steps| Cue::Beat((Input { forward, ..default() }, false, steps));
    let mut cues = vec![Cue::Shot("start")];
    let turn = |turn: f32, steps| Cue::Beat((Input { turn, ..default() }, false, steps));
    // Up to the watch being woken, step back to frame its face, then return.
    // Beside the cup, glance left into it before taking the flask.
    cues.extend(WALKTHROUGH[..2].iter().map(|&b| Cue::Beat(b)));
    cues.extend([step(-1.0, 7), turn(-1.0, 6), Cue::Shot("cup"), turn(1.0, 6), step(1.0, 7)]);
    cues.extend(WALKTHROUGH[2..6].iter().map(|&b| Cue::Beat(b)));
    cues.extend([step(-1.0, 12), turn(1.0, 4), Cue::Shot("watch"), turn(-1.0, 4), step(1.0, 12)]);
    cues.extend(WALKTHROUGH[6..WALKTHROUGH.len() - 1].iter().map(|&b| Cue::Beat(b)));
    cues.extend([step(-1.0, 14), Cue::Shot("open"), step(1.0, 24), Cue::Shot("crossed")]);
    cues
}

const SETTLE_FRAMES: u32 = 90;

fn autoplay(mut commands: Commands, mut auto: ResMut<Autoplay>, mut walk: ResMut<Walk>, anim: Res<Anim>, mut exit: MessageWriter<AppExit>) {
    if auto.pending {
        return;
    }
    let script = script();
    let Some(cue) = script.get(auto.cue) else {
        info!("autoplay: final stage {:?}", walk.stage);
        exit.write(if walk.stage == Stage::Crossed { AppExit::Success } else { AppExit::error() });
        return;
    };
    match *cue {
        Cue::Beat((input, act, steps)) => {
            if act && auto.done == 0 {
                walk.act();
                info!("autoplay: E → {:?}", walk.stage);
            }
            walk.step(input, 0.05);
            auto.done += 1;
            if auto.done >= steps {
                (auto.cue, auto.done) = (auto.cue + 1, 0);
            }
        }
        Cue::Shot(name) => {
            let moving = anim.door > 0.0 && anim.door < 0.99;
            auto.done = if moving { 0 } else { auto.done + 1 };
            if auto.done >= SETTLE_FRAMES {
                let _ = std::fs::create_dir_all(&auto.dir);
                let path = auto.dir.join(format!("{name}.png"));
                info!("autoplay: capture {} at stage {:?} ({:.2}, {:.2})", path.display(), walk.stage, walk.x, walk.z);
                auto.pending = true;
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path)).observe(
                    |_: On<ScreenshotCaptured>, mut auto: ResMut<Autoplay>| auto.pending = false,
                );
                (auto.cue, auto.done) = (auto.cue + 1, 0);
            }
        }
    }
}
