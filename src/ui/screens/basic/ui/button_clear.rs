use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic::*;
use crate::state::{ClearMode, State};

use crate::ui::screens::basic::ui::util::BUTTON_WIDTH;

/// Builds the clear button. Unpositioned; the calculator places it.
pub(crate) fn build_clear() -> FancyButton<State> {
    let button: FancyButton<State> = FancyButton::default();
    button
        .text("AC")
        .width(BUTTON_WIDTH)
        .style_handle("AdditionalButton")
        .key_combination(Some(KeyCombination::new(Key::Delete, &[])));

    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if event.key == stored.key {
                    // If display is 0 or formula is empty -> AC
                    let all = state.display == "0" && state.current.is_empty();
                    handle_clear(state, all);
                }
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                // If display is 0 or formula is empty -> AC
                let all = state.display == "0" && state.current.is_empty();
                handle_clear(state, all);
            }
        })
        .on_state(|el, state, _ev| {
            if state.clear_mode == ClearMode::All {
                el.text("AC");
            } else {
                el.text("C");
            }
        });
    button
}
