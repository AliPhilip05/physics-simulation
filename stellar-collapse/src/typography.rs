//! Bundled, openly licensed figure typography. Font rasterization follows
//! the actual target pixel density, including off-screen publication exports.
use macroquad::prelude::*;
use std::cell::RefCell;

struct Fonts {
    regular: Font,
    semibold: Font,
    scale: f32,
}
thread_local! { static FONTS: RefCell<Option<Fonts>> = const { RefCell::new(None) }; }

pub fn init() {
    FONTS.with(|slot| {
        if slot.borrow().is_some() {
            return;
        }
        let mut regular =
            load_ttf_font_from_bytes(include_bytes!("../assets/fonts/SourceSans3-Regular.ttf"))
                .expect("bundled Source Sans font");
        let mut semibold =
            load_ttf_font_from_bytes(include_bytes!("../assets/fonts/SourceSans3-Semibold.ttf"))
                .expect("bundled Source Sans font");
        regular.set_filter(FilterMode::Linear);
        semibold.set_filter(FilterMode::Linear);
        *slot.borrow_mut() = Some(Fonts {
            regular,
            semibold,
            scale: 1.0,
        });
    });
}

pub fn raster_scale(scale: f32) {
    FONTS.with(|slot| {
        if let Some(fonts) = &mut *slot.borrow_mut() {
            fonts.scale = scale.max(1.0);
        }
    });
}

pub fn draw_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    draw(text.as_ref(), x, y, size, color, false)
}
pub fn heading(text: &str, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    draw(text, x, y, size, color, true)
}
fn draw(text: &str, x: f32, y: f32, size: f32, color: Color, bold: bool) -> TextDimensions {
    FONTS.with(|slot| {
        let fonts = slot.borrow();
        let fonts = fonts
            .as_ref()
            .expect("initialize typography before drawing");
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: Some(if bold {
                    &fonts.semibold
                } else {
                    &fonts.regular
                }),
                font_size: (size * fonts.scale).round() as u16,
                font_scale: 1.0 / fonts.scale,
                color,
                ..Default::default()
            },
        )
    })
}
pub fn width(text: &str, size: f32) -> f32 {
    FONTS.with(|slot| {
        let fonts = slot.borrow();
        let fonts = fonts
            .as_ref()
            .expect("initialize typography before measuring");
        measure_text(text, Some(&fonts.regular), size.round() as u16, 1.0).width
    })
}

pub fn vertical(text: &str, x: f32, center_y: f32, size: f32, color: Color) {
    let extent = width(text, size);
    FONTS.with(|slot| {
        let fonts = slot.borrow();
        let fonts = fonts
            .as_ref()
            .expect("initialize typography before drawing");
        draw_text_ex(
            text,
            x,
            center_y + extent / 2.0,
            TextParams {
                font: Some(&fonts.regular),
                font_size: (size * fonts.scale).round() as u16,
                font_scale: 1.0 / fonts.scale,
                rotation: -std::f32::consts::FRAC_PI_2,
                color,
                ..Default::default()
            },
        );
    });
}

/// Fit unusually long status strings to their own panel rather than drawing
/// across the adjacent figure. Ordinary numerical readouts remain unchanged.
pub fn elide(text: &str, size: f32, maximum_width: f32) -> String {
    if width(text, size) <= maximum_width {
        return text.to_owned();
    }
    let mut shortened = text.to_owned();
    while !shortened.is_empty() && width(&format!("{shortened}…"), size) > maximum_width {
        shortened.pop();
    }
    format!("{}…", shortened.trim_end())
}
