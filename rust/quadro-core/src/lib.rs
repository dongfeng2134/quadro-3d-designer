//! JS bindings for `src/utils/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// rusty_alloc: faster than the system allocator per call, and batches on all cores do
/// not serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;

pub mod utf16;

/// `hasObject`.
fn has_object_inner(design: String, id: String) -> Result<bool, String> {
    let design = crate::js::from_json(&design)?;
    let out = port::has_object(design, id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "hasObject")]
pub fn has_object(design: String, id: String) -> Result<bool, JsError> {
    crate::has_object_inner(design, id).map_err(|e| JsError::new(&e))
}

/// `getSelectionCandidates`.
fn get_selection_candidates_inner(design: String) -> Result<String, String> {
    let design = crate::js::from_json(&design)?;
    let out = port::get_selection_candidates(design)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "getSelectionCandidates")]
pub fn get_selection_candidates(design: String) -> Result<String, JsError> {
    crate::get_selection_candidates_inner(design).map_err(|e| JsError::new(&e))
}

/// `snapTranslationDelta`.
fn snap_translation_delta_inner(
    delta: String,
    free: Option<bool>,
    step: String,
) -> Result<String, String> {
    let delta = crate::js::from_json(&delta)?;
    let step = crate::js::from_json(&step)?;
    let out = port::snap_translation_delta(delta, free, step)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "snapTranslationDelta")]
pub fn snap_translation_delta(
    delta: String,
    free: Option<bool>,
    step: String,
) -> Result<String, JsError> {
    crate::snap_translation_delta_inner(delta, free, step).map_err(|e| JsError::new(&e))
}

/// `rectsIntersect`.
fn rects_intersect_inner(a: String, b: String) -> Result<bool, String> {
    let a = crate::js::from_json(&a)?;
    let b = crate::js::from_json(&b)?;
    let out = port::rects_intersect(a, b)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "rectsIntersect")]
pub fn rects_intersect(a: String, b: String) -> Result<bool, JsError> {
    crate::rects_intersect_inner(a, b).map_err(|e| JsError::new(&e))
}

/// `parseQDF`.
fn parse_qdf_inner(text: String) -> Result<String, String> {
    let out = port::parse_qdf(text)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseQDF")]
pub fn parse_qdf(text: String) -> Result<String, JsError> {
    crate::parse_qdf_inner(text).map_err(|e| JsError::new(&e))
}

/// `designToQDFResult`.
fn design_to_qdf_result_inner(design: String) -> Result<String, String> {
    let design = crate::js::from_json(&design)?;
    let out = port::design_to_qdf_result(design)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "designToQDFResult")]
pub fn design_to_qdf_result(design: String) -> Result<String, JsError> {
    crate::design_to_qdf_result_inner(design).map_err(|e| JsError::new(&e))
}

/// `designToQDF`.
fn design_to_qdf_inner(design: String) -> Result<String, String> {
    let design = crate::js::from_json(&design)?;
    let out = port::design_to_qdf(design)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "designToQDF")]
pub fn design_to_qdf(design: String) -> Result<String, JsError> {
    crate::design_to_qdf_inner(design).map_err(|e| JsError::new(&e))
}

/// `computeTubeEndpoint`.
fn compute_tube_endpoint_inner(pos: String, dir: String, length_cm: f64) -> Result<String, String> {
    let pos = crate::js::from_json(&pos)?;
    let dir = crate::js::from_json(&dir)?;
    let out = port::compute_tube_endpoint(pos, dir, length_cm)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "computeTubeEndpoint")]
pub fn compute_tube_endpoint(pos: String, dir: String, length_cm: f64) -> Result<String, JsError> {
    crate::compute_tube_endpoint_inner(pos, dir, length_cm).map_err(|e| JsError::new(&e))
}

/// `computeCurvedEndpoint`.
fn compute_curved_endpoint_inner(
    pos: String,
    dir: String,
    curve_end: String,
    radius_cm: f64,
) -> Result<String, String> {
    let pos = crate::js::from_json(&pos)?;
    let dir = crate::js::from_json(&dir)?;
    let curve_end = crate::js::from_json(&curve_end)?;
    let out = port::compute_curved_endpoint(pos, dir, curve_end, radius_cm)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "computeCurvedEndpoint")]
pub fn compute_curved_endpoint(
    pos: String,
    dir: String,
    curve_end: String,
    radius_cm: f64,
) -> Result<String, JsError> {
    crate::compute_curved_endpoint_inner(pos, dir, curve_end, radius_cm)
        .map_err(|e| JsError::new(&e))
}

/// `tubeFarConnector`.
fn tube_far_connector_inner(t: String) -> Result<String, String> {
    let t = crate::js::from_json(&t)?;
    let out = port::tube_far_connector(t)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "tubeFarConnector")]
pub fn tube_far_connector(t: String) -> Result<String, JsError> {
    crate::tube_far_connector_inner(t).map_err(|e| JsError::new(&e))
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE_IN: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static WIRE_OUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// This module's memory, where `index.cjs` reads and writes the wire buffers.
#[wasm_bindgen(js_name = "rustAnythingWireMemory")]
pub fn rust_anything_wire_memory() -> JsValue {
    wasm_bindgen::memory()
}

/// The address of an argument buffer of `len` bytes.
#[wasm_bindgen(js_name = "rustAnythingWireIn")]
pub fn rust_anything_wire_in(len: u32) -> u32 {
    WIRE_IN.with(|b| {
        let mut b = b.borrow_mut();
        b.resize(len as usize, 0);
        b.as_mut_ptr() as usize as u32
    })
}

/// The address of the last result.
#[wasm_bindgen(js_name = "rustAnythingWireOut")]
pub fn rust_anything_wire_out() -> u32 {
    WIRE_OUT.with(|b| b.borrow().as_ptr() as usize as u32)
}

/// Reads `len` argument bytes, runs `f`, and keeps its result for `rustAnythingWireOut`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> Result<u32, JsError> {
    let input = WIRE_IN.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut w = wire::Writer::default();
    let result = f(
        &mut wire::Reader::new(&input[..(len as usize).min(input.len())]),
        &mut w,
    );
    WIRE_IN.with(|b| *b.borrow_mut() = input);
    match result {
        // A result of another shape than the TS type: JS runs the call through JSON.
        Err(e) if e.starts_with(wire::MISMATCH) => return Ok(u32::MAX),
        other => other.map_err(|e| JsError::new(&e))?,
    }
    let n = w.0.len();
    WIRE_OUT.with(|b| *b.borrow_mut() = w.0);
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

static S_HAS_OBJECT_0: wire::Schema = wire::Schema::Dyn;

/// `hasObject` over the binary wire.
#[wasm_bindgen(js_name = "hasObjectWire")]
pub fn has_object_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let design: serde_json::Value = wire::read_value(r, &S_HAS_OBJECT_0)?;
        let id: String = r.string16()?;
        let out = &port::has_object(design, id)?;
        w.bool(*out);
        Ok(())
    })
}

static S_GET_SELECTION_CANDIDATES_0: wire::Schema = wire::Schema::Dyn;
static S_GET_SELECTION_CANDIDATES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("points", wire::Schema::List(&wire::Schema::Dyn)),
]));

/// `getSelectionCandidates` over the binary wire.
#[wasm_bindgen(js_name = "getSelectionCandidatesWire")]
pub fn get_selection_candidates_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let design: serde_json::Value = wire::read_value(r, &S_GET_SELECTION_CANDIDATES_0)?;
        let out = &port::get_selection_candidates(design)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_GET_SELECTION_CANDIDATES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_SNAP_TRANSLATION_DELTA_0: wire::Schema = wire::Schema::Dyn;
static S_SNAP_TRANSLATION_DELTA_2: wire::Schema = wire::Schema::Dyn;
static S_SNAP_TRANSLATION_DELTA_OUT: wire::Schema = wire::Schema::Dyn;

/// `snapTranslationDelta` over the binary wire.
#[wasm_bindgen(js_name = "snapTranslationDeltaWire")]
pub fn snap_translation_delta_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let delta: serde_json::Value = wire::read_value(r, &S_SNAP_TRANSLATION_DELTA_0)?;
        let free: Option<bool> = r.opt_js(|r| r.bool())?;
        let step: serde_json::Value = wire::read_value(r, &S_SNAP_TRANSLATION_DELTA_2)?;
        let out = &port::snap_translation_delta(delta, free, step)?;
        wire::write_value(w, out, &S_SNAP_TRANSLATION_DELTA_OUT)?;
        Ok(())
    })
}

static S_RECTS_INTERSECT_0: wire::Schema = wire::Schema::Dyn;
static S_RECTS_INTERSECT_1: wire::Schema = wire::Schema::Dyn;

/// `rectsIntersect` over the binary wire.
#[wasm_bindgen(js_name = "rectsIntersectWire")]
pub fn rects_intersect_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let a: serde_json::Value = wire::read_value(r, &S_RECTS_INTERSECT_0)?;
        let b: serde_json::Value = wire::read_value(r, &S_RECTS_INTERSECT_1)?;
        let out = &port::rects_intersect(a, b)?;
        w.bool(*out);
        Ok(())
    })
}

static S_PARSE_QDF_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "tubes",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("colorId", wire::Schema::Num),
            ("color", wire::Schema::Str16),
            ("position", wire::Schema::Dyn),
            ("direction", wire::Schema::Dyn),
            ("length", wire::Schema::Num),
            ("visible", wire::Schema::Bool),
            ("curved", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("curveEnd", wire::Schema::Dyn),
        ])),
    ),
    (
        "connectors",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("type", wire::Schema::Num),
            ("position", wire::Schema::Dyn),
            ("direction", wire::Schema::Dyn),
            ("visible", wire::Schema::Bool),
            ("bitmask", wire::Schema::Num),
            ("id1", wire::Schema::Num),
            ("id2", wire::Schema::Num),
        ])),
    ),
    (
        "panels",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("corners", wire::Schema::Dyn),
            ("color", wire::Schema::Str16),
            ("normalFlip", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("material", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("rainbowVertical", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
    (
        "slides",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("topTubeId", wire::Schema::Str16),
            ("handleTubeId", wire::Schema::Str16),
            ("color", wire::Schema::Str16),
            ("flip", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
    (
        "corners",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("jointPos", wire::Schema::Dyn),
            ("socketPos", wire::Schema::Dyn),
            ("dir", wire::Schema::Dyn),
            ("flip", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
    (
        "bridges",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("tubeAId", wire::Schema::Str16),
            ("tubeBId", wire::Schema::Str16),
            ("color", wire::Schema::Str16),
        ])),
    ),
]);

/// `parseQDF` over the binary wire.
#[wasm_bindgen(js_name = "parseQDFWire")]
pub fn parse_qdf_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: String = r.string16()?;
        let out = &port::parse_qdf(text)?;
        wire::write_value(w, out, &S_PARSE_QDF_OUT)?;
        Ok(())
    })
}

static S_DESIGN_TO_QDF_RESULT_0: wire::Schema = wire::Schema::Dyn;
static S_DESIGN_TO_QDF_RESULT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("skipped", wire::Schema::Num),
]);

/// `designToQDFResult` over the binary wire.
#[wasm_bindgen(js_name = "designToQDFResultWire")]
pub fn design_to_qdf_result_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let design: serde_json::Value = wire::read_value(r, &S_DESIGN_TO_QDF_RESULT_0)?;
        let out = &port::design_to_qdf_result(design)?;
        wire::write_value(w, out, &S_DESIGN_TO_QDF_RESULT_OUT)?;
        Ok(())
    })
}

static S_DESIGN_TO_QDF_0: wire::Schema = wire::Schema::Dyn;

/// `designToQDF` over the binary wire.
#[wasm_bindgen(js_name = "designToQDFWire")]
pub fn design_to_qdf_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let design: serde_json::Value = wire::read_value(r, &S_DESIGN_TO_QDF_0)?;
        let out = &port::design_to_qdf(design)?;
        w.string16(out);
        Ok(())
    })
}

static S_COMPUTE_TUBE_ENDPOINT_0: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_TUBE_ENDPOINT_1: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_TUBE_ENDPOINT_OUT: wire::Schema = wire::Schema::Dyn;

/// `computeTubeEndpoint` over the binary wire.
#[wasm_bindgen(js_name = "computeTubeEndpointWire")]
pub fn compute_tube_endpoint_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let pos: serde_json::Value = wire::read_value(r, &S_COMPUTE_TUBE_ENDPOINT_0)?;
        let dir: serde_json::Value = wire::read_value(r, &S_COMPUTE_TUBE_ENDPOINT_1)?;
        let length_cm: f64 = r.f64()?;
        let out = &port::compute_tube_endpoint(pos, dir, length_cm)?;
        wire::write_value(w, out, &S_COMPUTE_TUBE_ENDPOINT_OUT)?;
        Ok(())
    })
}

static S_COMPUTE_CURVED_ENDPOINT_0: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_CURVED_ENDPOINT_1: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_CURVED_ENDPOINT_2: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_CURVED_ENDPOINT_OUT: wire::Schema = wire::Schema::Dyn;

/// `computeCurvedEndpoint` over the binary wire.
#[wasm_bindgen(js_name = "computeCurvedEndpointWire")]
pub fn compute_curved_endpoint_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let pos: serde_json::Value = wire::read_value(r, &S_COMPUTE_CURVED_ENDPOINT_0)?;
        let dir: serde_json::Value = wire::read_value(r, &S_COMPUTE_CURVED_ENDPOINT_1)?;
        let curve_end: serde_json::Value = wire::read_value(r, &S_COMPUTE_CURVED_ENDPOINT_2)?;
        let radius_cm: f64 = r.f64()?;
        let out = &port::compute_curved_endpoint(pos, dir, curve_end, radius_cm)?;
        wire::write_value(w, out, &S_COMPUTE_CURVED_ENDPOINT_OUT)?;
        Ok(())
    })
}

static S_TUBE_FAR_CONNECTOR_0: wire::Schema = wire::Schema::Dyn;
static S_TUBE_FAR_CONNECTOR_OUT: wire::Schema = wire::Schema::Dyn;

/// `tubeFarConnector` over the binary wire.
#[wasm_bindgen(js_name = "tubeFarConnectorWire")]
pub fn tube_far_connector_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let t: serde_json::Value = wire::read_value(r, &S_TUBE_FAR_CONNECTOR_0)?;
        let out = &port::tube_far_connector(t)?;
        wire::write_value(w, out, &S_TUBE_FAR_CONNECTOR_OUT)?;
        Ok(())
    })
}
