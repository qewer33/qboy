use std::{cell::RefCell, rc::Rc};

use gloo_render::request_animation_frame;
use qboy_core::{
    QBoy,
    qboy::{LCD_FRAMETIME, LCD_HEIGHT, LCD_PIXELS, LCD_WIDTH},
};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, ImageData};

use crate::audio::Audio;

const COLOR_PALETTES: [[&[u8; 3]; 4]; 3] = [
    // DMG Green
    [
        &[224, 248, 208],
        &[136, 192, 112],
        &[52, 104, 86],
        &[8, 24, 32],
    ],
    // DMG Authentic
    [
        &[155, 188, 15],
        &[139, 172, 15],
        &[48, 98, 48],
        &[15, 56, 15],
    ],
    // Black & White
    [
        &[255, 255, 255],
        &[170, 170, 170],
        &[85, 85, 85],
        &[0, 0, 0],
    ],
];

pub struct Lcd {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    pub selected_palette: usize,
}

impl Lcd {
    pub fn new(document: &Document) -> Self {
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

        Self {
            canvas,
            ctx,
            selected_palette: 0,
        }
    }

    pub fn schedule_frame(
        lcd: Rc<RefCell<Self>>,
        boy: Rc<RefCell<QBoy>>,
        audio: Rc<RefCell<Audio>>,
        running: Rc<RefCell<bool>>,
        mut last_time: f64,
    ) {
        let lcd_clone = Rc::clone(&lcd);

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
                            lcd_clone.borrow().draw_frame(*fb);
                        }
                        audio.borrow_mut().push(boy.borrow_mut().audio_samples());
                    }
                    dt -= LCD_FRAMETIME;
                }
                last_time = timestamp - dt; // set new last time
            }

            Lcd::schedule_frame(lcd_clone, boy, audio, running, last_time); // recurse
        });

        std::mem::forget(handle);
    }

    pub fn draw_frame(&self, fb: [u8; LCD_PIXELS]) {
        // create image fb from boy fb and palette
        let mut framebuffer = [0u8; LCD_PIXELS * 4];
        for (i, pixel) in framebuffer.chunks_exact_mut(4).enumerate() {
            let color = COLOR_PALETTES[self.selected_palette][fb[i] as usize];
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
        self.ctx.put_image_data(&data, 0.0, 0.0).unwrap();
    }
}
