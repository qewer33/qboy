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
    HtmlInputElement, ImageData, KeyboardEvent, PointerEvent,
};

use crate::audio::Audio;

mod audio;
mod canvas;

const LCD_PALETTE: [&[u8; 3]; 4] = [
    &[224, 248, 208],
    &[136, 192, 112],
    &[52, 104, 86],
    &[8, 24, 32],
];

fn main() {
    let document = web_sys::window().unwrap().document().unwrap();
    let canvas: HtmlCanvasElement = document
        .get_element_by_id("lcd")
        .unwrap()
        .dyn_into()
        .unwrap();
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();

    let boy = Rc::new(RefCell::new(QBoy::default()));
    let running = Rc::new(RefCell::new(false));

    let audio = Rc::new(RefCell::new(Audio::default()));

    setup_controls(
        &document,
        Rc::clone(&boy),
        Rc::clone(&audio),
        Rc::clone(&running),
    );
    setup_inputs(Rc::clone(&boy));
    setup_touch_buttons(&document, Rc::clone(&boy));
    setup_dpad(&document, Rc::clone(&boy));
    schedule_frame(
        ctx,
        Rc::clone(&boy),
        Rc::clone(&audio),
        Rc::clone(&running),
        0.0,
    );

    update_canvas_scale(&canvas);

    // canvas resize handler
    let canvas_resize = canvas.clone();
    let on_resize = EventListener::new(&web_sys::window().unwrap(), "resize", move |_| {
        update_canvas_scale(&canvas_resize);
    });
    std::mem::forget(on_resize);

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

fn schedule_frame(
    ctx: CanvasRenderingContext2d,
    boy: Rc<RefCell<QBoy>>,
    audio: Rc<RefCell<Audio>>,
    running: Rc<RefCell<bool>>,
    mut last_time: f64,
) {
    let handle = request_animation_frame(move |timestamp| {
        // set initial last time
        if last_time == 0.0 {
            last_time = timestamp;
        }

        // calculate time delta
        let mut dt = (timestamp - last_time).min(LCD_FRAMETIME * 4.0);

        // check if frametime passed
        if dt >= LCD_FRAMETIME {
            while dt >= LCD_FRAMETIME {
                // step boy and draw frame
                if *running.borrow() {
                    if let Ok(fb) = boy.borrow_mut().step_frame() {
                        draw_frame(*fb, &ctx);
                    }
                    audio.borrow_mut().push(boy.borrow_mut().audio_samples());
                }
                dt -= LCD_FRAMETIME;
            }
            last_time = timestamp - dt; // set new last time
        }

        schedule_frame(ctx, boy, audio, running, last_time); // recurse
    });

    std::mem::forget(handle);
}

fn draw_frame(fb: [u8; LCD_PIXELS], ctx: &CanvasRenderingContext2d) {
    // create image fb from boy fb and palette
    let mut framebuffer = [0u8; LCD_PIXELS * 4];
    for (i, pixel) in framebuffer.chunks_exact_mut(4).enumerate() {
        let color = LCD_PALETTE[fb[i] as usize];
        pixel.copy_from_slice(&[color[0], color[1], color[2], 255]);
    }

    // create image data from fb
    let data = ImageData::new_with_u8_clamped_array_and_sh(
        Clamped(&framebuffer),
        LCD_WIDTH as u32,
        LCD_HEIGHT as u32,
    )
    .unwrap();

    // put image data to canvas
    ctx.put_image_data(&data, 0.0, 0.0).unwrap();
}

fn setup_controls(
    document: &Document,
    boy: Rc<RefCell<QBoy>>,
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

    // keep all three listeners alive for the lifetime of the page
    std::mem::forget(on_rom_change);
    std::mem::forget(on_run);
    std::mem::forget(on_stop);
}

fn update_canvas_scale(canvas: &HtmlCanvasElement) {
    let window = web_sys::window().unwrap();
    let vw = window.inner_width().unwrap().as_f64().unwrap();
    let vh = window.inner_height().unwrap().as_f64().unwrap();

    // set available w/h
    let avail_w = vw;
    let avail_h = (vh - 80.0).max(LCD_HEIGHT as f64);

    // find largest integer scale
    let scale_x = (avail_w / LCD_WIDTH as f64).floor() as u32;
    let scale_y = (avail_h / LCD_HEIGHT as f64).floor() as u32;
    let scale = scale_x.min(scale_y).max(1);

    // scale via css
    let style = canvas.style();
    style
        .set_property("width", &format!("{}px", LCD_WIDTH as u32 * scale))
        .unwrap();
    style
        .set_property("height", &format!("{}px", LCD_HEIGHT as u32 * scale))
        .unwrap();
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
