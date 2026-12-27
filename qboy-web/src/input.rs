use std::{cell::RefCell, rc::Rc};

use gloo_events::EventListener;
use qboy_core::{QBoy, qboy::QBoyJoypadButton};
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, KeyboardEvent, PointerEvent};

pub struct Input {}

impl Input {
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

    pub fn setup_inputs(boy: Rc<RefCell<QBoy>>) {
        let window = web_sys::window().unwrap();

        let boy_down = Rc::clone(&boy);
        let on_keydown = EventListener::new(&window, "keydown", move |event| {
            let key_event = event.dyn_ref::<KeyboardEvent>().unwrap();
            if let Some(button) = Self::map_key(&key_event.code()) {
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
            if let Some(button) = Self::map_key(&key_event.code()) {
                key_event.prevent_default();
                boy_up.borrow_mut().release_joypad_button(button);
            }
        });

        std::mem::forget(on_keydown);
        std::mem::forget(on_keyup);
    }

    pub fn setup_touch_buttons(document: &Document, boy: Rc<RefCell<QBoy>>) {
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

    pub fn setup_dpad(document: &Document, boy: Rc<RefCell<QBoy>>) {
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
}
