use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::util::BTN_WIDTH;

/// Unpositioned; the calculator places it.
pub fn build_ans_button() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("Ans")
        .width(BTN_WIDTH)
        .style_handle("ScientificButton")
        .key_combination(Some(KeyCombination::new(Key::Char('a'), &[])));
    button.on_key(|el, state, event| {
        let stored = el.internal_state.key_combination.borrow().clone();
        if let Some(stored) = stored {
            if stored.matches(event) {
                scientific::input_ans(state);
            }
        }
    });
    button.on_mouse(|_el, state, event| {
        if event.mouse == Mouse::Click {
            scientific::input_ans(state);
        }
    });
    button
}
