use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet, VecDeque};

pub type Vector3 = [f64; 3];

pub struct TranslationResult {
    pub design: Value,
    pub moved_ids: Vec<String>,
}

fn point(value: &Value) -> Option<Vector3> {
    let values = value.as_array()?;
    Some([
        values.first()?.as_f64()?,
        values.get(1)?.as_f64()?,
        values.get(2)?.as_f64()?,
    ])
}

fn point_key(value: Vector3) -> String {
    format!(
        "{},{},{}",
        value[0].round() as i64,
        value[1].round() as i64,
        value[2].round() as i64
    )
}

fn array<'a>(design: &'a Value, field: &str) -> Result<&'a Vec<Value>, String> {
    design
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("Design.{field} must be an array"))
}

fn far_connector(tube: &Value) -> Result<Vector3, String> {
    let value = quadro_core::port::tube_far_connector(tube.clone())?;
    point(&value).ok_or_else(|| "tubeFarConnector did not return a point".to_owned())
}

fn position(object: &Value, field: &str) -> Result<Vector3, String> {
    point(
        object
            .get(field)
            .ok_or_else(|| format!("object has no {field}"))?,
    )
    .ok_or_else(|| format!("{field} must contain three coordinates"))
}

fn id<'a>(object: &'a Value, collection: &str) -> Result<&'a str, String> {
    object
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{collection} item has no string id"))
}

fn push(index: &mut HashMap<String, Vec<String>>, key: String, id: &str) {
    index.entry(key).or_default().push(id.to_owned());
}

pub fn has_object(design: &Value, wanted: &str) -> bool {
    for collection in [
        "tubes",
        "connectors",
        "panels",
        "slides",
        "corners",
        "bridges",
    ] {
        if array(design, collection).is_ok_and(|items| {
            items
                .iter()
                .any(|item| id(item, collection).ok() == Some(wanted))
        }) {
            return true;
        }
    }
    false
}

pub fn closure_ids(design: &Value, selected: &[String]) -> Result<Vec<String>, String> {
    let tubes = array(design, "tubes")?;
    let connectors = array(design, "connectors")?;
    let panels = array(design, "panels")?;
    let corners = array(design, "corners")?;
    let slides = array(design, "slides")?;
    let bridges = array(design, "bridges")?;

    let mut tubes_by_id = HashMap::new();
    let mut connectors_by_id = HashMap::new();
    let mut panels_by_id = HashMap::new();
    let mut corners_by_id = HashMap::new();
    let mut slides_by_id = HashMap::new();
    let mut bridges_by_id = HashMap::new();
    let mut connectors_by_point: HashMap<String, Vec<String>> = HashMap::new();
    let mut tubes_by_point: HashMap<String, Vec<String>> = HashMap::new();
    let mut panels_by_point: HashMap<String, Vec<String>> = HashMap::new();
    let mut corners_by_point: HashMap<String, Vec<String>> = HashMap::new();
    let mut slides_by_tube: HashMap<String, Vec<String>> = HashMap::new();
    let mut bridges_by_tube: HashMap<String, Vec<String>> = HashMap::new();

    for connector in connectors {
        let connector_id = id(connector, "connectors")?.to_owned();
        push(
            &mut connectors_by_point,
            point_key(position(connector, "position")?),
            &connector_id,
        );
        connectors_by_id.insert(connector_id, connector);
    }
    for tube in tubes {
        let tube_id = id(tube, "tubes")?.to_owned();
        push(
            &mut tubes_by_point,
            point_key(position(tube, "position")?),
            &tube_id,
        );
        push(
            &mut tubes_by_point,
            point_key(far_connector(tube)?),
            &tube_id,
        );
        tubes_by_id.insert(tube_id, tube);
    }
    for panel in panels {
        let panel_id = id(panel, "panels")?.to_owned();
        if let Some(corners) = panel.get("corners").and_then(Value::as_array) {
            for corner in corners {
                if let Some(point) = point(corner) {
                    push(&mut panels_by_point, point_key(point), &panel_id);
                }
            }
        }
        panels_by_id.insert(panel_id, panel);
    }
    for corner in corners {
        let corner_id = id(corner, "corners")?.to_owned();
        push(
            &mut corners_by_point,
            point_key(position(corner, "jointPos")?),
            &corner_id,
        );
        push(
            &mut corners_by_point,
            point_key(position(corner, "socketPos")?),
            &corner_id,
        );
        corners_by_id.insert(corner_id, corner);
    }
    for slide in slides {
        let slide_id = id(slide, "slides")?.to_owned();
        if let Some(top) = slide.get("topTubeId").and_then(Value::as_str) {
            push(&mut slides_by_tube, top.to_owned(), &slide_id);
        }
        if let Some(handle) = slide.get("handleTubeId").and_then(Value::as_str) {
            push(&mut slides_by_tube, handle.to_owned(), &slide_id);
        }
        slides_by_id.insert(slide_id, slide);
    }
    for bridge in bridges {
        let bridge_id = id(bridge, "bridges")?.to_owned();
        if let Some(a) = bridge.get("tubeAId").and_then(Value::as_str) {
            push(&mut bridges_by_tube, a.to_owned(), &bridge_id);
        }
        if let Some(b) = bridge.get("tubeBId").and_then(Value::as_str) {
            push(&mut bridges_by_tube, b.to_owned(), &bridge_id);
        }
        bridges_by_id.insert(bridge_id, bridge);
    }

    let mut all_ids = HashSet::new();
    for collection in [
        "tubes",
        "connectors",
        "panels",
        "slides",
        "corners",
        "bridges",
    ] {
        for item in array(design, collection)? {
            all_ids.insert(id(item, collection)?.to_owned());
        }
    }

    let mut moved = HashSet::new();
    let mut order = Vec::new();
    let mut queue = VecDeque::new();
    let enqueue = |candidate: &str,
                   moved: &mut HashSet<String>,
                   order: &mut Vec<String>,
                   queue: &mut VecDeque<String>| {
        if all_ids.contains(candidate) && moved.insert(candidate.to_owned()) {
            order.push(candidate.to_owned());
            queue.push_back(candidate.to_owned());
        }
    };
    for selected_id in selected {
        enqueue(selected_id, &mut moved, &mut order, &mut queue);
    }
    let enqueue_point = |point: Vector3,
                         moved: &mut HashSet<String>,
                         order: &mut Vec<String>,
                         queue: &mut VecDeque<String>| {
        let key = point_key(point);
        for map in [
            &connectors_by_point,
            &tubes_by_point,
            &panels_by_point,
            &corners_by_point,
        ] {
            for candidate in map.get(&key).into_iter().flatten() {
                enqueue(candidate, moved, order, queue);
            }
        }
    };

    while let Some(current) = queue.pop_front() {
        if let Some(tube) = tubes_by_id.get(&current) {
            enqueue_point(
                position(tube, "position")?,
                &mut moved,
                &mut order,
                &mut queue,
            );
            enqueue_point(far_connector(tube)?, &mut moved, &mut order, &mut queue);
            for candidate in slides_by_tube.get(&current).into_iter().flatten() {
                enqueue(candidate, &mut moved, &mut order, &mut queue);
            }
            for candidate in bridges_by_tube.get(&current).into_iter().flatten() {
                enqueue(candidate, &mut moved, &mut order, &mut queue);
            }
        } else if let Some(connector) = connectors_by_id.get(&current) {
            enqueue_point(
                position(connector, "position")?,
                &mut moved,
                &mut order,
                &mut queue,
            );
        } else if let Some(panel) = panels_by_id.get(&current) {
            for corner in panel
                .get("corners")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(corner) = point(corner) {
                    enqueue_point(corner, &mut moved, &mut order, &mut queue);
                }
            }
        } else if let Some(corner) = corners_by_id.get(&current) {
            enqueue_point(
                position(corner, "jointPos")?,
                &mut moved,
                &mut order,
                &mut queue,
            );
            enqueue_point(
                position(corner, "socketPos")?,
                &mut moved,
                &mut order,
                &mut queue,
            );
        } else if let Some(slide) = slides_by_id.get(&current) {
            for field in ["topTubeId", "handleTubeId"] {
                if let Some(candidate) = slide.get(field).and_then(Value::as_str) {
                    enqueue(candidate, &mut moved, &mut order, &mut queue);
                }
            }
        } else if let Some(bridge) = bridges_by_id.get(&current) {
            for field in ["tubeAId", "tubeBId"] {
                if let Some(candidate) = bridge.get(field).and_then(Value::as_str) {
                    enqueue(candidate, &mut moved, &mut order, &mut queue);
                }
            }
        }
    }
    Ok(order)
}

fn translate_point(value: &mut Value, delta: Vector3) {
    if let Some(values) = value.as_array_mut() {
        for (index, delta) in delta.into_iter().enumerate() {
            if let Some(current) = values.get_mut(index).and_then(|value| value.as_f64()) {
                values[index] = number_value(current + delta);
            }
        }
    }
}

pub fn number_value(number: f64) -> Value {
    if number.fract() == 0.0 && number >= i64::MIN as f64 && number <= i64::MAX as f64 {
        Value::from(number as i64)
    } else {
        Value::from(number)
    }
}

pub fn translate(
    design: &Value,
    selected: &[String],
    delta: Vector3,
) -> Result<TranslationResult, String> {
    let moved_ids = closure_ids(design, selected)?;
    if moved_ids.is_empty() || delta.iter().all(|value| *value == 0.0) {
        return Ok(TranslationResult {
            design: design.clone(),
            moved_ids,
        });
    }
    let moved = moved_ids.iter().cloned().collect::<HashSet<_>>();
    let mut next = design.clone();
    for (collection, fields) in [
        ("tubes", &["position"][..]),
        ("connectors", &["position"][..]),
        ("corners", &["jointPos", "socketPos"][..]),
    ] {
        if let Some(items) = next.get_mut(collection).and_then(Value::as_array_mut) {
            for item in items {
                if id(item, collection).is_ok_and(|id| moved.contains(id)) {
                    for field in fields {
                        if let Some(value) = item.get_mut(*field) {
                            translate_point(value, delta);
                        }
                    }
                }
            }
        }
    }
    if let Some(panels) = next.get_mut("panels").and_then(Value::as_array_mut) {
        for panel in panels {
            if id(panel, "panels").is_ok_and(|id| moved.contains(id))
                && let Some(corners) = panel.get_mut("corners").and_then(Value::as_array_mut)
            {
                for corner in corners {
                    translate_point(corner, delta);
                }
            }
        }
    }
    Ok(TranslationResult {
        design: next,
        moved_ids,
    })
}

pub fn counts(design: &Value) -> Result<Map<String, Value>, String> {
    let mut result = Map::new();
    for collection in [
        "tubes",
        "connectors",
        "panels",
        "slides",
        "corners",
        "bridges",
    ] {
        result.insert(
            collection.to_owned(),
            json!(array(design, collection)?.len()),
        );
    }
    Ok(result)
}
