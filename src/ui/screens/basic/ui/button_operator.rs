use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic::*;
use crate::state::State;

use crate::ui::screens::basic::ui::util::BUTTON_WIDTH;

/// Builds an operator button. Unpositioned; the caller sets the label and key
/// combination and places it in the operator column.
pub(crate) fn build_operator() -> FancyButton<State> {
    let button = FancyButton::default();
    button.width(BUTTON_WIDTH).style_handle("OperationButton");

    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    if let Key::Char(c) = stored.key {
                        handle_operator(state, c);
                    }
                }
            }
        })
        .on_mouse(|el, state, event| {
            if event.mouse == Mouse::Click {
                let stored = el.internal_state.key_combination.borrow().clone();
                if let Some(stored) = stored {
                    if let Key::Char(c) = stored.key {
                        handle_operator(state, c);
                    }
                }
            }
        });
    button
}