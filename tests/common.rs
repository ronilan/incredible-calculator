// Shared test utilities. This is the only shared module; import it from a
// test file with `mod common; use common::*;`. Screen-specific helpers
// (`screen`, `button`, `press`) stay in the file that needs them.

use incredible::*;
use incredible_calculator::state::State;

pub struct MockOutput;

impl PlatformOutput for MockOutput {
    fn output_platform(&self) -> OutputPlatform {
        OutputPlatform::Terminal
    }

    fn is_true_color(&self) -> bool {
        false
    }

    fn size(&self) -> (usize, usize) {
        (80, 24)
    }

    fn draw_blocks(&self, _x: isize, _y: isize, _blocks: &[Vec<Block>]) {}
}

pub fn now() -> f64 {
    0.0
}

/// Pins the platform output and clock so rendering is deterministic.
pub fn init_tests() {
    Globals::set_now(now);
    Platform::set_output_provider(MockOutput);
}

#[allow(dead_code)] // only some test binaries build key events
pub fn key_event(key: Key) -> EventKey {
    EventKey {
        loop_count: 0,
        key,
        modifiers: vec![],
        repeated: 0,
        timestamp: 0.0,
    }
}

#[allow(dead_code)] // only some test binaries build key events
pub fn key_event_mods(key: Key, modifiers: &[KeyMod]) -> EventKey {
    EventKey {
        loop_count: 0,
        key,
        modifiers: modifiers.to_vec(),
        repeated: 0,
        timestamp: 0.0,
    }
}

#[allow(dead_code)] // only some test binaries drive state events
pub fn state_event() -> EventState<State> {
    EventState {
        loop_count: 0,
        prev_state: State::new(),
        timestamp: 0.0,
    }
}

#[allow(dead_code)] // only some test binaries build mouse events
pub fn click(x: isize, y: isize) -> EventMouse {
    EventMouse {
        loop_count: 0,
        mouse: Mouse::Click,
        modifiers: vec![],
        x,
        y,
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    }
}