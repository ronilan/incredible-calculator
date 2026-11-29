//! Pure geometry helpers. No platform or app state is read here; callers pass
//! their inputs explicitly and receive positions/sizes back.

use crate::ui::screens;
use crate::ui::state::CalcMode;

/// The native window size that exactly fits the active calculator.
pub fn window_size(mode: CalcMode) -> (usize, usize) {
    match mode {
        CalcMode::Basic => (
            screens::basic::ui::calculator::WIDTH,
            screens::basic::ui::calculator::HEIGHT,
        ),
        CalcMode::Scientific => (
            screens::scientific::ui::calculator::WIDTH,
            screens::scientific::ui::calculator::HEIGHT,
        ),
    }
}

/// Full-window size for a screen that fills the whole terminal.
pub fn screen_size(columns: usize, rows: usize) -> (usize, usize) {
    (columns, rows)
}
