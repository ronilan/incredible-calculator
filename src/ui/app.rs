use incredible::*;
use incredible_elements::App;

use crate::state::State;
use crate::ui::layout;
use crate::ui::screens;
use crate::ui::themes::{self, apple_theme};

pub fn build() -> App<State> {
    let app = App::default();
    app.title("Calculator").auto_surface(false);

    let basic = screens::basic::screen::build();
    let sci = screens::scientific::screen::build();

    app.add(basic);
    app.add(sci);

    app.on_state(|el, state, event| {
        let previous = &event.prev_state;

        // Initial native window size: settings applied by `boot` may select a
        // mode other than the default, so size to the real mode on first loop.
        if event.loop_count == 0 {
            let (width, height) = layout::window_size(state.calc_mode);
            el.native_window_size(width, height);
        }

        // Keep the native window exactly as large as the visible calculator.
        // Terminals and the web output ignore this. Drawing on mode change is
        // owned by the screens' on_state (they update showed()/center first,
        // then draw), so we don't double-draw here.
        if state.calc_mode != previous.calc_mode {
            let (width, height) = layout::window_size(state.calc_mode);
            el.native_window_size(width, height);
        }

        // Preferences are written only when one of them changes; calculations
        // change the state far more often than these three fields.
        if state.theme_index != previous.theme_index
            || state.calc_mode != previous.calc_mode
            || state.is_radian != previous.is_radian
        {
            crate::settings::persist_now(state);
        }

        // Draw on theme or layout change
        if state.theme_index != previous.theme_index 
            || state.calc_mode != previous.calc_mode 
        {
            el.draw();
        }
    });

    apple_theme();

    app
}

/// Builds the startup state: a fresh `State` with persisted preferences
/// applied and the matching theme installed. Called by `runtime::run`; the
/// runtime itself only prepares platform IO and hands off to the app layer.
pub fn boot() -> State {
    let mut state = State::new();
    crate::settings::apply_to_state(&crate::settings::load(), &mut state);
    themes::apply(state.theme_index);
    state
}
