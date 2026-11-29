use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic::*;
use crate::state::State;

use crate::ui::screens::basic::ui::util::BUTTON_WIDTH;

/// Builds the percentage button. Unpositioned; the calculator places it.
pub(crate) fn build_percentage() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("%")
        .width(BUTTON_WIDTH)
        .style_handle("AdditionalButton")
        .key_combination(Some(KeyCombination::new(Key::Char('%'), &[])));

    button
        .on_key(|el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if event.key == stored.key {
                    handle_percentage(state);
                }
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                handle_percentage(state);
            }
        });
    button
}
