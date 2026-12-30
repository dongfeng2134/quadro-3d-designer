//! Rust port of `migration/domainAdapter.ts`.
//!
//! The JSON boundary mirrors the React reducer while the Rust-facing model is
//! typed. Geometry delegates to the already-gated `quadro-core` crate.

#![forbid(unsafe_code)]

use crate::pinned;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

const COLORS: [&str; 4] = ["red", "green", "blue", "yellow"];
const HISTORY_LIMIT: usize = 50;
const CONNECTOR_SIZE: f64 = 5.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tube {
    id: String,
    color_id: f64,
    color: String,
    position: [f64; 3],
    direction: [f64; 4],
    length: f64,
    visible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    curved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    curve_end: Option<[f64; 3]>,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connector {
    id: String,
    #[serde(rename = "type")]
    kind: f64,
    position: [f64; 3],
    direction: [f64; 4],
    visible: bool,
    bitmask: f64,
    id1: f64,
    id2: f64,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Panel {
    id: String,
    corners: [[f64; 3]; 4],
    color: String,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Slide {
    id: String,
    top_tube_id: String,
    handle_tube_id: String,
    color: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    flip: Option<bool>,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Corner {
    id: String,
    joint_pos: [f64; 3],
    socket_pos: [f64; 3],
    dir: [f64; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    flip: Option<bool>,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Bridge {
    id: String,
    tube_a_id: String,
    tube_b_id: String,
    color: String,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Design {
    tubes: Vec<Tube>,
    connectors: Vec<Connector>,
    panels: Vec<Panel>,
    slides: Vec<Slide>,
    corners: Vec<Corner>,
    bridges: Vec<Bridge>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct State {
    design: Design,
    past: Vec<Design>,
    future: Vec<Design>,
    selected_color: String,
    selected_length: f64,
    selected_id: Option<String>,
    selected_ids: Vec<String>,
    highlighted_ids: Vec<String>,
    panel_first_tube: Option<String>,
    slide_first_tube: Option<String>,
    bridge_first_tube: Option<String>,
    diagonal: bool,
    curved: bool,
    toast: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            design: Design::default(),
            past: Vec::new(),
            future: Vec::new(),
            selected_color: "random".to_owned(),
            selected_length: 35.0,
            selected_id: None,
            selected_ids: Vec::new(),
            highlighted_ids: Vec::new(),
            panel_first_tube: None,
            slide_first_tube: None,
            bridge_first_tube: None,
            diagonal: false,
            curved: false,
            toast: None,
        }
    }
}

struct IdGenerator {
    next: f64,
    connector_seq: u64,
}

impl IdGenerator {
    fn new(seed: f64) -> Self {
        Self {
            next: seed,
            connector_seq: 0,
        }
    }

    fn uid(&mut self, prefix: &str) -> String {
        let value = self.next;
        self.next += 1.0;
        format!("{prefix}_{}", crate::js::number_to_string(value))
    }

    fn connector(&mut self) -> String {
        let id = format!(
            "c_{}_{}",
            crate::js::number_to_string(pinned::now_ms()),
            self.connector_seq
        );
        self.connector_seq += 1;
        id
    }
}

fn type_error(message: &str) -> String {
    format!("TypeError: {message}")
}

fn is_undefined(value: &Value) -> bool {
    crate::js::is_undefined(value)
}

fn action_type(action: &Value) -> Result<Option<String>, String> {
    match action {
        Value::Object(map)
            if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
        {
            Err(type_error(
                "Cannot read properties of undefined (reading 'type')",
            ))
        }
        Value::Object(map) => Ok(map.get("type").and_then(Value::as_str).map(str::to_owned)),
        Value::Null => Err(type_error(
            "Cannot read properties of null (reading 'type')",
        )),
        _ => Ok(None),
    }
}

fn validate_state_container(state: &Value) -> Result<(), String> {
    match state {
        Value::Null => Err(type_error(
            "Cannot read properties of null (reading 'design')",
        )),
        Value::Object(map)
            if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) =>
        {
            Err(type_error(
                "Cannot read properties of undefined (reading 'design')",
            ))
        }
        _ => Ok(()),
    }
}

fn complete_design(mut value: Value) -> Result<Design, String> {
    let object = value
        .as_object_mut()
        .ok_or_else(|| type_error("design is not an object"))?;
    for field in [
        "tubes",
        "connectors",
        "panels",
        "slides",
        "corners",
        "bridges",
    ] {
        if object.get(field).is_none_or(Value::is_null)
            || object.get(field).is_some_and(is_undefined)
        {
            object.insert(field.to_owned(), Value::Array(Vec::new()));
        }
    }
    serde_json::from_value(value).map_err(|error| type_error(&error.to_string()))
}

fn state_from_value(state: &Value) -> Result<State, String> {
    State::deserialize(state).map_err(|error| type_error(&error.to_string()))
}

fn state_to_value(state: &State) -> Result<Value, String> {
    serde_json::to_value(state).map_err(|error| error.to_string())
}

fn action_field<'a>(action: &'a Value, name: &str) -> Option<&'a Value> {
    action.as_object().and_then(|object| object.get(name))
}

fn required_field<'a>(action: &'a Value, name: &str) -> Result<&'a Value, String> {
    action_field(action, name).ok_or_else(|| type_error(&format!("action.{name} is undefined")))
}

fn action_string(action: &Value, name: &str) -> Result<String, String> {
    required_field(action, name)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| type_error(&format!("action.{name} must be a string")))
}

fn action_string_option(action: &Value, name: &str) -> Option<String> {
    action_field(action, name)
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn action_bool(action: &Value, name: &str) -> bool {
    action_field(action, name)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn action_ids(action: &Value) -> Result<Vec<String>, String> {
    let values = required_field(action, "ids")?
        .as_array()
        .ok_or_else(|| type_error("ids is not iterable"))?;
    Ok(values
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect())
}

fn action_point(action: &Value, name: &str) -> Result<[f64; 3], String> {
    serde_json::from_value(required_field(action, name)?.clone())
        .map_err(|error| type_error(&error.to_string()))
}

fn point(value: &Value) -> Result<[f64; 3], String> {
    serde_json::from_value(value.clone()).map_err(|error| type_error(&error.to_string()))
}

fn core_point(result: Result<Value, String>) -> Result<[f64; 3], String> {
    point(&result?)
}

fn compute_tube_endpoint(pos: [f64; 3], dir: [f64; 4], length_cm: f64) -> Result<[f64; 3], String> {
    core_point(quadro_core::port::compute_tube_endpoint(
        json!(pos),
        json!(dir),
        length_cm,
    ))
}

fn compute_curved_endpoint(
    pos: [f64; 3],
    dir: [f64; 4],
    curve_end: [f64; 3],
    radius_cm: f64,
) -> Result<[f64; 3], String> {
    core_point(quadro_core::port::compute_curved_endpoint(
        json!(pos),
        json!(dir),
        json!(curve_end),
        radius_cm,
    ))
}

fn tube_far_connector(tube: &Tube) -> Result<[f64; 3], String> {
    let value = serde_json::to_value(tube).map_err(|error| error.to_string())?;
    core_point(quadro_core::port::tube_far_connector(value))
}

fn point_key(point: [f64; 3]) -> String {
    point
        .into_iter()
        .map(|value| crate::js::number_to_string(crate::js::math_round(value)))
        .collect::<Vec<_>>()
        .join(",")
}

fn tube_endpoints(tube: &Tube) -> Result<([f64; 3], [f64; 3]), String> {
    Ok((tube.position, tube_far_connector(tube)?))
}

fn tube_on_panel_boundary(tube: &Tube, panels: &[Panel]) -> Result<bool, String> {
    let (start, end) = tube_endpoints(tube)?;
    let on_edge = |position: [f64; 3], corners: &[[f64; 3]; 4]| {
        let pr = position.map(crate::js::math_round);
        for index in 0..4 {
            let a = corners[index].map(crate::js::math_round);
            let b = corners[(index + 1) % 4].map(crate::js::math_round);
            let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let ap = [pr[0] - a[0], pr[1] - a[1], pr[2] - a[2]];
            let ab_len = (ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2]).sqrt();
            if ab_len == 0.0 {
                continue;
            }
            let t = (ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / (ab_len * ab_len);
            if !(-0.01..=1.01).contains(&t) {
                continue;
            }
            let projection = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
            let distance = ((pr[0] - projection[0]).powi(2)
                + (pr[1] - projection[1]).powi(2)
                + (pr[2] - projection[2]).powi(2))
            .sqrt();
            if distance < 1.0 {
                return true;
            }
        }
        false
    };
    Ok(panels
        .iter()
        .any(|panel| on_edge(start, &panel.corners) && on_edge(end, &panel.corners)))
}

fn least_used_color(tubes: &[Tube], position: [f64; 3]) -> Result<String, String> {
    let key = point_key(position);
    let mut counts = HashMap::from([
        ("red", 0usize),
        ("green", 0usize),
        ("blue", 0usize),
        ("yellow", 0usize),
    ]);
    for tube in tubes {
        let end = tube_far_connector(tube)?;
        if (point_key(tube.position) == key || point_key(end) == key)
            && let Some(count) = counts.get_mut(tube.color.as_str())
        {
            *count += 1;
        }
    }
    let minimum = COLORS
        .iter()
        .filter_map(|color| counts.get(color).copied())
        .min()
        .unwrap_or(0);
    let candidates = COLORS
        .into_iter()
        .filter(|color| counts.get(color).copied() == Some(minimum))
        .collect::<Vec<_>>();
    let index = (pinned::random() * candidates.len() as f64).floor() as usize;
    Ok(candidates.get(index).copied().unwrap_or("red").to_owned())
}

fn reconcile_connectors(
    existing: &[Connector],
    tubes: &[Tube],
    corners: &[Corner],
    ids: &mut IdGenerator,
) -> Result<Vec<Connector>, String> {
    let mut by_position = HashMap::new();
    for connector in existing {
        by_position
            .entry(point_key(connector.position))
            .or_insert_with(|| connector.clone());
    }
    let mut needed = Vec::<String>::new();
    let mut ensure = |position: [f64; 3]| -> Result<(), String> {
        let key = point_key(position);
        if needed.contains(&key) {
            return Ok(());
        }
        needed.push(key.clone());
        if let std::collections::hash_map::Entry::Vacant(entry) = by_position.entry(key) {
            entry.insert(Connector {
                id: ids.connector(),
                kind: 1.0,
                position,
                direction: [4.0, 0.0, 0.0, 0.0],
                visible: true,
                bitmask: 4095.0,
                id1: 0.0,
                id2: 0.0,
                extra: Map::new(),
            });
        }
        Ok(())
    };
    for tube in tubes {
        ensure(tube.position)?;
        ensure(tube_far_connector(tube)?)?;
    }
    for corner in corners {
        ensure(corner.joint_pos)?;
        ensure(corner.socket_pos)?;
    }
    let result = needed
        .iter()
        .filter_map(|key| by_position.get(key).cloned())
        .collect::<Vec<_>>();
    if result.is_empty() {
        Ok(vec![Connector {
            id: "c_origin".to_owned(),
            kind: 1.0,
            position: [0.0, 0.0, 0.0],
            direction: [4.0, 0.0, 0.0, 0.0],
            visible: true,
            bitmask: 4095.0,
            id1: 0.0,
            id2: 0.0,
            extra: Map::new(),
        }])
    } else {
        Ok(result)
    }
}

fn normalize(vector: [f64; 3]) -> [f64; 3] {
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    let divisor = if length == 0.0 || length.is_nan() {
        1.0
    } else {
        length
    };
    [
        vector[0] / divisor,
        vector[1] / divisor,
        vector[2] / divisor,
    ]
}

fn find_panel_corners(
    tube_a: &Tube,
    tube_b: &Tube,
    tubes: &[Tube],
) -> Result<Option<[[f64; 3]; 4]>, String> {
    let (a1, a2) = tube_endpoints(tube_a)?;
    let (b1, b2) = tube_endpoints(tube_b)?;
    let (shared, a_other, b_other) = if point_key(a1) == point_key(b1) {
        (a1, a2, b2)
    } else if point_key(a1) == point_key(b2) {
        (a1, a2, b1)
    } else if point_key(a2) == point_key(b1) {
        (a2, a1, b2)
    } else if point_key(a2) == point_key(b2) {
        (a2, a1, b1)
    } else {
        return Ok(None);
    };

    let dir_a = [
        a_other[0] - shared[0],
        a_other[1] - shared[1],
        a_other[2] - shared[2],
    ];
    let dir_b = [
        b_other[0] - shared[0],
        b_other[1] - shared[1],
        b_other[2] - shared[2],
    ];
    let u_hat = normalize(dir_a);
    let v_hat = normalize(dir_b);

    let edge_covered = |from: [f64; 3], to: [f64; 3]| -> Result<bool, String> {
        let full = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let full_len = (full[0] * full[0] + full[1] * full[1] + full[2] * full[2]).sqrt();
        if full_len == 0.0 {
            return Ok(true);
        }
        let full_dir = [full[0] / full_len, full[1] / full_len, full[2] / full_len];
        let mut current = from;
        for _ in 0..=50 {
            if point_key(current) == point_key(to) {
                return Ok(true);
            }
            let remaining = ((to[0] - current[0]).powi(2)
                + (to[1] - current[1]).powi(2)
                + (to[2] - current[2]).powi(2))
            .sqrt();
            let mut advanced = false;
            for tube in tubes {
                let (start, end) = tube_endpoints(tube)?;
                let next = if point_key(start) == point_key(current) {
                    Some(end)
                } else if point_key(end) == point_key(current) {
                    Some(start)
                } else {
                    None
                };
                let Some(next) = next else { continue };
                let step = [
                    next[0] - current[0],
                    next[1] - current[1],
                    next[2] - current[2],
                ];
                let step_len = (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt();
                if step_len == 0.0 {
                    continue;
                }
                let dot = (step[0] / step_len) * full_dir[0]
                    + (step[1] / step_len) * full_dir[1]
                    + (step[2] / step_len) * full_dir[2];
                if dot > 0.999 && step_len <= remaining + 1.0 {
                    current = next;
                    advanced = true;
                    break;
                }
            }
            if !advanced {
                return Ok(false);
            }
        }
        Ok(false)
    };

    let reach = |from: [f64; 3], direction: [f64; 3]| -> Result<Vec<[f64; 3]>, String> {
        let mut points = vec![from];
        let mut current = from;
        for _ in 0..50 {
            let mut next_value = None;
            for tube in tubes {
                let (start, end) = tube_endpoints(tube)?;
                let candidate = if point_key(start) == point_key(current) {
                    Some(end)
                } else if point_key(end) == point_key(current) {
                    Some(start)
                } else {
                    None
                };
                let Some(candidate) = candidate else { continue };
                let normalized = normalize([
                    candidate[0] - current[0],
                    candidate[1] - current[1],
                    candidate[2] - current[2],
                ]);
                let dot = normalized[0] * direction[0]
                    + normalized[1] * direction[1]
                    + normalized[2] * direction[2];
                if dot > 0.999 {
                    next_value = Some(candidate);
                    break;
                }
            }
            let Some(next) = next_value else { break };
            points.push(next);
            current = next;
        }
        Ok(points)
    };

    let a_line = reach(shared, u_hat)?;
    let b_line = reach(shared, v_hat)?;
    let n_hat = normalize([
        dir_a[1] * dir_b[2] - dir_a[2] * dir_b[1],
        dir_a[2] * dir_b[0] - dir_a[0] * dir_b[2],
        dir_a[0] * dir_b[1] - dir_a[1] * dir_b[0],
    ]);

    let has_interior_tube = |corner_a: [f64; 3], corner_b: [f64; 3]| -> Result<bool, String> {
        let u_raw = ((corner_a[0] - shared[0]).powi(2)
            + (corner_a[1] - shared[1]).powi(2)
            + (corner_a[2] - shared[2]).powi(2))
        .sqrt();
        let v_raw = ((corner_b[0] - shared[0]).powi(2)
            + (corner_b[1] - shared[1]).powi(2)
            + (corner_b[2] - shared[2]).powi(2))
        .sqrt();
        let u_len = if u_raw == 0.0 || u_raw.is_nan() {
            1.0
        } else {
            u_raw
        };
        let v_len = if v_raw == 0.0 || v_raw.is_nan() {
            1.0
        } else {
            v_raw
        };
        for tube in tubes {
            let (start, end) = tube_endpoints(tube)?;
            let middle = [
                (start[0] + end[0]) / 2.0,
                (start[1] + end[1]) / 2.0,
                (start[2] + end[2]) / 2.0,
            ];
            let relative = [
                middle[0] - shared[0],
                middle[1] - shared[1],
                middle[2] - shared[2],
            ];
            let off = relative[0] * n_hat[0] + relative[1] * n_hat[1] + relative[2] * n_hat[2];
            if off.abs() > 1.0 {
                continue;
            }
            let s =
                (relative[0] * u_hat[0] + relative[1] * u_hat[1] + relative[2] * u_hat[2]) / u_len;
            let t =
                (relative[0] * v_hat[0] + relative[1] * v_hat[1] + relative[2] * v_hat[2]) / v_len;
            if s > 0.02 && s < 0.98 && t > 0.02 && t < 0.98 {
                return Ok(true);
            }
        }
        Ok(false)
    };

    for a_index in (1..a_line.len()).rev() {
        for b_index in (1..b_line.len()).rev() {
            let corner_a = a_line[a_index];
            let corner_b = b_line[b_index];
            let far = [
                corner_a[0] + corner_b[0] - shared[0],
                corner_a[1] + corner_b[1] - shared[1],
                corner_a[2] + corner_b[2] - shared[2],
            ];
            if !edge_covered(corner_b, far)? || !edge_covered(corner_a, far)? {
                continue;
            }
            if has_interior_tube(corner_a, corner_b)? {
                continue;
            }
            return Ok(Some([shared, corner_a, far, corner_b]));
        }
    }
    Ok(None)
}

fn restore_design(mut state: State, design: Design) -> State {
    let valid_ids = design
        .tubes
        .iter()
        .map(|item| item.id.as_str())
        .chain(design.connectors.iter().map(|item| item.id.as_str()))
        .chain(design.panels.iter().map(|item| item.id.as_str()))
        .chain(design.slides.iter().map(|item| item.id.as_str()))
        .chain(design.corners.iter().map(|item| item.id.as_str()))
        .chain(design.bridges.iter().map(|item| item.id.as_str()))
        .collect::<HashSet<_>>();
    let tube_ids = design
        .tubes
        .iter()
        .map(|item| item.id.as_str())
        .collect::<HashSet<_>>();
    state
        .selected_ids
        .retain(|id| valid_ids.contains(id.as_str()));
    state.selected_id = state
        .selected_id
        .filter(|id| valid_ids.contains(id.as_str()))
        .or_else(|| (state.selected_ids.len() == 1).then(|| state.selected_ids[0].clone()));
    state
        .highlighted_ids
        .retain(|id| valid_ids.contains(id.as_str()));
    state.panel_first_tube = state
        .panel_first_tube
        .filter(|id| tube_ids.contains(id.as_str()));
    state.slide_first_tube = state
        .slide_first_tube
        .filter(|id| tube_ids.contains(id.as_str()));
    state.bridge_first_tube = state
        .bridge_first_tube
        .filter(|id| tube_ids.contains(id.as_str()));
    state.design = design;
    state
}

fn reduce_state(
    state: &State,
    action: &Value,
    action_name: &str,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let mut next = state.clone();
    match action_name {
        "SET_DESIGN" => {
            next.design = complete_design(required_field(action, "design")?.clone())?;
            next.selected_id = None;
            next.selected_ids.clear();
            next.highlighted_ids.clear();
            next.panel_first_tube = None;
            next.slide_first_tube = None;
            Ok((next, true))
        }
        "LOAD_PREVIEW" => {
            let design = complete_design(required_field(action, "design")?.clone())?;
            Ok((restore_design(next, design), true))
        }
        "SET_COLOR" => {
            next.selected_color = action_string(action, "color")?;
            Ok((next, false))
        }
        "SET_LENGTH" => {
            next.selected_length =
                serde_json::from_value(required_field(action, "length")?.clone())
                    .map_err(|error| type_error(&error.to_string()))?;
            Ok((next, false))
        }
        "TOGGLE_DIAGONAL" => {
            next.diagonal = !next.diagonal;
            Ok((next, false))
        }
        "TOGGLE_CURVED" => {
            next.curved = !next.curved;
            Ok((next, false))
        }
        "DISMISS_TOAST" => {
            next.toast = None;
            Ok((next, false))
        }
        "SET_TOAST" => {
            next.toast = Some(action_string(action, "message")?);
            Ok((next, false))
        }
        "SELECT" => {
            next.panel_first_tube = None;
            next.slide_first_tube = None;
            next.bridge_first_tube = None;
            next.diagonal = false;
            next.highlighted_ids.clear();
            let Some(id) = action_string_option(action, "id") else {
                next.selected_id = None;
                next.selected_ids.clear();
                return Ok((next, false));
            };
            let selected = if action_bool(action, "additive") {
                if next.selected_ids.contains(&id) {
                    next.selected_ids.retain(|item| item != &id);
                } else {
                    next.selected_ids.push(id.clone());
                }
                next.selected_ids.clone()
            } else {
                next.selected_ids = vec![id];
                next.selected_ids.clone()
            };
            next.selected_id = (selected.len() == 1).then(|| selected[0].clone());
            Ok((next, false))
        }
        "SELECT_MANY" => {
            next.panel_first_tube = None;
            next.slide_first_tube = None;
            next.bridge_first_tube = None;
            next.diagonal = false;
            next.highlighted_ids.clear();
            let mut selected = if action_bool(action, "additive") {
                next.selected_ids.clone()
            } else {
                Vec::new()
            };
            for id in action_ids(action)? {
                if !selected.contains(&id) {
                    selected.push(id);
                }
            }
            next.selected_id = (selected.len() == 1).then(|| selected[0].clone());
            next.selected_ids = selected;
            Ok((next, false))
        }
        "COMMIT_DESIGN" => {
            next.design = complete_design(required_field(action, "design")?.clone())?;
            Ok((next, true))
        }
        "SET_HIGHLIGHT" => {
            let mut ids = action_ids(action)?;
            let mut current = next.highlighted_ids.clone();
            let mut incoming = ids.clone();
            current.sort();
            incoming.sort();
            if current == incoming && !current.is_empty() {
                ids.clear();
            }
            next.highlighted_ids = ids;
            Ok((next, false))
        }
        "DELETE_SELECTED" => {
            let ids_set = if next.selected_ids.is_empty() {
                next.selected_id.clone().into_iter().collect::<HashSet<_>>()
            } else {
                next.selected_ids.iter().cloned().collect::<HashSet<_>>()
            };
            if ids_set.is_empty() {
                return Ok((state.clone(), false));
            }
            let panels = next
                .design
                .panels
                .iter()
                .filter(|panel| !ids_set.contains(&panel.id))
                .cloned()
                .collect::<Vec<_>>();
            let mut blocked = false;
            let mut tubes = Vec::new();
            for tube in &next.design.tubes {
                if ids_set.contains(&tube.id) {
                    if tube_on_panel_boundary(tube, &panels)? {
                        blocked = true;
                        tubes.push(tube.clone());
                    }
                } else {
                    tubes.push(tube.clone());
                }
            }
            let tube_ids = tubes
                .iter()
                .map(|tube| tube.id.as_str())
                .collect::<HashSet<_>>();
            let mut corners = next
                .design
                .corners
                .iter()
                .filter(|corner| !ids_set.contains(&corner.id))
                .cloned()
                .collect::<Vec<_>>();
            let slides = next
                .design
                .slides
                .iter()
                .filter(|slide| {
                    !ids_set.contains(&slide.id)
                        && tube_ids.contains(slide.top_tube_id.as_str())
                        && tube_ids.contains(slide.handle_tube_id.as_str())
                })
                .cloned()
                .collect::<Vec<_>>();
            let bridges = next
                .design
                .bridges
                .iter()
                .filter(|bridge| {
                    !ids_set.contains(&bridge.id)
                        && tube_ids.contains(bridge.tube_a_id.as_str())
                        && tube_ids.contains(bridge.tube_b_id.as_str())
                })
                .cloned()
                .collect::<Vec<_>>();
            let mut tube_positions = HashSet::new();
            for tube in &tubes {
                tube_positions.insert(point_key(tube.position));
                tube_positions.insert(point_key(tube_far_connector(tube)?));
            }
            corners.retain(|corner| tube_positions.contains(&point_key(corner.joint_pos)));
            let mut keep = tube_positions;
            for corner in &corners {
                keep.insert(point_key(corner.joint_pos));
                keep.insert(point_key(corner.socket_pos));
            }
            let mut connectors = next
                .design
                .connectors
                .iter()
                .filter(|connector| keep.contains(&point_key(connector.position)))
                .cloned()
                .collect::<Vec<_>>();
            if tubes.is_empty() && connectors.is_empty() {
                connectors.push(origin_connector());
            }
            next.design = Design {
                tubes,
                connectors,
                panels,
                slides,
                corners,
                bridges,
            };
            next.selected_id = None;
            next.selected_ids.clear();
            if blocked {
                next.toast = Some("toast.panelBoundary".to_owned());
            }
            Ok((next, true))
        }
        "ADD_TUBE" => add_tube(next, action, ids),
        "ADD_CORNER" => add_corner(next, action, ids),
        "FLIP_CORNER" => flip_corner(next, action, ids),
        "ADD_PANEL" => add_panel(next, action, ids),
        "DELETE_PANEL" => {
            let panel_id = action_string(action, "panelId")?;
            next.design.panels.retain(|panel| panel.id != panel_id);
            Ok((next, true))
        }
        "EDIT_TUBE_COLOR" => {
            let tube_id = action_string(action, "tubeId")?;
            let color = action_string(action, "color")?;
            let color_id = color_id(&color)?;
            for tube in &mut next.design.tubes {
                if tube.id == tube_id {
                    tube.color = color.clone();
                    tube.color_id = color_id;
                }
            }
            Ok((next, true))
        }
        "EDIT_PANEL_COLOR" => {
            let panel_id = action_string(action, "panelId")?;
            let color = action_string(action, "color")?;
            for panel in &mut next.design.panels {
                if panel.id == panel_id {
                    panel.color = color.clone();
                }
            }
            Ok((next, true))
        }
        "FLIP_PANEL" => {
            let panel_id = action_string(action, "panelId")?;
            for panel in &mut next.design.panels {
                if panel.id == panel_id {
                    let current = panel
                        .extra
                        .get("normalFlip")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    panel
                        .extra
                        .insert("normalFlip".to_owned(), Value::Bool(!current));
                }
            }
            Ok((next, true))
        }
        "SET_PANEL_MATERIAL" => {
            let panel_id = action_string(action, "panelId")?;
            let material = action_string(action, "material")?;
            for panel in &mut next.design.panels {
                if panel.id == panel_id {
                    panel
                        .extra
                        .insert("material".to_owned(), Value::String(material.clone()));
                }
            }
            Ok((next, true))
        }
        "TOGGLE_RAINBOW_DIR" => {
            let panel_id = action_string(action, "panelId")?;
            for panel in &mut next.design.panels {
                if panel.id == panel_id {
                    let current = panel
                        .extra
                        .get("rainbowVertical")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    panel
                        .extra
                        .insert("rainbowVertical".to_owned(), Value::Bool(!current));
                }
            }
            Ok((next, true))
        }
        "ADD_SLIDE" => add_slide(next, action, ids),
        "FLIP_SLIDE" => {
            let slide_id = action_string(action, "slideId")?;
            for slide in &mut next.design.slides {
                if slide.id == slide_id {
                    slide.flip = Some(!slide.flip.unwrap_or(false));
                }
            }
            Ok((next, true))
        }
        "ROTATE_CURVE" => rotate_curve(next, action, ids),
        "EDIT_SLIDE_COLOR" => {
            let slide_id = action_string(action, "slideId")?;
            let color = action_string(action, "color")?;
            for slide in &mut next.design.slides {
                if slide.id == slide_id {
                    slide.color = color.clone();
                }
            }
            Ok((next, true))
        }
        "ADD_BRIDGE" => add_bridge(next, action, ids),
        "EDIT_BRIDGE_COLOR" => {
            let bridge_id = action_string(action, "bridgeId")?;
            let color = action_string(action, "color")?;
            for bridge in &mut next.design.bridges {
                if bridge.id == bridge_id {
                    bridge.color = color.clone();
                }
            }
            Ok((next, true))
        }
        "CLEAR" => Ok((initial_state_model(), true)),
        _ => Ok((state.clone(), false)),
    }
}

fn color_id(color: &str) -> Result<f64, String> {
    match color {
        "red" => Ok(2.0),
        "green" => Ok(3.0),
        "blue" => Ok(4.0),
        "yellow" => Ok(5.0),
        _ => Err(type_error("tube color is invalid")),
    }
}

fn origin_connector() -> Connector {
    Connector {
        id: "c_origin".to_owned(),
        kind: 1.0,
        position: [0.0, 0.0, 0.0],
        direction: [4.0, 0.0, 0.0, 0.0],
        visible: true,
        bitmask: 4095.0,
        id1: 0.0,
        id2: 0.0,
        extra: Map::new(),
    }
}

fn selected_tube_color(state: &State, position: [f64; 3]) -> Result<String, String> {
    if state.selected_color == "random" {
        least_used_color(&state.design.tubes, position)
    } else {
        Ok(state.selected_color.clone())
    }
}

fn add_tube(
    mut state: State,
    action: &Value,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let connector_id = action_string(action, "connectorId")?;
    let Some(connector) = state
        .design
        .connectors
        .iter()
        .find(|connector| connector.id == connector_id)
        .cloned()
    else {
        return Ok((state, false));
    };
    let input = action_point(action, "direction")?;
    let direction = [input[0] * 4.0, input[1] * 4.0, input[2] * 4.0, 0.0];
    let color = selected_tube_color(&state, connector.position)?;
    let color_id = color_id(&color)?;
    let curve_end = action_field(action, "curveEnd")
        .filter(|value| !value.is_null() && !is_undefined(value))
        .map(point)
        .transpose()?;
    let tube = Tube {
        id: ids.uid("t"),
        color_id,
        color,
        position: connector.position,
        direction,
        length: state.selected_length,
        visible: true,
        curved: curve_end.map(|_| true),
        curve_end,
        extra: Map::new(),
    };
    let endpoint = if let (Some(true), Some(curve_end)) = (tube.curved, tube.curve_end) {
        compute_curved_endpoint(
            connector.position,
            direction,
            curve_end,
            state.selected_length,
        )?
    } else {
        compute_tube_endpoint(
            connector.position,
            direction,
            state.selected_length + CONNECTOR_SIZE,
        )?
    };
    if !state
        .design
        .connectors
        .iter()
        .any(|candidate| point_key(candidate.position) == point_key(endpoint))
    {
        state.design.connectors.push(Connector {
            id: ids.uid("c"),
            kind: 1.0,
            position: endpoint,
            direction: [4.0, 0.0, 0.0, 0.0],
            visible: true,
            bitmask: 4095.0,
            id1: 0.0,
            id2: 0.0,
            extra: Map::new(),
        });
    }
    state.design.tubes.push(tube);
    Ok((state, true))
}

fn add_corner(
    mut state: State,
    action: &Value,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let connector_id = action_string(action, "connectorId")?;
    let Some(connector) = state
        .design
        .connectors
        .iter()
        .find(|connector| connector.id == connector_id)
        .cloned()
    else {
        return Ok((state, false));
    };
    if state
        .design
        .corners
        .iter()
        .any(|corner| point_key(corner.joint_pos) == point_key(connector.position))
    {
        return Ok((state, false));
    }
    let raw = action_point(action, "direction")?;
    let magnitude = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2])
        .sqrt()
        .max(f64::EPSILON);
    let direction = [raw[0] / magnitude, raw[1] / magnitude, raw[2] / magnitude];
    let stub =
        (std::f64::consts::SQRT_2 - 1.0) / 2.0 * (state.selected_length + CONNECTOR_SIZE) * 10.0;
    let socket = [
        connector.position[0] + direction[0] * stub,
        connector.position[1] + direction[1] * stub,
        connector.position[2] + direction[2] * stub,
    ];
    let exists = state
        .design
        .connectors
        .iter()
        .any(|candidate| point_key(candidate.position) == point_key(socket));
    let corner_id = ids.uid("k");
    if !exists {
        state.design.connectors.push(Connector {
            id: ids.uid("c"),
            kind: 1.0,
            position: socket,
            direction: [4.0, 0.0, 0.0, 0.0],
            visible: true,
            bitmask: 4095.0,
            id1: 0.0,
            id2: 0.0,
            extra: Map::new(),
        });
    }
    state.design.corners.push(Corner {
        id: corner_id,
        joint_pos: connector.position,
        socket_pos: socket,
        dir: direction,
        flip: None,
        extra: Map::new(),
    });
    state.diagonal = false;
    Ok((state, true))
}

fn flip_corner(
    mut state: State,
    action: &Value,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let corner_id = action_string(action, "cornerId")?;
    let Some(corner) = state
        .design
        .corners
        .iter()
        .find(|corner| corner.id == corner_id)
        .cloned()
    else {
        return Ok((state, false));
    };
    let flipped = corner.flip.unwrap_or(false);
    let tube = if flipped {
        state.design.tubes.iter().find(|tube| {
            tube_far_connector(tube).is_ok_and(|end| point_key(end) == point_key(corner.joint_pos))
        })
    } else {
        state
            .design
            .tubes
            .iter()
            .find(|tube| point_key(tube.position) == point_key(corner.socket_pos))
    }
    .cloned();
    let Some(tube) = tube else {
        state.toast = Some("toast.attachTubeFirst".to_owned());
        return Ok((state, false));
    };
    let difference = [
        corner.socket_pos[0] - corner.joint_pos[0],
        corner.socket_pos[1] - corner.joint_pos[1],
        corner.socket_pos[2] - corner.joint_pos[2],
    ];
    let stub = (difference[0] * difference[0]
        + difference[1] * difference[1]
        + difference[2] * difference[2])
        .sqrt();
    let span = (tube.length + CONNECTOR_SIZE) * 10.0;
    let add = |position: [f64; 3], amount: f64| {
        [
            position[0] + corner.dir[0] * amount,
            position[1] + corner.dir[1] * amount,
            position[2] + corner.dir[2] * amount,
        ]
    };
    let (new_tube, new_corner) = if flipped {
        let start = tube.position;
        let socket = add(start, stub);
        (
            Tube {
                position: socket,
                ..tube.clone()
            },
            Corner {
                joint_pos: start,
                socket_pos: socket,
                flip: Some(false),
                ..corner.clone()
            },
        )
    } else {
        let start = corner.joint_pos;
        let far = tube_far_connector(&tube)?;
        let joint = add(start, span);
        (
            Tube {
                position: start,
                ..tube.clone()
            },
            Corner {
                joint_pos: joint,
                socket_pos: far,
                flip: Some(true),
                ..corner.clone()
            },
        )
    };
    for candidate in &mut state.design.tubes {
        if candidate.id == tube.id {
            *candidate = new_tube.clone();
        }
    }
    for candidate in &mut state.design.corners {
        if candidate.id == corner.id {
            *candidate = new_corner.clone();
        }
    }
    state.design.connectors = reconcile_connectors(
        &state.design.connectors,
        &state.design.tubes,
        &state.design.corners,
        ids,
    )?;
    Ok((state, true))
}

fn add_panel(
    mut state: State,
    action: &Value,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let tube_id = action_string(action, "tubeId")?;
    let Some(first) = state.panel_first_tube.clone() else {
        state.panel_first_tube = Some(tube_id);
        return Ok((state, false));
    };
    let tube_a = state
        .design
        .tubes
        .iter()
        .find(|tube| tube.id == first)
        .cloned();
    let tube_b = state
        .design
        .tubes
        .iter()
        .find(|tube| tube.id == tube_id)
        .cloned();
    let (Some(tube_a), Some(tube_b)) = (tube_a, tube_b) else {
        state.panel_first_tube = None;
        return Ok((state, false));
    };
    if tube_a.id == tube_b.id {
        state.panel_first_tube = None;
        return Ok((state, false));
    }
    let Some(corners) = find_panel_corners(&tube_a, &tube_b, &state.design.tubes)? else {
        state.panel_first_tube = None;
        return Ok((state, false));
    };
    let mut corner_keys = corners
        .iter()
        .map(|point| point_key(*point))
        .collect::<Vec<_>>();
    corner_keys.sort();
    let duplicate = state.design.panels.iter().any(|panel| {
        let mut keys = panel
            .corners
            .iter()
            .map(|point| point_key(*point))
            .collect::<Vec<_>>();
        keys.sort();
        keys.join("|") == corner_keys.join("|")
    });
    if duplicate {
        state.panel_first_tube = None;
        return Ok((state, false));
    }
    let color = if state.selected_color == "random" {
        COLOR_HEX[(pinned::random() * COLORS.len() as f64).floor() as usize]
    } else {
        COLOR_HEX[COLORS
            .iter()
            .position(|color| *color == state.selected_color)
            .ok_or_else(|| type_error("panel color is invalid"))?]
    };
    state.design.panels.push(Panel {
        id: ids.uid("p"),
        corners,
        color: color.to_owned(),
        extra: Map::new(),
    });
    state.panel_first_tube = None;
    Ok((state, true))
}

const COLOR_HEX: [&str; 4] = ["#e53e3e", "#38a169", "#3182ce", "#ecc94b"];

fn add_slide(
    mut state: State,
    action: &Value,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let tube_id = action_string(action, "tubeId")?;
    let Some(first) = state.slide_first_tube.clone() else {
        state.slide_first_tube = Some(tube_id);
        return Ok((state, false));
    };
    let top = state
        .design
        .tubes
        .iter()
        .find(|tube| tube.id == first)
        .cloned();
    let handle = state
        .design
        .tubes
        .iter()
        .find(|tube| tube.id == tube_id)
        .cloned();
    let (Some(top), Some(handle)) = (top, handle) else {
        state.slide_first_tube = None;
        return Ok((state, false));
    };
    if top.id == handle.id
        || top.direction[1].abs() >= 0.01
        || handle.direction[0].abs() >= 0.01
        || handle.direction[2].abs() >= 0.01
        || handle.direction[1].abs() <= 0.01
    {
        state.slide_first_tube = None;
        return Ok((state, false));
    }
    let color = if state.selected_color == "random" {
        COLOR_HEX[(pinned::random() * COLORS.len() as f64).floor() as usize]
    } else {
        COLOR_HEX[COLORS
            .iter()
            .position(|color| *color == state.selected_color)
            .ok_or_else(|| type_error("slide color is invalid"))?]
    };
    state.design.slides.push(Slide {
        id: ids.uid("sl"),
        top_tube_id: top.id,
        handle_tube_id: handle.id,
        color: color.to_owned(),
        flip: None,
        extra: Map::new(),
    });
    state.slide_first_tube = None;
    Ok((state, true))
}

fn rotate_curve(
    mut state: State,
    action: &Value,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let tube_id = action_string(action, "tubeId")?;
    let direction_sign = serde_json::from_value::<i8>(required_field(action, "direction")?.clone())
        .map_err(|error| type_error(&error.to_string()))?;
    let Some(tube) = state
        .design
        .tubes
        .iter()
        .find(|tube| tube.id == tube_id)
        .cloned()
    else {
        return Ok((state, false));
    };
    let (Some(true), Some(curve_end)) = (tube.curved, tube.curve_end) else {
        return Ok((state, false));
    };
    let magnitude =
        (tube.direction[0].powi(2) + tube.direction[1].powi(2) + tube.direction[2].powi(2)).sqrt();
    let axis = [
        tube.direction[0] / magnitude,
        tube.direction[1] / magnitude,
        tube.direction[2] / magnitude,
    ];
    let (cos, sin) = if direction_sign > 0 {
        (0.0, 1.0)
    } else {
        (0.0, -1.0)
    };
    let cross = [
        axis[1] * curve_end[2] - axis[2] * curve_end[1],
        axis[2] * curve_end[0] - axis[0] * curve_end[2],
        axis[0] * curve_end[1] - axis[1] * curve_end[0],
    ];
    let dot = axis[0] * curve_end[0] + axis[1] * curve_end[1] + axis[2] * curve_end[2];
    let new_curve_end = [
        crate::js::math_round(curve_end[0] * cos + cross[0] * sin + axis[0] * dot * (1.0 - cos)),
        crate::js::math_round(curve_end[1] * cos + cross[1] * sin + axis[1] * dot * (1.0 - cos)),
        crate::js::math_round(curve_end[2] * cos + cross[2] * sin + axis[2] * dot * (1.0 - cos)),
    ];
    let old_end = compute_curved_endpoint(tube.position, tube.direction, curve_end, tube.length)?;
    let new_end =
        compute_curved_endpoint(tube.position, tube.direction, new_curve_end, tube.length)?;
    for candidate in &mut state.design.tubes {
        if candidate.id == tube.id {
            candidate.curve_end = Some(new_curve_end);
        }
    }
    let old_key = point_key(old_end);
    let new_key = point_key(new_end);
    if old_key != new_key {
        let old_used = state.design.tubes.iter().any(|candidate| {
            tube_endpoints(candidate)
                .is_ok_and(|(start, end)| point_key(start) == old_key || point_key(end) == old_key)
        });
        if !old_used {
            state
                .design
                .connectors
                .retain(|connector| point_key(connector.position) != old_key);
        }
        if !state
            .design
            .connectors
            .iter()
            .any(|connector| point_key(connector.position) == new_key)
        {
            state.design.connectors.push(Connector {
                id: ids.uid("c"),
                kind: 1.0,
                position: new_end,
                direction: [4.0, 0.0, 0.0, 0.0],
                visible: true,
                bitmask: 4095.0,
                id1: 0.0,
                id2: 0.0,
                extra: Map::new(),
            });
        }
    }
    Ok((state, true))
}

fn add_bridge(
    mut state: State,
    action: &Value,
    ids: &mut IdGenerator,
) -> Result<(State, bool), String> {
    let tube_id = action_string(action, "tubeId")?;
    let Some(first) = state.bridge_first_tube.clone() else {
        state.bridge_first_tube = Some(tube_id);
        return Ok((state, false));
    };
    let tube_a = state
        .design
        .tubes
        .iter()
        .find(|tube| tube.id == first)
        .cloned();
    let tube_b = state
        .design
        .tubes
        .iter()
        .find(|tube| tube.id == tube_id)
        .cloned();
    let (Some(tube_a), Some(tube_b)) = (tube_a, tube_b) else {
        state.bridge_first_tube = None;
        return Ok((state, false));
    };
    if tube_a.id == tube_b.id {
        state.bridge_first_tube = None;
        return Ok((state, false));
    }
    let a = normalize([
        tube_a.direction[0],
        tube_a.direction[1],
        tube_a.direction[2],
    ]);
    let b = normalize([
        tube_b.direction[0],
        tube_b.direction[1],
        tube_b.direction[2],
    ]);
    if (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).abs() < 0.99 {
        state.bridge_first_tube = None;
        state.toast = Some("Bridge needs two parallel tubes.".to_owned());
        return Ok((state, false));
    }
    let color = if state.selected_color == "random" {
        COLOR_HEX[(pinned::random() * COLORS.len() as f64).floor() as usize]
    } else {
        COLOR_HEX[COLORS
            .iter()
            .position(|color| *color == state.selected_color)
            .ok_or_else(|| type_error("bridge color is invalid"))?]
    };
    state.design.bridges.push(Bridge {
        id: ids.uid("br"),
        tube_a_id: tube_a.id,
        tube_b_id: tube_b.id,
        color: color.to_owned(),
        extra: Map::new(),
    });
    state.bridge_first_tube = None;
    Ok((state, true))
}

fn initial_state_model() -> State {
    State {
        design: Design {
            tubes: Vec::new(),
            connectors: vec![origin_connector()],
            panels: Vec::new(),
            slides: Vec::new(),
            corners: Vec::new(),
            bridges: Vec::new(),
        },
        past: Vec::new(),
        future: Vec::new(),
        selected_color: "random".to_owned(),
        selected_length: 35.0,
        selected_id: None,
        selected_ids: Vec::new(),
        highlighted_ids: Vec::new(),
        panel_first_tube: None,
        slide_first_tube: None,
        bridge_first_tube: None,
        diagonal: false,
        curved: false,
        toast: None,
    }
}

/// Port of `initialState` (`migration/domainAdapter.ts:9`).
pub fn initial_state() -> Result<Value, String> {
    state_to_value(&initial_state_model())
}

/// Port of `reduceDesignStateJson` (`migration/domainAdapter.ts:13`).
pub fn reduce_design_state_json(
    state: Value,
    action: Value,
    id_seed: f64,
) -> Result<Value, String> {
    reduce_design_state_json_with_change(state, action, id_seed).map(|(state, _)| state)
}

pub fn reduce_design_state_json_with_change(
    state: Value,
    action: Value,
    id_seed: f64,
) -> Result<(Value, bool), String> {
    reduce_design_state_value(&state, &action, id_seed)
}

pub fn reduce_design_state_json_ref(
    state: &Value,
    action: &Value,
    id_seed: f64,
) -> Result<(Value, bool), String> {
    reduce_design_state_value(state, action, id_seed)
}

fn reduce_design_state_value(
    state: &Value,
    action: &Value,
    id_seed: f64,
) -> Result<(Value, bool), String> {
    let action_name = action_type(action)?;
    validate_state_container(state)?;
    let Some(action_name) = action_name else {
        return Ok((state.clone(), false));
    };
    let mut typed = state_from_value(state)?;
    let mut ids = IdGenerator::new(id_seed);

    if action_name == "UNDO" {
        let Some(previous) = typed.past.pop() else {
            return Ok((state_to_value(&typed)?, false));
        };
        typed.future.insert(0, typed.design.clone());
        typed.future.truncate(HISTORY_LIMIT);
        return Ok((state_to_value(&restore_design(typed, previous))?, true));
    }
    if action_name == "REDO" {
        if typed.future.is_empty() {
            return Ok((state_to_value(&typed)?, false));
        }
        let next_design = typed.future.remove(0);
        typed.past.push(typed.design.clone());
        if typed.past.len() > HISTORY_LIMIT {
            let drain = typed.past.len() - HISTORY_LIMIT;
            typed.past.drain(0..drain);
        }
        return Ok((state_to_value(&restore_design(typed, next_design))?, true));
    }

    let old_design = typed.design.clone();
    let (mut next, design_replaced) = reduce_state(&typed, action, &action_name, &mut ids)?;
    if matches!(action_name.as_str(), "SET_DESIGN" | "LOAD_PREVIEW") {
        next.past.clear();
        next.future.clear();
    } else if design_replaced {
        next.past.push(old_design);
        if next.past.len() > HISTORY_LIMIT {
            let drain = next.past.len() - HISTORY_LIMIT;
            next.past.drain(0..drain);
        }
        next.future.clear();
    }
    Ok((state_to_value(&next)?, design_replaced))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_has_the_origin_connector() -> Result<(), String> {
        let state = initial_state()?;
        assert_eq!(
            state["design"]["connectors"][0]["id"],
            Value::String("c_origin".to_owned())
        );
        assert_eq!(state["selectedColor"], Value::String("random".to_owned()));
        Ok(())
    }

    #[test]
    fn add_tube_and_undo_follow_reducer_history() -> Result<(), String> {
        let initial = initial_state()?;
        let (red, design_changed) = reduce_design_state_json_with_change(
            initial,
            json!({"type": "SET_COLOR", "color": "red"}),
            10.0,
        )?;
        assert!(!design_changed);
        let (added, design_changed) = reduce_design_state_json_with_change(
            red,
            json!({"type": "ADD_TUBE", "connectorId": "c_origin", "direction": [1, 0, 0]}),
            100.0,
        )?;
        assert!(design_changed);
        assert_eq!(
            added["design"]["tubes"][0]["id"],
            Value::String("t_100".to_owned())
        );
        assert_eq!(added["past"].as_array().map(Vec::len), Some(1));
        let (undone, design_changed) =
            reduce_design_state_json_with_change(added, json!({"type": "UNDO"}), 0.0)?;
        assert!(design_changed);
        assert_eq!(undone["design"]["tubes"].as_array().map(Vec::len), Some(0));
        assert_eq!(undone["future"].as_array().map(Vec::len), Some(1));
        Ok(())
    }

    #[test]
    fn panel_optional_fields_keep_their_js_insertion_order() -> Result<(), String> {
        let state = json!({
            "design": {
                "tubes": [],
                "connectors": [],
                "panels": [{
                    "id": "p_1",
                    "corners": [[0,0,0],[400,0,0],[400,400,0],[0,400,0]],
                    "color": "#e53e3e",
                    "material": "glass"
                }],
                "slides": [],
                "corners": [],
                "bridges": []
            }
        });
        let flipped =
            reduce_design_state_json(state, json!({"type": "FLIP_PANEL", "panelId": "p_1"}), 0.0)?;
        let panel = flipped["design"]["panels"][0]
            .as_object()
            .ok_or_else(|| "panel is not an object".to_owned())?;
        assert_eq!(
            panel.keys().map(String::as_str).collect::<Vec<_>>(),
            vec!["id", "corners", "color", "material", "normalFlip"]
        );
        Ok(())
    }

    #[test]
    fn unknown_object_fields_survive_state_transitions() -> Result<(), String> {
        let state = json!({
            "design": {
                "tubes": [{
                    "id": "t_1",
                    "colorId": 2,
                    "color": "red",
                    "position": [0, 0, 0],
                    "direction": [4, 0, 0, 0],
                    "length": 35,
                    "visible": true,
                    "customTube": "keep"
                }],
                "connectors": [{
                    "id": "c_1",
                    "type": 1,
                    "position": [0, 0, 0],
                    "direction": [4, 0, 0, 0],
                    "visible": true,
                    "bitmask": 4095,
                    "id1": 0,
                    "id2": 0,
                    "customConnector": {"nested": true}
                }],
                "panels": [{
                    "id": "p_1",
                    "corners": [[0,0,0],[400,0,0],[400,400,0],[0,400,0]],
                    "color": "#e53e3e",
                    "customPanel": 7
                }],
                "slides": [{
                    "id": "s_1",
                    "topTubeId": "t_1",
                    "handleTubeId": "t_1",
                    "color": "#3182ce",
                    "customSlide": [1, 2]
                }],
                "corners": [{
                    "id": "k_1",
                    "jointPos": [0, 0, 0],
                    "socketPos": [1, 1, 0],
                    "dir": [0.707, 0.707, 0],
                    "customCorner": null
                }],
                "bridges": [{
                    "id": "b_1",
                    "tubeAId": "t_1",
                    "tubeBId": "t_1",
                    "color": "#38a169",
                    "customBridge": "keep"
                }]
            }
        });
        let next =
            reduce_design_state_json(state, json!({"type": "SET_COLOR", "color": "blue"}), 0.0)?;
        assert_eq!(next["design"]["tubes"][0]["customTube"], "keep");
        assert_eq!(
            next["design"]["connectors"][0]["customConnector"]["nested"],
            true
        );
        assert_eq!(next["design"]["panels"][0]["customPanel"], 7);
        assert_eq!(next["design"]["slides"][0]["customSlide"][1], 2);
        assert!(next["design"]["corners"][0].get("customCorner").is_some());
        assert_eq!(next["design"]["bridges"][0]["customBridge"], "keep");
        Ok(())
    }
}
