//! First-walk rules (no engine logic, only a Resource derive): cup → watch → white door → threshold.
//! Ported 1:1 from the reference prototype `tools/forest/ALIS.html`.

pub const EYE_HEIGHT: f32 = 1.59;
pub const START: (f32, f32) = (0.0, 7.0);
pub const START_PITCH: f32 = 0.07;
const SPEED: f32 = 3.4;
const TURN: f32 = 2.0;

/// Ordered quest states. `Crossed` is terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Start,
    HasPotion,
    WatchAwake,
    DoorOpen,
    Crossed,
}

#[derive(Clone, Copy, Debug, PartialEq, bevy::prelude::Resource)]
pub struct Walk {
    pub stage: Stage,
    pub x: f32,
    pub z: f32,
    /// Radians; 0 looks along −Z, positive turns right.
    pub yaw: f32,
    /// Radians; positive looks down.
    pub pitch: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub forward: f32,
    pub right: f32,
    pub turn: f32,
}

const CUP: (f32, f32, f32) = (-2.8, 2.0, 2.1);
const WATCH: (f32, f32, f32) = (3.55, -1.0, 2.9);
const DOOR: (f32, f32, f32) = (0.0, -5.0, 2.1);

impl Default for Walk {
    fn default() -> Self {
        Self { stage: Stage::Start, x: START.0, z: START.1, yaw: 0.0, pitch: START_PITCH }
    }
}

impl Walk {
    fn near(&self, (x, z, r): (f32, f32, f32)) -> bool {
        (self.x - x).hypot(self.z - z) < r
    }

    /// Walkable area: the glade, minus the cup, the teapot and the watch, and the doorway
    /// only once the door is open.
    fn walkable(&self, a: f32, b: f32) -> bool {
        a.abs() < 4.35
            && (-5.8..=9.0).contains(&b)
            && (a + 2.8).hypot(b - 2.0) > 1.03
            && (a + 4.0).hypot(b - 2.0) > 0.8 // the teapot hovers at eye height
            && !(a > 1.63 && (b + 1.0).abs() < 0.64)
            && (b > -4.58 || (self.stage >= Stage::DoorOpen && a.abs() < 0.7))
    }

    /// The E key. Out-of-order or out-of-range presses do nothing.
    pub fn act(&mut self) {
        self.stage = match self.stage {
            Stage::Start if self.near(CUP) => Stage::HasPotion,
            Stage::HasPotion if self.near(WATCH) => Stage::WatchAwake,
            Stage::WatchAwake if self.near(DOOR) => Stage::DoorOpen,
            s => s,
        };
    }

    pub fn step(&mut self, input: Input, dt: f32) {
        let dt = dt.min(0.05);
        self.yaw += input.turn * TURN * dt;
        if self.stage == Stage::Crossed {
            return;
        }
        let (f, r) = (input.forward, input.right);
        let v = dt * SPEED / f.hypot(r).max(1.0);
        let (s, c) = self.yaw.sin_cos();
        let a = self.x + v * (f * s + r * c);
        let b = self.z + v * (r * s - f * c);
        if self.walkable(a, self.z) {
            self.x = a;
        }
        if self.walkable(self.x, b) {
            self.z = b;
        }
        if self.stage == Stage::DoorOpen && self.z < -5.0 {
            self.stage = Stage::Crossed;
        }
    }

    pub fn look(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * 0.004;
        self.pitch = (self.pitch + dy * 0.004).clamp(-1.0, 1.0);
    }

    pub fn prompt(&self) -> &'static str {
        match self.stage {
            Stage::Start if self.near(CUP) => "E   Взять настой из чашки",
            Stage::Start => "В фарфоровой чашке мерцает флакон",
            Stage::HasPotion if self.near(WATCH) => "E   Капнуть настой на стрелки",
            Stage::HasPotion => "«Чтобы разбудить дверь, напои время»",
            Stage::WatchAwake if self.near(DOOR) => "E   Повернуть ручку",
            Stage::WatchAwake => "Часы пробудились. Вернись к белой двери.",
            Stage::DoorOpen => "Переступи порог",
            Stage::Crossed => "Глава I   ·   Ты вернулась. А как тебя звали?",
        }
    }
}

/// One scripted key press: (input, E pressed at the start, steps of 50 ms).
pub type Beat = (Input, bool, u32);

const fn key(forward: f32, right: f32, act: bool, steps: u32) -> Beat {
    (Input { forward, right, turn: 0.0 }, act, steps)
}

/// The reference walkthrough from `tools/forest/check.cjs`.
pub const WALKTHROUGH: [Beat; 10] = [
    key(1.0, 0.0, false, 29),
    key(0.0, -1.0, false, 11),
    key(0.0, 0.0, true, 1),
    key(0.0, 1.0, false, 24),
    key(1.0, 0.0, false, 16),
    key(0.0, 0.0, true, 1),
    key(0.0, -1.0, false, 13),
    key(1.0, 0.0, false, 20),
    key(0.0, 0.0, true, 1),
    key(1.0, 0.0, false, 9),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn play(w: &mut Walk, beats: &[Beat]) {
        for &(input, act, n) in beats {
            if act {
                w.act();
            }
            for _ in 0..n {
                w.step(input, 0.05);
            }
        }
    }

    #[test]
    fn walkthrough_reaches_the_threshold() {
        let mut w = Walk::default();
        play(&mut w, &WALKTHROUGH);
        assert_eq!(w.stage, Stage::Crossed);
    }

    #[test]
    fn wrong_order_does_nothing() {
        let at = |x, z, stage| Walk { x, z, stage, ..Walk::default() };
        // Each trigger only fires in its own stage, and only in range.
        for (mut w, expect) in [
            (at(3.55, 0.5, Stage::Start), Stage::Start),          // watch before cup
            (at(0.0, -4.0, Stage::Start), Stage::Start),          // door before cup
            (at(0.0, -4.0, Stage::HasPotion), Stage::HasPotion),  // door before watch
            (at(-2.8, 3.5, Stage::HasPotion), Stage::HasPotion),  // cup twice
            (at(0.0, 7.0, Stage::Start), Stage::Start),           // cup out of range
            (at(-2.8, 3.5, Stage::Start), Stage::HasPotion),
            (at(3.55, 0.5, Stage::HasPotion), Stage::WatchAwake),
            (at(0.0, -4.0, Stage::WatchAwake), Stage::DoorOpen),
        ] {
            w.act();
            assert_eq!(w.stage, expect, "at ({}, {})", w.x, w.z);
        }
    }

    #[test]
    fn closed_door_blocks_and_cannot_be_bypassed() {
        let mut w = Walk::default();
        play(&mut w, &[key(1.0, 0.0, false, 200)]);
        assert!(w.z > -4.58, "walked through the closed door: z={}", w.z);
        // Sidestep around the frame and push on: still in front of it.
        play(&mut w, &[key(0.0, 1.0, false, 40), key(1.0, 0.0, false, 100), key(0.0, -1.0, false, 80)]);
        assert!(w.z > -4.58 && w.stage == Stage::Start);
    }
}
