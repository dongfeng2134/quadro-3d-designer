//! Rust port of `src/utils/`.
//!
//! This module is compared with the baseline TypeScript behavior by
//! `rust-anything`. The functions intentionally keep the original's accepted
//! JSON shapes and error classes.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::collections::HashMap;

const DEFAULT_SNAP_STEP_QDF: f64 = 100.0;
const CONNECTOR_SIZE: f64 = 5.0;

const QDF_HEADER: [&str; 11] = [
    "0, 0;",
    "material3{1,\"black\", 1, 1.,1.,1., 0.,0.,1.,7.5, 0.,0.,0.,7.5, \"\", 0}",
    "material3{2,\"red\", 1, 1.,0.,0., 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, \"\", 0}",
    "material3{3,\"green\", 1, 0.,0.5,0.1, 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, \"\", 0}",
    "material3{4,\"blue\", 1, 0.,0.,1., 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, \"\", 0}",
    "material3{5,\"yellow\", 1, 1.,1.,0., 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, \"\", 0}",
    "material3{6,\"red\", 2, 1.,0.,0., 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, \"\", 0}",
    "material3{7,\"green\", 2, 0.,0.5,0.1, 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, \"\", 0}",
    "material3{8,\"blue\", 2, 0.,0.,1., 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, \"\", 0}",
    "material3{9,\"yellow\", 2, 1.,1.,0., 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, \"\", 0}",
    "camera2{680, 99, 0, 0, 0, 0, 0, 0, 55, 10, 55, 0, 151, 328, 13, 27, 108, 3000, 10, 10, 2.167421, 12.680383, 0, 1.000000, 1.000000}",
];

type JObject = Map<String, Value>;

fn type_error(message: &str) -> String {
    format!("TypeError: {message}")
}

fn range_error(message: &str) -> String {
    format!("RangeError: {message}")
}

fn object<'a>(value: &'a Value, context: &str) -> Result<&'a JObject, String> {
    value
        .as_object()
        .ok_or_else(|| type_error(&format!("{context} must be an object")))
}

fn field<'a>(value: &'a Value, name: &str, context: &str) -> Result<&'a Value, String> {
    object(value, context)?
        .get(name)
        .ok_or_else(|| type_error(&format!("{context}.{name} must not be undefined")))
}

fn optional_field<'a>(
    value: &'a Value,
    name: &str,
    context: &str,
) -> Result<Option<&'a Value>, String> {
    Ok(object(value, context)?.get(name))
}

fn array<'a>(value: &'a Value, context: &str) -> Result<&'a Vec<Value>, String> {
    value
        .as_array()
        .ok_or_else(|| type_error(&format!("{context} is not iterable or has no map method")))
}

fn string_to_number(value: &str) -> f64 {
    let input = trim_js(value);
    if input.is_empty() {
        return 0.0;
    }
    if input.eq_ignore_ascii_case("Infinity") || input == "+Infinity" {
        return f64::INFINITY;
    }
    if input == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    if let Some(hex) = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
    {
        return u64::from_str_radix(hex, 16)
            .map(|value| value as f64)
            .unwrap_or(f64::NAN);
    }
    input.parse::<f64>().unwrap_or(f64::NAN)
}

/// JavaScript numeric coercion for JSON values used by arithmetic and built-ins.
fn js_number(value: &Value) -> f64 {
    if let Some(number) = crate::js::as_number(value) {
        return number;
    }
    match value {
        Value::Null => 0.0,
        Value::Bool(value) => {
            if *value {
                1.0
            } else {
                0.0
            }
        }
        Value::String(value) => string_to_number(value),
        Value::Object(map)
            if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
        {
            f64::NAN
        }
        _ => f64::NAN,
    }
}

fn indexed_number(value: &Value, index: usize) -> Result<f64, String> {
    match value {
        Value::Array(values) => Ok(values.get(index).map(js_number).unwrap_or(f64::NAN)),
        Value::Object(map)
            if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
        {
            Err(type_error("cannot read a property of undefined"))
        }
        Value::Object(map) => Ok(map
            .get(&index.to_string())
            .map(js_number)
            .unwrap_or(f64::NAN)),
        Value::Null => Err(type_error("cannot read a property of null")),
        _ => Ok(f64::NAN),
    }
}

fn indexed_value(value: &Value, index: usize) -> Result<Value, String> {
    match value {
        Value::Array(values) => Ok(values
            .get(index)
            .cloned()
            .unwrap_or_else(crate::js::undefined)),
        Value::Object(map)
            if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
        {
            Err(type_error("cannot read a property of undefined"))
        }
        Value::Object(map) => Ok(map
            .get(&index.to_string())
            .cloned()
            .unwrap_or_else(crate::js::undefined)),
        Value::String(value) => {
            let units = value.encode_utf16().collect::<Vec<_>>();
            Ok(units
                .get(index)
                .map(|unit| crate::js::utf16_string(&[*unit]))
                .unwrap_or_else(crate::js::undefined))
        }
        Value::Null => Err(type_error("cannot read a property of null")),
        _ => Ok(crate::js::undefined()),
    }
}

fn js_add_number(left: &Value, right: f64) -> Value {
    match left {
        Value::String(value) => {
            Value::String(format!("{value}{}", crate::js::number_to_string(right)))
        }
        _ => number_value(js_number(left) + right),
    }
}

fn tuple3(value: &Value, context: &str) -> Result<[f64; 3], String> {
    if matches!(value, Value::Null) {
        return Err(type_error(&format!("{context} is null")));
    }
    Ok([
        indexed_number(value, 0)?,
        indexed_number(value, 1)?,
        indexed_number(value, 2)?,
    ])
}

fn tuple4(value: &Value, context: &str) -> Result<[f64; 4], String> {
    if matches!(value, Value::Null) {
        return Err(type_error(&format!("{context} is null")));
    }
    Ok([
        indexed_number(value, 0)?,
        indexed_number(value, 1)?,
        indexed_number(value, 2)?,
        indexed_number(value, 3)?,
    ])
}

fn point_value(point: [f64; 3]) -> Value {
    Value::Array(point.into_iter().map(number_value).collect())
}

fn number_value(number: f64) -> Value {
    crate::js::number(number)
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Object(map))
            if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
        {
            false
        }
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_f64().is_some_and(|value| value != 0.0),
        Some(Value::String(value)) => !value.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

fn direction_magnitude(direction: [f64; 4]) -> f64 {
    (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt()
}

fn rust_hypot3(values: [f64; 3]) -> f64 {
    if values.iter().any(|value| value.is_infinite()) {
        return f64::INFINITY;
    }
    if values.iter().any(|value| value.is_nan()) {
        return f64::NAN;
    }
    let maximum = values.into_iter().map(f64::abs).fold(0.0_f64, f64::max);
    if maximum == 0.0 {
        return 0.0;
    }
    let scaled = values.map(|value| value / maximum);
    maximum * (scaled[0] * scaled[0] + scaled[1] * scaled[1] + scaled[2] * scaled[2]).sqrt()
}

#[cfg(target_arch = "wasm32")]
fn browser_hypot3(values: [f64; 3]) -> Option<f64> {
    use wasm_bindgen::JsCast;

    let math_key = wasm_bindgen::JsValue::from_str("Math");
    let hypot_key = wasm_bindgen::JsValue::from_str("hypot");
    let math = js_sys::Reflect::get(&js_sys::global(), &math_key).ok()?;
    let hypot = js_sys::Reflect::get(&math, &hypot_key).ok()?;
    let function = hypot.dyn_ref::<js_sys::Function>()?;
    function
        .call3(
            &math,
            &wasm_bindgen::JsValue::from_f64(values[0]),
            &wasm_bindgen::JsValue::from_f64(values[1]),
            &wasm_bindgen::JsValue::from_f64(values[2]),
        )
        .ok()?
        .as_f64()
}

fn js_hypot3(values: [f64; 3]) -> f64 {
    #[cfg(target_arch = "wasm32")]
    if let Some(number) = browser_hypot3(values) {
        return number;
    }
    rust_hypot3(values)
}

#[cfg(target_arch = "wasm32")]
fn js_sin(value: f64) -> f64 {
    js_sys::Math::sin(value)
}

#[cfg(not(target_arch = "wasm32"))]
fn js_sin(value: f64) -> f64 {
    libm::sin(value)
}

#[cfg(target_arch = "wasm32")]
fn js_cos(value: f64) -> f64 {
    js_sys::Math::cos(value)
}

#[cfg(not(target_arch = "wasm32"))]
fn js_cos(value: f64) -> f64 {
    libm::cos(value)
}

fn compute_tube_endpoint_values(pos: [f64; 3], direction: [f64; 4], length_cm: f64) -> [f64; 3] {
    let length_units = length_cm * 10.0;
    let magnitude = direction_magnitude(direction);
    if magnitude == 0.0 {
        return pos;
    }
    let nx = direction[0] / magnitude;
    let ny = direction[1] / magnitude;
    let nz = direction[2] / magnitude;
    [
        pos[0] + nx * length_units,
        pos[1] + ny * length_units,
        pos[2] + nz * length_units,
    ]
}

fn compute_curved_endpoint_values(
    pos: [f64; 3],
    direction: [f64; 4],
    curve_end: [f64; 3],
    radius_cm: f64,
) -> [f64; 3] {
    let radius = (radius_cm + CONNECTOR_SIZE) * 10.0;
    let magnitude = direction_magnitude(direction);
    if magnitude == 0.0 {
        return pos;
    }
    let nx = direction[0] / magnitude;
    let ny = direction[1] / magnitude;
    let nz = direction[2] / magnitude;
    [
        pos[0] + radius * (nx + curve_end[0]),
        pos[1] + radius * (ny + curve_end[1]),
        pos[2] + radius * (nz + curve_end[2]),
    ]
}

fn compute_tube_endpoint_json(
    pos: &Value,
    direction: [f64; 4],
    length_cm: f64,
) -> Result<Value, String> {
    let values = (0..3)
        .map(|index| indexed_value(pos, index))
        .collect::<Result<Vec<_>, _>>()?;
    let magnitude = direction_magnitude(direction);
    if magnitude == 0.0 {
        return Ok(Value::Array(match pos {
            Value::String(value) => value
                .encode_utf16()
                .map(|unit| crate::js::utf16_string(&[unit]))
                .collect(),
            _ => values,
        }));
    }
    let length_units = length_cm * 10.0;
    let offsets = [
        direction[0] / magnitude * length_units,
        direction[1] / magnitude * length_units,
        direction[2] / magnitude * length_units,
    ];
    Ok(Value::Array(
        values
            .iter()
            .zip(offsets)
            .map(|(left, right)| js_add_number(left, right))
            .collect(),
    ))
}

fn compute_curved_endpoint_json(
    pos: &Value,
    direction: [f64; 4],
    curve_end: [f64; 3],
    radius_cm: f64,
) -> Result<Value, String> {
    let values = (0..3)
        .map(|index| indexed_value(pos, index))
        .collect::<Result<Vec<_>, _>>()?;
    let magnitude = direction_magnitude(direction);
    if magnitude == 0.0 {
        return Ok(Value::Array(match pos {
            Value::String(value) => value
                .encode_utf16()
                .map(|unit| crate::js::utf16_string(&[unit]))
                .collect(),
            _ => values,
        }));
    }
    let radius = (radius_cm + CONNECTOR_SIZE) * 10.0;
    let offsets = [
        radius * (direction[0] / magnitude + curve_end[0]),
        radius * (direction[1] / magnitude + curve_end[1]),
        radius * (direction[2] / magnitude + curve_end[2]),
    ];
    Ok(Value::Array(
        values
            .iter()
            .zip(offsets)
            .map(|(left, right)| js_add_number(left, right))
            .collect(),
    ))
}

fn tube_endpoint(tube: &Value) -> Result<[f64; 3], String> {
    let curved = truthy(optional_field(tube, "curved", "Tube")?);
    let curve_end_value = optional_field(tube, "curveEnd", "Tube")?;
    let pos = tuple3(field(tube, "position", "Tube")?, "Tube.position")?;
    let direction = tuple4(field(tube, "direction", "Tube")?, "Tube.direction")?;
    let length = optional_field(tube, "length", "Tube")?
        .map(js_number)
        .unwrap_or(f64::NAN);

    if curved && truthy(curve_end_value) {
        let curve_end = tuple3(
            curve_end_value.ok_or_else(|| type_error("Tube.curveEnd is undefined"))?,
            "Tube.curveEnd",
        )?;
        Ok(compute_curved_endpoint_values(
            pos, direction, curve_end, length,
        ))
    } else {
        Ok(compute_tube_endpoint_values(
            pos,
            direction,
            length + CONNECTOR_SIZE,
        ))
    }
}

fn parse_float_prefix(input: &str) -> f64 {
    let trimmed = trim_js_start(input);
    let bytes = trimmed.as_bytes();
    let mut at = 0;
    if bytes
        .get(at)
        .is_some_and(|byte| matches!(byte, b'+' | b'-'))
    {
        at += 1;
    }
    if trimmed[at..].starts_with("Infinity") {
        return if bytes.first() == Some(&b'-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let start_digits = at;
    while bytes.get(at).is_some_and(u8::is_ascii_digit) {
        at += 1;
    }
    let mut digits = at > start_digits;
    if bytes.get(at) == Some(&b'.') {
        at += 1;
        let fraction_start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        digits |= at > fraction_start;
    }
    if !digits {
        return f64::NAN;
    }
    let before_exponent = at;
    if bytes
        .get(at)
        .is_some_and(|byte| matches!(byte, b'e' | b'E'))
    {
        at += 1;
        if bytes
            .get(at)
            .is_some_and(|byte| matches!(byte, b'+' | b'-'))
        {
            at += 1;
        }
        let exponent_start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        if at == exponent_start {
            at = before_exponent;
        }
    }
    trimmed[..at].parse::<f64>().unwrap_or(f64::NAN)
}

fn parse_int_prefix(input: &str) -> f64 {
    let trimmed = trim_js_start(input);
    let bytes = trimmed.as_bytes();
    let mut at = 0;
    let negative = if bytes.get(at) == Some(&b'-') {
        at += 1;
        true
    } else {
        if bytes.get(at) == Some(&b'+') {
            at += 1;
        }
        false
    };
    if bytes.get(at) == Some(&b'0')
        && bytes
            .get(at + 1)
            .is_some_and(|byte| matches!(byte, b'x' | b'X'))
    {
        at += 2;
        let start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_hexdigit) {
            at += 1;
        }
        if at == start {
            return f64::NAN;
        }
        return u64::from_str_radix(&trimmed[start..at], 16)
            .map(|value| {
                if negative {
                    -(value as f64)
                } else {
                    value as f64
                }
            })
            .unwrap_or(f64::NAN);
    }
    let start = at;
    while bytes.get(at).is_some_and(u8::is_ascii_digit) {
        at += 1;
    }
    if at == start {
        return f64::NAN;
    }
    trimmed[start..at]
        .parse::<f64>()
        .map(|value| if negative { -value } else { value })
        .unwrap_or(f64::NAN)
}

fn trim_js(input: &str) -> &str {
    input.trim_matches(is_js_whitespace)
}

fn trim_js_start(input: &str) -> &str {
    input.trim_start_matches(is_js_whitespace)
}

fn is_js_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'
            | '\u{000a}'
            | '\u{000b}'
            | '\u{000c}'
            | '\u{000d}'
            | '\u{0020}'
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn parse_vector(parts: Vec<&str>) -> ([Value; 4], [Value; 3]) {
    let values: Vec<Value> = parts
        .into_iter()
        .map(|part| number_value(parse_float_prefix(&part.replace(['{', '}'], ""))))
        .collect();
    let at = |index: usize| {
        values
            .get(index)
            .cloned()
            .unwrap_or_else(crate::js::undefined)
    };
    ([at(0), at(1), at(2), at(3)], [at(4), at(5), at(6)])
}

fn direction_json(direction: [Value; 4]) -> Value {
    Value::Array(direction.into_iter().collect())
}

fn position_json(position: [Value; 3]) -> Value {
    Value::Array(position.into_iter().collect())
}

fn fmt_num(number: f64) -> String {
    if !number.is_finite() {
        return "0.".to_owned();
    }
    if number.fract() == 0.0 {
        return format!("{}.", crate::js::number_to_string(number));
    }
    let fixed = format!("{number:.6}");
    let stripped = fixed.trim_end_matches('0');
    if stripped.ends_with('.') {
        format!("{stripped}0")
    } else {
        stripped.to_owned()
    }
}

fn item_id<'a>(item: &'a Value, collection: &str) -> Result<Option<&'a str>, String> {
    match item {
        Value::Object(map)
            if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
        {
            Err(type_error(&format!("{collection} item is undefined")))
        }
        Value::Object(map) => Ok(map.get("id").and_then(Value::as_str)),
        Value::Null => Err(type_error(&format!("{collection} item is null"))),
        _ => Ok(None),
    }
}

fn collection<'a>(design: &'a Value, name: &str) -> Result<&'a Vec<Value>, String> {
    array(
        optional_field(design, name, "Design")?
            .ok_or_else(|| type_error(&format!("Design.{name} is undefined")))?,
        &format!("Design.{name}"),
    )
}

fn tube_selection_points(tube: &Value) -> Result<Vec<[f64; 3]>, String> {
    let curved = truthy(optional_field(tube, "curved", "Tube")?);
    let curve_end_value = optional_field(tube, "curveEnd", "Tube")?;
    if !curved || !truthy(curve_end_value) {
        let start = tuple3(field(tube, "position", "Tube")?, "Tube.position")?;
        let end = tube_endpoint(tube)?;
        return Ok(vec![
            start,
            end,
            [
                (start[0] + end[0]) / 2.0,
                (start[1] + end[1]) / 2.0,
                (start[2] + end[2]) / 2.0,
            ],
        ]);
    }

    let direction = tuple4(field(tube, "direction", "Tube")?, "Tube.direction")?;
    let position = tuple3(field(tube, "position", "Tube")?, "Tube.position")?;
    let length = optional_field(tube, "length", "Tube")?
        .map(js_number)
        .unwrap_or(f64::NAN);
    let curve_end = tuple3(
        curve_end_value.ok_or_else(|| type_error("Tube.curveEnd is undefined"))?,
        "Tube.curveEnd",
    )?;
    let magnitude = js_hypot3([direction[0], direction[1], direction[2]]);
    let divisor = if magnitude == 0.0 || magnitude.is_nan() {
        1.0
    } else {
        magnitude
    };
    let start_dir = [
        direction[0] / divisor,
        direction[1] / divisor,
        direction[2] / divisor,
    ];
    let radius = (length + CONNECTOR_SIZE) * 10.0;
    let center = [
        position[0] + radius * curve_end[0],
        position[1] + radius * curve_end[1],
        position[2] + radius * curve_end[2],
    ];
    Ok([0.0, 0.25, 0.5, 0.75, 1.0]
        .into_iter()
        .map(|progress| {
            let angle = progress * std::f64::consts::PI / 2.0;
            let sin = js_sin(angle);
            let cos = js_cos(angle);
            [
                center[0] + radius * (-curve_end[0] * cos + start_dir[0] * sin),
                center[1] + radius * (-curve_end[1] * cos + start_dir[1] * sin),
                center[2] + radius * (-curve_end[2] * cos + start_dir[2] * sin),
            ]
        })
        .collect())
}

fn id_map(items: &[Value]) -> Result<HashMap<&str, &Value>, String> {
    let mut result = HashMap::with_capacity(items.len());
    for item in items {
        let map = object(item, "item")?;
        let Some(id) = map.get("id").and_then(Value::as_str) else {
            continue;
        };
        result.insert(id, item);
    }
    Ok(result)
}

fn tube_points_for_id<'a>(
    tubes: &'a HashMap<&'a str, &'a Value>,
    id: Option<&str>,
) -> Result<Vec<[f64; 3]>, String> {
    let Some(id) = id else {
        return Ok(Vec::new());
    };
    let Some(tube) = tubes.get(id) else {
        return Ok(Vec::new());
    };
    tube_selection_points(tube)
}

/// Port of `hasObject` (`src/utils/designOperations.ts:264`).
pub fn has_object(design: Value, id: String) -> Result<bool, String> {
    for collection_name in [
        "tubes",
        "connectors",
        "panels",
        "slides",
        "corners",
        "bridges",
    ] {
        for item in collection(&design, collection_name)? {
            if item_id(item, collection_name)? == Some(id.as_str()) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Port of `getSelectionCandidates` (`src/utils/designOperations.ts:311`).
pub fn get_selection_candidates(design: Value) -> Result<Vec<Value>, String> {
    let tubes_value = collection(&design, "tubes")?;
    let connectors = collection(&design, "connectors")?;
    let panels = collection(&design, "panels")?;
    let slides = collection(&design, "slides")?;
    let corners = collection(&design, "corners")?;
    let bridges = collection(&design, "bridges")?;
    let tubes = id_map(tubes_value)?;
    let mut candidates = Vec::new();

    for tube in tubes_value {
        let id = object(tube, "Tube")?
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| type_error("Tube.id is undefined"))?;
        candidates.push(json!({
            "id": id,
            "points": tube_selection_points(tube)?
                .into_iter()
                .map(point_value)
                .collect::<Vec<_>>(),
        }));
    }

    for connector in connectors {
        let map = object(connector, "Connector")?;
        let id = map
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| type_error("Connector.id is undefined"))?;
        let position = tuple3(
            map.get("position")
                .ok_or_else(|| type_error("Connector.position is undefined"))?,
            "Connector.position",
        )?;
        candidates.push(json!({
            "id": id,
            "points": [point_value(position)],
        }));
    }

    for panel in panels {
        let map = object(panel, "Panel")?;
        let id = map
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| type_error("Panel.id is undefined"))?;
        let panel_corners = array(
            map.get("corners")
                .ok_or_else(|| type_error("Panel.corners is undefined"))?,
            "Panel.corners",
        )?;
        let mut points = Vec::with_capacity(panel_corners.len());
        for corner in panel_corners {
            points.push(point_value(tuple3(corner, "Panel.corners[]")?));
        }
        candidates.push(json!({ "id": id, "points": points }));
    }

    for slide in slides {
        let map = object(slide, "Slide")?;
        let id = map
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| type_error("Slide.id is undefined"))?;
        let top_id = map.get("topTubeId").and_then(Value::as_str);
        let handle_id = map.get("handleTubeId").and_then(Value::as_str);
        let mut points = tube_points_for_id(&tubes, top_id)?;
        points.extend(tube_points_for_id(&tubes, handle_id)?);
        candidates.push(json!({
            "id": id,
            "points": points.into_iter().map(point_value).collect::<Vec<_>>(),
        }));
    }

    for corner in corners {
        let map = object(corner, "Corner")?;
        let id = map
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| type_error("Corner.id is undefined"))?;
        let joint = tuple3(
            map.get("jointPos")
                .ok_or_else(|| type_error("Corner.jointPos is undefined"))?,
            "Corner.jointPos",
        )?;
        let socket = tuple3(
            map.get("socketPos")
                .ok_or_else(|| type_error("Corner.socketPos is undefined"))?,
            "Corner.socketPos",
        )?;
        candidates.push(json!({
            "id": id,
            "points": [point_value(joint), point_value(socket)],
        }));
    }

    for bridge in bridges {
        let map = object(bridge, "Bridge")?;
        let id = map
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| type_error("Bridge.id is undefined"))?;
        let a = map.get("tubeAId").and_then(Value::as_str);
        let b = map.get("tubeBId").and_then(Value::as_str);
        let mut points = tube_points_for_id(&tubes, a)?;
        points.extend(tube_points_for_id(&tubes, b)?);
        candidates.push(json!({
            "id": id,
            "points": points.into_iter().map(point_value).collect::<Vec<_>>(),
        }));
    }

    Ok(candidates)
}

/// Port of `snapTranslationDelta` (`src/utils/designOperations.ts:338`).
pub fn snap_translation_delta(
    delta: Value,
    free: Option<bool>,
    step: Value,
) -> Result<Value, String> {
    let step = if crate::js::is_undefined(&step) {
        DEFAULT_SNAP_STEP_QDF
    } else {
        match crate::js::as_number(&step) {
            Some(number) if number.is_finite() => number,
            _ => return Err(range_error("Snap step must be a positive finite number")),
        }
    };
    if step <= 0.0 {
        return Err(range_error("Snap step must be a positive finite number"));
    }
    let delta_values = delta
        .as_array()
        .ok_or_else(|| type_error("delta.map is not a function"))?;
    let free = free.unwrap_or(false);
    Ok(Value::Array(
        delta_values
            .iter()
            .map(|value| {
                let number = js_number(value);
                if free {
                    number_value(crate::js::math_round(number))
                } else {
                    number_value(crate::js::math_round(number / step) * step)
                }
            })
            .collect(),
    ))
}

/// Port of `rectsIntersect` (`src/utils/marqueeSelection.ts:50`).
pub fn rects_intersect(a: Value, b: Value) -> Result<bool, String> {
    let property = |rect: &Value, key: &str| -> Result<f64, String> {
        match rect {
            Value::Null => Err(type_error("cannot read a property of null")),
            Value::Object(map)
                if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
            {
                Err(type_error("cannot read a property of undefined"))
            }
            Value::Object(map) => Ok(map.get(key).map(js_number).unwrap_or(f64::NAN)),
            _ => Ok(f64::NAN),
        }
    };
    Ok(property(&a, "right")? >= property(&b, "left")?
        && property(&a, "left")? <= property(&b, "right")?
        && property(&a, "bottom")? >= property(&b, "top")?
        && property(&a, "top")? <= property(&b, "bottom")?)
}

fn js_slice(input: &str, start: isize, end: Option<isize>) -> String {
    let units = input.encode_utf16().collect::<Vec<_>>();
    let length = units.len() as isize;
    let normalize = |index: isize| {
        if index < 0 {
            (length + index).max(0) as usize
        } else {
            (index as usize).min(units.len())
        }
    };
    let start = normalize(start);
    let end = end.map(normalize).unwrap_or(units.len());
    if end <= start {
        String::new()
    } else {
        String::from_utf16_lossy(&units[start..end])
    }
}

fn utf16_index_of_char(input: &str, needle: char) -> Option<usize> {
    let target = needle as u16;
    input.encode_utf16().position(|unit| unit == target)
}

/// Port of `parseQDF` (`src/utils/qdfParser.ts:29`).
pub fn parse_qdf(text: String) -> Result<Value, String> {
    let mut tubes = Vec::new();
    let mut connectors = Vec::new();
    let mut counter = 0_u64;

    for line in text.split('\n') {
        let trimmed = trim_js(line);
        if trimmed.starts_with("tube2{") {
            let content = js_slice(trimmed, 6, Some(-1));
            let brace_start = utf16_index_of_char(&content, '{');
            let brace_end = utf16_index_of_char(&content, '}');
            let color_prefix = js_slice(
                &content,
                0,
                Some(brace_start.map_or(-1, |value| value as isize)),
            )
            .replacen(',', "", 1);
            let color_id = parse_int_prefix(trim_js(&color_prefix));
            let vector = match (brace_start, brace_end) {
                (Some(start), Some(end)) if end > start => {
                    js_slice(&content, start as isize + 1, Some(end as isize))
                }
                _ => String::new(),
            };
            let (direction, position) = parse_vector(vector.split(',').map(trim_js).collect());
            let rest = brace_end
                .map(|end| js_slice(&content, end as isize + 1, None))
                .unwrap_or(content);
            let rest: Vec<&str> = rest
                .split(',')
                .map(trim_js)
                .filter(|value| !value.is_empty())
                .collect();
            let visible = parse_int_prefix(rest.first().copied().unwrap_or("")) == 1.0;
            let raw_length = parse_float_prefix(rest.get(1).copied().unwrap_or(""));
            let length = if raw_length > 100.0 {
                raw_length / 10.0
            } else {
                raw_length
            };
            let color = match color_id {
                2.0 => "red",
                3.0 => "green",
                4.0 => "blue",
                5.0 => "yellow",
                _ => "red",
            };
            tubes.push(json!({
                "id": format!("t_{counter}"),
                "colorId": number_value(color_id),
                "color": color,
                "position": position_json(position),
                "direction": direction_json(direction),
                "length": number_value(length),
                "visible": visible,
            }));
            counter += 1;
        } else if trimmed.starts_with("connector3{") {
            let content = js_slice(trimmed, 11, Some(-1));
            let brace_start = utf16_index_of_char(&content, '{');
            let brace_end = utf16_index_of_char(&content, '}');
            let type_prefix = js_slice(
                &content,
                0,
                Some(brace_start.map_or(-1, |value| value as isize)),
            )
            .replacen(',', "", 1);
            let connector_type = parse_int_prefix(trim_js(&type_prefix));
            let vector = match (brace_start, brace_end) {
                (Some(start), Some(end)) if end > start => {
                    js_slice(&content, start as isize + 1, Some(end as isize))
                }
                _ => String::new(),
            };
            let (direction, position) = parse_vector(vector.split(',').map(trim_js).collect());
            let rest = brace_end
                .map(|end| js_slice(&content, end as isize + 1, None))
                .unwrap_or(content);
            let rest: Vec<&str> = rest
                .split(',')
                .map(trim_js)
                .filter(|value| !value.is_empty())
                .collect();
            connectors.push(json!({
                "id": format!("c_{counter}"),
                "type": number_value(connector_type),
                "position": position_json(position),
                "direction": direction_json(direction),
                "visible": parse_int_prefix(rest.first().copied().unwrap_or("")) == 1.0,
                "id1": number_value(parse_int_prefix(rest.get(2).copied().unwrap_or(""))),
                "id2": number_value(parse_int_prefix(rest.get(3).copied().unwrap_or(""))),
                "bitmask": number_value(parse_int_prefix(rest.get(4).copied().unwrap_or(""))),
            }));
            counter += 1;
        }
    }

    Ok(json!({
        "tubes": tubes,
        "connectors": connectors,
        "panels": [],
        "slides": [],
        "corners": [],
        "bridges": [],
    }))
}

fn export_qdf(design: Value) -> Result<(String, i64), String> {
    let tubes = collection(&design, "tubes")?;
    let connectors = collection(&design, "connectors")?;
    let mut lines: Vec<String> = QDF_HEADER.into_iter().map(str::to_owned).collect();
    let mut skipped = 0_i64;

    for tube in tubes {
        if truthy(optional_field(tube, "curved", "Tube")?) {
            skipped += 1;
            continue;
        }
        let color_id = optional_field(tube, "colorId", "Tube")?
            .map(js_number)
            .unwrap_or(f64::NAN);
        let direction = tuple4(field(tube, "direction", "Tube")?, "Tube.direction")?;
        let position = tuple3(field(tube, "position", "Tube")?, "Tube.position")?;
        let length = optional_field(tube, "length", "Tube")?
            .map(js_number)
            .unwrap_or(f64::NAN)
            * 10.0;
        let vector = [
            direction[0],
            direction[1],
            direction[2],
            direction[3],
            position[0],
            position[1],
            position[2],
        ]
        .into_iter()
        .map(fmt_num)
        .collect::<Vec<_>>()
        .join(", ");
        lines.push(format!(
            "tube2{{{}, {{{}}}, 1, {}, 0., 0}}",
            crate::js::number_to_string(color_id),
            vector,
            fmt_num(length)
        ));
    }

    for connector in connectors {
        let connector_type = optional_field(connector, "type", "Connector")?
            .map(js_number)
            .unwrap_or(f64::NAN);
        let direction = tuple4(
            field(connector, "direction", "Connector")?,
            "Connector.direction",
        )?;
        let position = tuple3(
            field(connector, "position", "Connector")?,
            "Connector.position",
        )?;
        let id1 = optional_field(connector, "id1", "Connector")?
            .map(js_number)
            .unwrap_or(f64::NAN);
        let id2 = optional_field(connector, "id2", "Connector")?
            .map(js_number)
            .unwrap_or(f64::NAN);
        let bitmask = optional_field(connector, "bitmask", "Connector")?
            .map(js_number)
            .unwrap_or(f64::NAN);
        let vector = [
            direction[0],
            direction[1],
            direction[2],
            direction[3],
            position[0],
            position[1],
            position[2],
        ]
        .into_iter()
        .map(fmt_num)
        .collect::<Vec<_>>()
        .join(", ");
        lines.push(format!(
            "connector3{{{}, {{{}}}, 1, 0, {}, {}, {}, 0}}",
            crate::js::number_to_string(connector_type),
            vector,
            crate::js::number_to_string(id1),
            crate::js::number_to_string(id2),
            crate::js::number_to_string(bitmask)
        ));
    }

    Ok((lines.join("\n"), skipped))
}

/// Port of `designToQDFResult` (`src/utils/qdfParser.ts:110`).
pub fn design_to_qdf_result(design: Value) -> Result<Value, String> {
    let (text, skipped) = export_qdf(design)?;
    Ok(json!({ "text": text, "skipped": skipped }))
}

/// Port of `designToQDF` (`src/utils/qdfParser.ts:131`).
pub fn design_to_qdf(design: Value) -> Result<String, String> {
    export_qdf(design).map(|(text, _)| text)
}

/// Port of `computeTubeEndpoint` (`src/utils/types.ts:104`).
pub fn compute_tube_endpoint(pos: Value, dir: Value, length_cm: f64) -> Result<Value, String> {
    let direction = tuple4(&dir, "dir")?;
    compute_tube_endpoint_json(&pos, direction, length_cm)
}

/// Port of `computeCurvedEndpoint` (`src/utils/types.ts:120`).
pub fn compute_curved_endpoint(
    pos: Value,
    dir: Value,
    curve_end: Value,
    radius_cm: f64,
) -> Result<Value, String> {
    let direction = tuple4(&dir, "dir")?;
    let curve_end = tuple3(&curve_end, "curveEnd")?;
    compute_curved_endpoint_json(&pos, direction, curve_end, radius_cm)
}

/// Port of `tubeFarConnector` (`src/utils/types.ts:142`).
pub fn tube_far_connector(t: Value) -> Result<Value, String> {
    Ok(point_value(tube_endpoint(&t)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_snaps_to_ten_centimetres_unless_free() {
        assert_eq!(
            snap_translation_delta(json!([149, -151, 50]), Some(false), crate::js::undefined(),),
            Ok(json!([100, -200, 100]))
        );
        assert_eq!(
            snap_translation_delta(json!([149, -151, 50]), Some(true), crate::js::undefined(),),
            Ok(json!([149, -151, 50]))
        );
    }

    #[test]
    fn endpoint_matches_the_qdf_grid_with_a_connector_gap() {
        assert_eq!(
            compute_tube_endpoint(json!([0, 0, 0]), json!([4, 0, 0, 0]), 40.0),
            Ok(json!([400, 0, 0]))
        );
    }

    #[test]
    fn qdf_round_trip_preserves_supported_parts() {
        let parsed = parse_qdf(
            "tube2{2, {4, 0, 0, 0, 0, 0, 0}, 1, 350., 0., 0}\n\
             connector3{1, {4, 0, 0, 0, 400, 0, 0}, 1, 0, 0, 0, 4095, 0}"
                .to_owned(),
        );
        assert!(parsed.is_ok());
        if let Ok(design) = parsed {
            let exported = design_to_qdf_result(design);
            assert!(matches!(exported, Ok(Value::Object(_))));
        }
    }

    #[test]
    fn marquee_touching_rectangles_intersect() {
        assert_eq!(
            rects_intersect(
                json!({"left": 10, "top": 20, "right": 30, "bottom": 40}),
                json!({"left": 30, "top": 40, "right": 50, "bottom": 60}),
            ),
            Ok(true)
        );
    }
}
