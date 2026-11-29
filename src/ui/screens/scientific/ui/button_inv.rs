use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// Unpositioned; the calculator places it.
pub(crate) fn build_inv_button() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("Inv")
        .width(BTN_WIDTH)
        .toggle_mode(true)
        .style_handle("AdditionalButton")
        .key_combination(Some(KeyCombination::new(Key::Char('i'), &[])));
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    scientific::toggle_inverse(state);
                }
            }
        })
        .on_mouse(|el, state, event| {
            if event.mouse == Mouse::Click {
                scientific::toggle_inverse(state);
                el.pressed(state.is_inverse);
            }
        })
        .on_state(|el, state, _ev| {
            el.pressed(state.is_inverse);
        });
    button
}
