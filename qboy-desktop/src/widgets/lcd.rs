use egui::{Color32, ColorImage, TextureHandle, TextureOptions, Vec2};

use crate::{
    config::{QBoyAppConfig, view::ViewScale},
    debug::DebugState,
    widgets::Widget,
};

const GB_WIDTH: usize = 160;
const GB_HEIGHT: usize = 144;
const GB_PIXELS: usize = GB_WIDTH * GB_HEIGHT;

pub struct Lcd {
    pub shades: [Color32; 4],
    texture: Option<TextureHandle>,
}

impl Default for Lcd {
    fn default() -> Self {
        Self {
            shades: [
                Color32::from_rgb(224, 248, 208),
                Color32::from_rgb(136, 192, 112),
                Color32::from_rgb(52, 104, 86),
                Color32::from_rgb(8, 24, 32),
            ],
            texture: None,
        }
    }
}

impl Lcd {
    pub fn update_texture(
        &mut self,
        ctx: &egui::Context,
        framebuf: [u8; GB_PIXELS],
        shades: [Color32; 4],
    ) {
        // create image framebuf from boy framebuf
        let image_framebuf: Vec<Color32> = framebuf.iter().map(|p| shades[*p as usize]).collect();

        let image = ColorImage {
            size: [GB_WIDTH, GB_HEIGHT],
            source_size: egui::Vec2::new(160 as f32, 140 as f32),
            pixels: image_framebuf,
        };

        // set texture
        let texture = self.texture.get_or_insert_with(|| {
            ctx.load_texture("gb_lcd", image.clone(), TextureOptions::NEAREST)
        });
        texture.set(image, TextureOptions::NEAREST);
    }

    fn scale_fit_integer(available: Vec2) -> f32 {
        let scale_x = (available.x / GB_WIDTH as f32).floor();
        let scale_y = (available.y / GB_HEIGHT as f32).floor();
        scale_x.min(scale_y).max(1.0) // clamp to at least 1x
    }

    fn scale_fit_fractional(available: Vec2) -> f32 {
        let scale_x = available.x / GB_WIDTH as f32;
        let scale_y = available.y / GB_HEIGHT as f32;
        scale_x.min(scale_y).max(1.0) // clamp to at least 1x
    }
}

impl Widget for Lcd {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        _boy: &qboy_core::QBoy,
        _debug: &DebugState,
        config: &mut QBoyAppConfig,
    ) -> Option<crate::app::QBoyAppAction> {
        // draw texture to UI if texture exists
        if let Some(texture) = self.texture.clone() {
            // calculate scale
            let available = ui.available_size();
            let scale = match config.view.scale {
                ViewScale::FitInteger => Self::scale_fit_integer(available),
                ViewScale::FitFractional => Self::scale_fit_fractional(available),
                ViewScale::Integer(i) => i as f32,
            };
            let scaled_size = egui::Vec2::new(GB_WIDTH as f32 * scale, GB_HEIGHT as f32 * scale);

            // 3allocate space and center image
            let (response, painter) = ui.allocate_painter(available, egui::Sense::hover());
            let target_rect = egui::Rect::from_center_size(response.rect.center(), scaled_size);

            painter.image(
                texture.id(),
                target_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );

            // draw pixel grid overlay
            if config.view.pixel_grid {
                let stroke = egui::Stroke::new(1.0, Color32::from_black_alpha(45));

                for x in 1..GB_WIDTH {
                    let px = target_rect.min.x + (x as f32 * scale);
                    painter.line_segment(
                        [
                            egui::pos2(px, target_rect.min.y),
                            egui::pos2(px, target_rect.max.y),
                        ],
                        stroke,
                    );
                }
                for y in 1..GB_HEIGHT {
                    let py = target_rect.min.y + (y as f32 * scale);
                    painter.line_segment(
                        [
                            egui::pos2(target_rect.min.x, py),
                            egui::pos2(target_rect.max.x, py),
                        ],
                        stroke,
                    );
                }
            }
        }

        None
    }
}
