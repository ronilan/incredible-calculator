use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// Unpositioned; the calculator places it.
pub(crate) fn build_equals_button() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("=")
        .width(BTN_WIDTH)
        .key_combination(Some(KeyCombination::new(Key::Char('='), &[])))
        .style_handle("OperationButton");
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            let mut matched = false;
            if let Some(stored) = stored {
                if stored.matches(event) {
                    matched = true;
                }
            }
            if matched || event.key == Key::Enter {
                scientific::calculate(state);
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                scientific::calculate(state);
            }
        });
    button
}
