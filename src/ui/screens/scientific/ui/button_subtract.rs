use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// Unpositioned; the calculator places it.
pub(crate) fn build_subtract() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("\u{2212}")
        .width(BTN_WIDTH)
        .style_handle("OperationButton")
        .key_combination(Some(KeyCombination::new(Key::Char('-'), &[])));
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    scientific::input_op(state, "\u{2212}");
                }
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                scientific::input_op(state, "\u{2212}");
            }
        });
    button
}