use std::{cell::RefCell, rc::Rc};

use gloo_events::EventListener;
use gloo_file::{File, futures::read_as_bytes};
use gloo_render::request_animation_frame;
use qboy_core::{
    QBoy,
    qboy::{LCD_FRAMETIME, LCD_HEIGHT, LCD_PIXELS, LCD_WIDTH, QBoyJoypadButton},
};
use wasm_bindgen::{Clamped, JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    CanvasRenderingContext2d, Document, HtmlButtonElement, HtmlCanvasElement, HtmlElement,
    HtmlInputElement, HtmlSelectElement, ImageData, KeyboardEvent, PointerEvent,
};

use crate::{audio::Audio, lcd::Lcd};

mod audio;
mod input;
mod lcd;

fn main() {
    console_error_panic_hook::set_once();

    let document = web_sys::window().unwrap().document().unwrap();

    let boy = Rc::new(RefCell::new(QBoy::default()));
    let running = Rc::new(RefCell::new(false));

    let lcd = Rc::new(RefCell::new(Lcd::new(&document)));
    let audio = Rc::new(RefCell::new(Audio::default()));

    setup_controls(
        &document,
        Rc::clone(&boy),
        Rc::clone(&lcd),
        Rc::clone(&audio),
        Rc::clone(&running),
    );
    setup_inputs(Rc::clone(&boy));
    setup_touch_buttons(&document, Rc::clone(&boy));
    setup_dpad(&document, Rc::clone(&boy));
    Lcd::schedule_frame(lcd, boy, Rc::clone(&audio), Rc::clone(&running), 0.0);

    // document visibility handler
    let doc_vis = document.clone();
    let audio_vis = Rc::clone(&audio);
    let running_vis = Rc::clone(&running);
    let on_visibility = EventListener::new(&document, "visibilitychange", move |_| {
        if doc_vis.hidden() {
            *running_vis.borrow_mut() = false;
            audio_vis.borrow().suspend();
        } else {
            audio_vis.borrow().resume();
            *running_vis.borrow_mut() = true;
        }
    });
    std::mem::forget(on_visibility);

    // window focus
    let window = web_sys::window().unwrap();
    let on_win_focus = EventListener::new(&window, "focus", move |_| {
        focus_canvas();
    });
    std::mem::forget(on_win_focus);
}

fn setup_controls(
    document: &Document,
    boy: Rc<RefCell<QBoy>>,
    lcd: Rc<RefCell<Lcd>>,
    audio: Rc<RefCell<Audio>>,
    running: Rc<RefCell<bool>>,
) {
    // rom picker
    let rom_input: HtmlInputElement = document
        .get_element_by_id("rom-input")
        .unwrap()
        .dyn_into()
        .unwrap();

    let rom_input_clone = rom_input.clone();
    let boy_rom = Rc::clone(&boy);
    let audio_rom = Rc::clone(&audio);
    let running_rom = Rc::clone(&running);

    let on_rom_change = EventListener::new(&rom_input, "change", move |_| {
        let Some(file) = rom_input_clone.files().and_then(|files| files.get(0)) else {
            return;
        };

        let boy_async = Rc::clone(&boy_rom);
        let audio_async = Rc::clone(&audio_rom);
        let running_async = Rc::clone(&running_rom);
        let gloo_file = File::from(file);

        spawn_local(async move {
            if let Ok(bytes) = read_as_bytes(&gloo_file).await {
                // Pause while loading, reset/load ROM, then auto-start
                *running_async.borrow_mut() = false;
                boy_async.borrow_mut().reset();
                boy_async.borrow_mut().load_rom(bytes); // TODO: handle error
                audio_async.borrow().resume();
                *running_async.borrow_mut() = true;
                focus_canvas();
            }
        });

        focus_canvas();
    });

    // buttons
    let btn_run: HtmlButtonElement = document
        .get_element_by_id("run-btn")
        .unwrap()
        .dyn_into()
        .unwrap();

    let audio_run = Rc::clone(&audio);
    let running_run = Rc::clone(&running);
    let on_run = EventListener::new(&btn_run, "click", move |_| {
        audio_run.borrow().resume();
        *running_run.borrow_mut() = true;
        focus_canvas();
    });

    let btn_stop: HtmlButtonElement = document
        .get_element_by_id("stop-btn")
        .unwrap()
        .dyn_into()
        .unwrap();

    let running_stop = Rc::clone(&running);
    let on_stop = EventListener::new(&btn_stop, "click", move |_| {
        *running_stop.borrow_mut() = false;
        focus_canvas();
    });

    // color select
    let color_input: HtmlSelectElement = document
        .get_element_by_id("color-select")
        .unwrap()
        .dyn_into()
        .unwrap();

    let color_input_clone = color_input.clone();
    let lcd_color_select = Rc::clone(&lcd);
    let on_color_change = EventListener::new(&color_input, "change", move |_| {
        let selected = color_input_clone.selected_index() as usize;
        lcd_color_select.borrow_mut().selected_palette = selected;
    });

    // keep all three listeners alive for the lifetime of the page
    std::mem::forget(on_rom_change);
    std::mem::forget(on_run);
    std::mem::forget(on_stop);
    std::mem::forget(on_color_change);
}

fn map_key(code: &str) -> Option<QBoyJoypadButton> {
    match code {
        "ArrowUp" | "KeyW" => Some(QBoyJoypadButton::DpadUp),
        "ArrowDown" | "KeyS" => Some(QBoyJoypadButton::DpadDown),
        "ArrowLeft" | "KeyA" => Some(QBoyJoypadButton::DpadLeft),
        "ArrowRight" | "KeyD" => Some(QBoyJoypadButton::DpadRight),
        "KeyZ" | "KeyJ" => Some(QBoyJoypadButton::A),
        "KeyX" | "KeyK" => Some(QBoyJoypadButton::B),
        "Enter" => Some(QBoyJoypadButton::Start),
        "ShiftRight" | "ShiftLeft" | "Backspace" => Some(QBoyJoypadButton::Select),
        _ => None,
    }
}

fn setup_inputs(boy: Rc<RefCell<QBoy>>) {
    let window = web_sys::window().unwrap();

    let boy_down = Rc::clone(&boy);
    let on_keydown = EventListener::new(&window, "keydown", move |event| {
        let key_event = event.dyn_ref::<KeyboardEvent>().unwrap();
        if let Some(button) = map_key(&key_event.code()) {
            key_event.prevent_default(); // stops arrow keys / space from scrolling
            // ignore OS key-repeat events
            if !key_event.repeat() {
                boy_down.borrow_mut().press_joypad_button(button);
            }
        }
    });

    let boy_up = Rc::clone(&boy);
    let on_keyup = EventListener::new(&window, "keyup", move |event| {
        let key_event = event.dyn_ref::<KeyboardEvent>().unwrap();
        if let Some(button) = map_key(&key_event.code()) {
            key_event.prevent_default();
            boy_up.borrow_mut().release_joypad_button(button);
        }
    });

    std::mem::forget(on_keydown);
    std::mem::forget(on_keyup);
}

fn focus_canvas() {
    if let Some(canvas) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("lcd"))
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = canvas.focus();
    }
}

fn setup_touch_buttons(document: &Document, boy: Rc<RefCell<QBoy>>) {
    let bindings = [
        ("btn-a", QBoyJoypadButton::A),
        ("btn-b", QBoyJoypadButton::B),
        ("btn-start", QBoyJoypadButton::Start),
        ("btn-select", QBoyJoypadButton::Select),
    ];

    for (id, button) in bindings {
        let Some(el) = document
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        else {
            continue;
        };

        // press on pointerdown + capture pointer so slight thumb drift stays pressed
        let boy_down = Rc::clone(&boy);
        let el_down = el.clone();
        let on_down = EventListener::new(&el, "pointerdown", move |event| {
            event.prevent_default();
            if let Some(pe) = event.dyn_ref::<PointerEvent>() {
                let _ = el_down.set_pointer_capture(pe.pointer_id());
            }
            let _ = el_down.class_list().add_1("pressed");
            boy_down.borrow_mut().press_joypad_button(button);
        });

        // release on pointerup
        let boy_up = Rc::clone(&boy);
        let el_up = el.clone();
        let on_up = EventListener::new(&el, "pointerup", move |_| {
            let _ = el_up.class_list().remove_1("pressed");
            boy_up.borrow_mut().release_joypad_button(button);
        });

        // release if os interrupt
        let boy_cancel = Rc::clone(&boy);
        let el_cancel = el.clone();
        let on_cancel = EventListener::new(&el, "pointercancel", move |_| {
            let _ = el_cancel.class_list().remove_1("pressed");
            boy_cancel.borrow_mut().release_joypad_button(button);
        });

        std::mem::forget(on_down);
        std::mem::forget(on_up);
        std::mem::forget(on_cancel);
    }
}

fn setup_dpad(document: &Document, boy: Rc<RefCell<QBoy>>) {
    let dpad = document.query_selector(".dpad").unwrap().unwrap();
    let dirs = [
        ("btn-up", QBoyJoypadButton::DpadUp),
        ("btn-down", QBoyJoypadButton::DpadDown),
        ("btn-left", QBoyJoypadButton::DpadLeft),
        ("btn-right", QBoyJoypadButton::DpadRight),
    ];

    for event_name in ["pointerdown", "pointermove", "pointerup", "pointercancel"] {
        let doc = document.clone();
        let boy = Rc::clone(&boy);
        let dpad_el = dpad.clone().dyn_into::<HtmlElement>().unwrap();

        let listener = EventListener::new(&dpad, event_name, move |e| {
            e.prevent_default();
            let pe = e.dyn_ref::<PointerEvent>().unwrap();

            if event_name == "pointerdown" {
                let _ = dpad_el.set_pointer_capture(pe.pointer_id());
            }

            // ignore on pointermove without a pressed button
            if event_name == "pointermove" && pe.buttons() == 0 {
                return;
            }

            // find which element is under the finger right now
            let hovered_id = if event_name == "pointerup" || event_name == "pointercancel" {
                String::new()
            } else {
                doc.element_from_point(pe.client_x() as f32, pe.client_y() as f32)
                    .map(|el| el.id())
                    .unwrap_or_default()
            };

            let mut emu = boy.borrow_mut();
            for (id, btn) in dirs {
                let active = hovered_id == id;
                if active {
                    emu.press_joypad_button(btn);
                } else {
                    emu.release_joypad_button(btn);
                }
                if let Some(el) = doc.get_element_by_id(id) {
                    let _ = if active {
                        el.class_list().add_1("pressed")
                    } else {
                        el.class_list().remove_1("pressed")
                    };
                }
            }
        });
        std::mem::forget(listener);
    }
}
