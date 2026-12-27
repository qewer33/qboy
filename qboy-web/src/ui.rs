use std::{cell::RefCell, rc::Rc};

use gloo_events::EventListener;
use gloo_file::{File, futures::read_as_bytes};
use qboy_core::QBoy;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Document, HtmlButtonElement, HtmlInputElement, HtmlSelectElement};

use crate::{audio::Audio, lcd::Lcd};

pub struct Ui;

impl Ui {
    pub fn setup_controls(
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
                    Self::focus_canvas();
                }
            });

            Self::focus_canvas();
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
            Self::focus_canvas();
        });

        let btn_stop: HtmlButtonElement = document
            .get_element_by_id("stop-btn")
            .unwrap()
            .dyn_into()
            .unwrap();

        let running_stop = Rc::clone(&running);
        let on_stop = EventListener::new(&btn_stop, "click", move |_| {
            *running_stop.borrow_mut() = false;
            Self::focus_canvas();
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

        // window focus
        let window = web_sys::window().unwrap();
        let on_win_focus = EventListener::new(&window, "focus", move |_| {
            Self::focus_canvas();
        });

        // keep listeners alive for the lifetime of the page
        std::mem::forget(on_rom_change);
        std::mem::forget(on_run);
        std::mem::forget(on_stop);
        std::mem::forget(on_color_change);
        std::mem::forget(on_visibility);
        std::mem::forget(on_win_focus);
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
}
