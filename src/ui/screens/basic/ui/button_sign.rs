use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic::*;
use crate::state::State;

use crate::ui::screens::basic::ui::util::BUTTON_WIDTH;

/// Builds the sign toggle button. Unpositioned; the calculator places it.
pub(crate) fn build_sign() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("\u{00b1}")
        .width(BUTTON_WIDTH)
        .style_handle("AdditionalButton")
        .key_combination(Some(KeyCombination::new(Key::Char('s'), &[KeyMod::Ctrl])));

    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    handle_plus_minus(state);
                }
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                handle_plus_minus(state);
            }
        });
    button
}
