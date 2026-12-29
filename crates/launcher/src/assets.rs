//! The images, compiled into the binary so that the launcher is a single `.exe`.

use egui::{Color32, ColorImage, TextureHandle, TextureOptions};

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// The icon of the open window: title bar, taskbar and Alt-Tab. The icon of the file is set
/// in `build.rs`. Both are needed.
pub fn window_icon() -> egui::IconData {
    let img = image::load_from_memory(ICON_PNG)
        .expect("embedded icon.png is not a valid image")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

/// Decodes the logo and makes its black background transparent.
///
/// The image has bright lines on black and no alpha channel. With `alpha = max(r, g, b)`,
/// black becomes transparent, bright pixels stay opaque, and the glow fades out smoothly.
/// No channel is larger than alpha, so the result is premultiplied, as egui expects.
fn decode_logo() -> ColorImage {
    let img = image::load_from_memory(LOGO_PNG)
        .expect("embedded logo.png is not a valid image")
        .to_rgb8();
    let (w, h) = img.dimensions();

    let pixels = img
        .pixels()
        .map(|p| {
            let [r, g, b] = p.0;
            let alpha = r.max(g).max(b);
            Color32::from_rgba_premultiplied(r, g, b, alpha)
        })
        .collect();

    ColorImage::new([w as usize, h as usize], pixels)
}

/// Exposed so the alpha-keying can be tested without an egui context (loading a
/// texture needs a live `Context`, which a unit test has no business creating).
#[cfg(test)]
pub fn decode_logo_for_test() -> ColorImage {
    decode_logo()
}

pub struct Assets {
    pub logo: TextureHandle,
}

impl Assets {
    pub fn load(ctx: &egui::Context) -> Self {
        // The logo is shown much smaller than its 1408 px. Linear filtering keeps the fine
        // gold letters smooth.
        let logo = ctx.load_texture("logo", decode_logo(), TextureOptions::LINEAR);
        Self { logo }
    }
}
