use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::basic::*;
use crate::state::State;

use crate::ui::screens::basic::ui::util::BUTTON_WIDTH;

/// Builds the equals button. Unpositioned; the calculator places it below the
/// operator column.
pub(crate) fn build_equals() -> FancyButton<State> {
    let button: FancyButton<State> = FancyButton::default();
    button
        .text("=")
        .width(BUTTON_WIDTH)
        .style_handle("OperationButton")
        .key_combination(Some(KeyCombination::new(Key::Char('='), &[])));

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
                handle_equals(state);
            }
        })
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                handle_equals(state);
            }
        });
    button
}
