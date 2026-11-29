use incredible::*;
use incredible_elements::{Button, Rectangle, Text};

use crate::state::State;
use crate::ui::state::CalcMode;
use crate::ui::themes;

static X: isize = 0;
static Y: isize = 0;

static TITLE_WIDTH: usize = 28;
static TITLE_HEIGHT: usize = 1;

// The gear sits in front of the name; one column keeps the two apart because
// most terminals render the glyph as a single column.
static MODE_BUTTON_X: isize = 0;
static NAME_X: isize = 3;

// Distance from the title's right edge for the palette icon.
static SETTING_BUTTON_FROM_RIGHT: isize = 3;

pub fn build() -> Rectangle<State> {
    // Title
    let title = Rectangle::new();
    title
        .x(X)
        .y(Y)
        .width(TITLE_WIDTH)
        .height(TITLE_HEIGHT)
        .style_handle("Title");

    let name: Text<State> = Text::default();
    name.x(X + NAME_X)
        .y(Y)
        .text("Basic")
        .capture(Capture::all().set_mouse_only(false));
    title.add(name);

    let mode_button: Button<State> = Button::default();
    mode_button.conf_unframed();
    mode_button
        .x(X + MODE_BUTTON_X)
        .y(Y)
        .text("⚙️")
        .capture(Capture::all().set_mouse_only(false))
        .style_handle("ModeButton");

    mode_button.on_mouse(|_el, state, event| {
        if event.mouse == Mouse::Click {
            state.switch_mode(CalcMode::Scientific);
        }
    });

    title.add(mode_button);

    let setting_button: Button<State> = Button::default();
    setting_button.conf_unframed();
    setting_button
        .x(X + TITLE_WIDTH as isize - SETTING_BUTTON_FROM_RIGHT)
        .y(Y)
        .text("🎨")
        .capture(Capture::all().set_mouse_only(false));

    setting_button
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                state.theme_index = (state.theme_index + 1) % 4;
                themes::apply(state.theme_index);
                if let Some(root) = incredible::globals::get_root::<State>() {
                    for el in root.iter() {
                        incredible::functions::theming::theme_all(el.as_ref());
                        el.draw();
                    }
                }
            }
        })
        .on_key(|_el, state, event| {
            if event.key == Key::Char('T') {
                state.theme_index = (state.theme_index + 1) % 4;
                themes::apply(state.theme_index);
                if let Some(root) = incredible::globals::get_root::<State>() {
                    for el in root.iter() {
                        incredible::functions::theming::theme_all(el.as_ref());
                        el.draw();
                    }
                }
            }
        });

    title.add(setting_button);

    title
}
