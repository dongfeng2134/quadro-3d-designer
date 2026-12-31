//! Supply egui with browser system-font glyphs so the Rust/WASM frontend follows
//! the platform font outlines, metrics, and CJK fallback used by the reference UI.

use core::cell::RefCell;
use std::collections::HashMap;

use egui::{
    ColorImage, FontFamily, FontPriority, GlyphBitmap, GlyphRasterizer, GlyphRasterizerRequest,
    MAX_GLYPH_SIZE, RasterizedGlyph, has_emoji_presentation, vec2,
};
use wasm_bindgen::JsCast as _;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const PADDING: f64 = 2.0;

struct Drawn {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    left: f64,
    ascent: f64,
    advance: f64,
}

struct CanvasGlyphs {
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    tofu_cache: HashMap<(String, u32), Option<Drawn>>,
}

impl CanvasGlyphs {
    fn new() -> Option<Self> {
        let document = web_sys::window()?.document()?;
        let canvas = document
            .create_element("canvas")
            .ok()?
            .dyn_into::<HtmlCanvasElement>()
            .ok()?;
        let context = canvas
            .get_context("2d")
            .ok()??
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        Some(Self {
            canvas,
            context,
            tofu_cache: HashMap::new(),
        })
    }

    fn rasterize(&mut self, request: &GlyphRasterizerRequest<'_>) -> Option<RasterizedGlyph> {
        let GlyphRasterizerRequest {
            cluster,
            family,
            font_size_px,
            subpixel_offset_px,
        } = request;
        if cluster.trim().is_empty() || !font_size_px.is_finite() || *font_size_px <= 0.0 {
            return None;
        }
        // egui's embedded glyphs match these two viewport controls more closely.
        if matches!(*cluster, "+" | "−") {
            return None;
        }
        let weight = match family {
            FontFamily::Name(name) if name.as_ref() == crate::app::FONT_BOLD => 700,
            FontFamily::Name(name) if name.as_ref() == crate::app::FONT_SEMIBOLD => 600,
            _ => 400,
        };
        let family = match family {
            FontFamily::Monospace => "monospace",
            _ => {
                "ui-sans-serif, system-ui, sans-serif, \"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\""
            }
        };
        let font = format!("{weight} {font_size_px}px {family}");

        let white = self.draw(cluster, &font, "white", *subpixel_offset_px)?;
        if self.is_tofu(&white, &font, *subpixel_offset_px) {
            return None;
        }
        let black = self.draw(cluster, &font, "black", *subpixel_offset_px)?;
        let is_color = is_color(cluster, &white, &black);

        let Drawn {
            rgba,
            width,
            height,
            left,
            ascent,
            advance,
        } = white;
        Some(RasterizedGlyph {
            bitmap: GlyphBitmap {
                image: ColorImage::from_rgba_unmultiplied([width as _, height as _], &rgba),
                offset_px: vec2(-(left + PADDING) as f32, -(ascent + PADDING) as f32),
                is_color,
            },
            advance_px: advance as f32,
        })
    }

    fn is_tofu(&mut self, drawn: &Drawn, font: &str, subpixel_offset_px: f32) -> bool {
        const MISSING_GLYPH: &str = "\u{0378}";
        let key = (font.to_owned(), subpixel_offset_px.to_bits());
        if !self.tofu_cache.contains_key(&key) {
            let tofu = self.draw(MISSING_GLYPH, font, "white", subpixel_offset_px);
            self.tofu_cache.insert(key.clone(), tofu);
        }
        self.tofu_cache
            .get(&key)
            .and_then(Option::as_ref)
            .is_some_and(|tofu| {
                tofu.width == drawn.width && tofu.height == drawn.height && tofu.rgba == drawn.rgba
            })
    }

    fn draw(
        &self,
        text: &str,
        font: &str,
        fill_style: &str,
        subpixel_offset_px: f32,
    ) -> Option<Drawn> {
        self.context.set_font(font);
        self.context.set_text_baseline("alphabetic");
        let metrics = self.context.measure_text(text).ok()?;
        let left = metrics.actual_bounding_box_left();
        let ascent = metrics.actual_bounding_box_ascent();
        let right = metrics.actual_bounding_box_right();
        let descent = metrics.actual_bounding_box_descent();

        let width = (left + right + 2.0 * PADDING).ceil().max(1.0) as u32;
        let height = (ascent + descent + 2.0 * PADDING).ceil().max(1.0) as u32;
        if MAX_GLYPH_SIZE < width as usize || MAX_GLYPH_SIZE < height as usize {
            return None;
        }
        if self.canvas.width() < width {
            self.canvas.set_width(width);
        }
        if self.canvas.height() < height {
            self.canvas.set_height(height);
        }
        self.context
            .clear_rect(0.0, 0.0, f64::from(width), f64::from(height));
        self.context.set_font(font);
        self.context.set_text_baseline("alphabetic");
        self.context.set_fill_style_str(fill_style);
        self.context
            .fill_text(
                text,
                PADDING + left + f64::from(subpixel_offset_px),
                PADDING + ascent,
            )
            .ok()?;
        let image_data = self
            .context
            .get_image_data(0.0, 0.0, f64::from(width), f64::from(height))
            .ok()?;
        Some(Drawn {
            rgba: image_data.data().0,
            width,
            height,
            left,
            ascent,
            advance: metrics.width(),
        })
    }
}

fn is_color(cluster: &str, white: &Drawn, black: &Drawn) -> bool {
    let mut monochrome_votes = 0_usize;
    let mut color_votes = 0_usize;
    for (&[white_r, white_g, white_b, white_a], &[black_r, black_g, black_b, black_a]) in
        core::iter::zip(white.rgba.as_chunks::<4>().0, black.rgba.as_chunks::<4>().0)
    {
        if white_a < 255 || black_a < 255 {
            continue;
        }
        let max_diff = white_r
            .abs_diff(black_r)
            .max(white_g.abs_diff(black_g))
            .max(white_b.abs_diff(black_b));
        if max_diff < 128 {
            color_votes += 1;
        } else {
            monochrome_votes += 1;
        }
    }
    if monochrome_votes == color_votes {
        has_emoji_presentation(cluster)
    } else {
        monochrome_votes < color_votes
    }
}

thread_local! {
    static CANVAS_GLYPHS: RefCell<Option<CanvasGlyphs>> = const { RefCell::new(None) };
}

pub(crate) fn install(ctx: &egui::Context) {
    let rasterizer = GlyphRasterizer::new("quadro::web_system_glyphs", |request| {
        CANVAS_GLYPHS.with(|glyphs| {
            let mut glyphs = glyphs.borrow_mut();
            if glyphs.is_none() {
                *glyphs = CanvasGlyphs::new();
            }
            glyphs.as_mut()?.rasterize(request)
        })
    })
    .with_priority(FontPriority::Highest);
    ctx.add_glyph_rasterizer(rasterizer);
}
