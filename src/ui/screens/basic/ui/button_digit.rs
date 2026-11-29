use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic;
use crate::state::State;

/// Builds a digit button. Unpositioned; the caller sets the label and key
/// combination and places it in the grid.
pub(crate) fn build_digit() -> FancyButton<State> {
    let button = FancyButton::default();
    button.width(7).style_handle("NumberButton");
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    if let Key::Char(c) = stored.key {
                        basic::handle_number(state, c);
                    }
                }
            }
        })
        .on_mouse(|el, state, event| {
            if event.mouse == Mouse::Click {
                let stored = el.internal_state.key_combination.borrow().clone();
                if let Some(stored) = stored {
                    if let Key::Char(c) = stored.key {
                        basic::handle_number(state, c);
                    }
                }
            }
        });
    button
}
