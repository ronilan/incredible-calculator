use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// Unpositioned; the calculator places it.
pub(crate) fn build_clear_entry() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("C")
        .width(BTN_WIDTH)
        .style_handle("AdditionalButton")
        .key_combination(Some(KeyCombination::new(Key::Delete, &[KeyMod::Ctrl])));
    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    scientific::handle_clear_entry(state);
                }
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                scientific::handle_clear_entry(state);
            }
        });
    button
}
