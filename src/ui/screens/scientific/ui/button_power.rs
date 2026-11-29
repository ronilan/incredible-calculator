use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// Unpositioned; the calculator places it. The power key becomes an nth-root
/// key while Inv is active.
pub(crate) fn build_power() -> FancyButton<State> {
    let button: FancyButton<State> = FancyButton::default();
    button
        .text("^")
        .width(BTN_WIDTH)
        .style_handle("ScientificButton")
        .key_combination(Some(KeyCombination::new(Key::Char('^'), &[])));
    button
        .on_key(move |el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    if state.is_inverse {
                        scientific::input_root(state);
                    } else {
                        scientific::input_op(state, "^");
                    }
                }
            }
        })
        .on_mouse(move |_el, state, event| {
            if event.mouse == Mouse::Click {
                if state.is_inverse {
                    scientific::input_root(state);
                } else {
                    scientific::input_op(state, "^");
                }
            }
        })
        .on_state(move |el, state, _ev| {
            el.text(if state.is_inverse {
                "\u{02b8}\u{221a}\u{0078}"
            } else {
                "^"
            });
        });
    button
}