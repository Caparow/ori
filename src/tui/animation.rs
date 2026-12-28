//! The frame clock of the state glyphs: the running flow spins, the stopped states that need
//! someone glow, the rest stay still (book S8).

use crate::presentation::{Motion, SPIN_FRAMES};
use std::time::Duration;

/// Time one animation frame stays on screen.
pub(super) const FRAME_INTERVAL: Duration = Duration::from_millis(250);

/// The environment variable that turns the animation off when it reads `off`.
pub(super) const ANIMATION_VARIABLE: &str = "ORI_ANIMATION";
const ANIMATION_OFF: &str = "off";

/// Brightness of a glowing glyph, from the dimmest to the state colour itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Glow {
    Dim,
    Mid,
    Bright,
}

/// Brightness per frame of one glow cycle.
const GLOW_CYCLE: [Glow; 4] = [Glow::Dim, Glow::Mid, Glow::Bright, Glow::Mid];

/// The animation state handed to every draw: whether glyphs move and which frame is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Animation {
    enabled: bool,
    frame: u64,
}

impl Animation {
    /// Every state shows its still form.
    pub(super) const fn off() -> Self {
        Self {
            enabled: false,
            frame: 0,
        }
    }

    pub(super) const fn at_frame(frame: u64) -> Self {
        Self {
            enabled: true,
            frame,
        }
    }

    /// Whether `ORI_ANIMATION` leaves the animation on; read once at start-up.
    pub(super) fn enabled_by(value: Option<&str>) -> bool {
        value != Some(ANIMATION_OFF)
    }

    /// The animation `elapsed` after the start of the program.
    pub(super) fn at(enabled: bool, elapsed: Duration) -> Self {
        if !enabled {
            return Self::off();
        }
        Self::at_frame(Self::frame_at(elapsed))
    }

    fn frame_at(elapsed: Duration) -> u64 {
        (elapsed.as_millis() / FRAME_INTERVAL.as_millis()) as u64
    }

    /// The time after the start of the program at which the frame after the one at `elapsed` begins.
    pub(super) fn next_frame_at(elapsed: Duration) -> Duration {
        FRAME_INTERVAL * (Self::frame_at(elapsed) as u32 + 1)
    }

    pub(super) const fn enabled(self) -> bool {
        self.enabled
    }

    pub(super) fn glyph<'a>(
        self,
        still: &'a str,
        motion: Motion,
        animated: &mut bool,
    ) -> (&'a str, Option<Glow>) {
        if !self.enabled() || motion == Motion::Still {
            return (still, None);
        }
        *animated = true;
        match motion {
            Motion::Spin => (self.spin(), None),
            Motion::Glow => (still, Some(self.glow())),
            Motion::Still => unreachable!(),
        }
    }

    pub(super) fn spin(self) -> &'static str {
        SPIN_FRAMES[self.frame as usize % SPIN_FRAMES.len()]
    }

    pub(super) fn glow(self) -> Glow {
        GLOW_CYCLE[self.frame as usize % GLOW_CYCLE.len()]
    }
}
