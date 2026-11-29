use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// Unpositioned; the calculator places it.
pub(crate) fn build_sign_button() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("\u{00b1}")
        .width(BTN_WIDTH)
        .key_combination(Some(KeyCombination::new(Key::Char('s'), &[KeyMod::Ctrl])))
        .style_handle("NumberButton");
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    scientific::input_sign(state);
                }
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                scientific::input_sign(state);
            }
        });
    button
}
