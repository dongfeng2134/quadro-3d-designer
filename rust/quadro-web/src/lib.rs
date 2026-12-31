#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

#[cfg(target_arch = "wasm32")]
mod acceptance;
#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod browser_io;
mod camera;
mod model;
mod parts;
mod scene;
#[cfg(target_arch = "wasm32")]
mod viewport;
#[cfg(target_arch = "wasm32")]
mod web_glyphs;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Browser entry point. The HTML shell only provides a canvas; all UI, state,
/// scene generation, and rendering run in Rust/WASM.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    let runner = eframe::WebRunner::new();
    runner
        .start(
            canvas,
            eframe::WebOptions {
                depth_buffer: 32,
                ..Default::default()
            },
            Box::new(|cc| Ok(Box::new(app::QuadroApp::new(cc)))),
        )
        .await
        .map_err(|error| JsValue::from_str(&format!("{error:?}")))
}
