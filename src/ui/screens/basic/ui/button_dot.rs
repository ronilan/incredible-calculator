use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic::*;
use crate::state::State;

/// Builds the decimal point button. Unpositioned; the calculator places it.
pub(crate) fn build_dot() -> FancyButton<State> {
    let button: FancyButton<State> = FancyButton::default();
    button
        .text(".")
        .width(7)
        .style_handle("NumberButton")
        .key_combination(Some(KeyCombination::new(Key::Char('.'), &[])));
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    handle_dot(state);
                }
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                handle_dot(state);
            }
        });
    button
}
