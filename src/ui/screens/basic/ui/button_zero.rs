use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic::*;
use crate::state::State;

/// Builds the wide zero button. Unpositioned; the calculator places it.
pub(crate) fn build_zero() -> FancyButton<State> {
    let button: FancyButton<State> = FancyButton::default();
    button
        .text("0")
        .width(14)
        .style_handle("NumberButton")
        .key_combination(Some(KeyCombination::new(Key::Char('0'), &[])));
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    if let Key::Char(c) = stored.key {
                        handle_number(state, c);
                    }
                }
            }
        })
        .on_mouse(|el, state, event| {
            if event.mouse == Mouse::Click {
                let stored = el.internal_state.key_combination.borrow().clone();
                if let Some(stored) = stored {
                    if let Key::Char(c) = stored.key {
                        handle_number(state, c);
                    }
                }
            }
        });
    button
}
