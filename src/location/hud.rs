//! Title and control hints stay until the player starts moving, then fade out.
//! R (back to the initial state) brings them back. The quest prompt never fades.

use bevy::prelude::*;

use crate::walk::Walk;

/// Seconds after the first step at which a line starts fading, and the fade length.
#[derive(Component)]
pub(super) struct FadeAfter {
    pub(super) delay: f32,
    pub(super) base: Color,
}

const FADE: f32 = 2.5;

pub(super) fn fade(
    time: Res<Time>,
    auto: Option<Res<super::Autoplay>>,
    walk: Res<Walk>,
    mut since: Local<f32>,
    mut q: Query<(&FadeAfter, &mut TextColor)>,
) {
    let dt = if auto.is_some() { 0.05 } else { time.delta_secs() };
    *since = if *walk == Walk::default() { 0.0 } else { *since + dt };
    for (f, mut c) in &mut q {
        let k = 1.0 - ((*since - f.delay) / FADE).clamp(0.0, 1.0);
        c.0 = f.base.with_alpha(f.base.alpha() * k * k * (3.0 - 2.0 * k));
    }
}
