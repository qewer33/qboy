use std::{cell::RefCell, rc::Rc};

use qboy_core::QBoy;

use crate::{audio::Audio, input::Input, lcd::Lcd, ui::Ui};

mod audio;
mod input;
mod lcd;
mod ui;

fn main() {
    console_error_panic_hook::set_once();

    let document = web_sys::window().unwrap().document().unwrap();

    let boy = Rc::new(RefCell::new(QBoy::default()));
    let running = Rc::new(RefCell::new(false));

    let lcd = Rc::new(RefCell::new(Lcd::new(&document)));
    let audio = Rc::new(RefCell::new(Audio::default()));

    Ui::setup_controls(
        &document,
        Rc::clone(&boy),
        Rc::clone(&lcd),
        Rc::clone(&audio),
        Rc::clone(&running),
    );

    Input::setup_inputs(Rc::clone(&boy));
    Input::setup_touch_buttons(&document, Rc::clone(&boy));
    Input::setup_dpad(&document, Rc::clone(&boy));

    Lcd::schedule_frame(lcd, boy, Rc::clone(&audio), Rc::clone(&running), 0.0);
}
