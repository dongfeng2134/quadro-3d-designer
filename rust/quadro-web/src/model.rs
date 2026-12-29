use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};

pub const CONNECTOR_SIZE: f64 = 5.0;
pub const QDF_SCALE: f64 = 0.001;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DesignView {
    pub tubes: Vec<TubeView>,
    pub connectors: Vec<ConnectorView>,
    pub panels: Vec<PanelView>,
    pub slides: Vec<SlideView>,
    pub corners: Vec<CornerView>,
    pub bridges: Vec<BridgeView>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TubeView {
    pub id: String,
    pub color_id: f64,
    pub color: String,
    pub position: [f64; 3],
    pub direction: [f64; 4],
    pub length: f64,
    pub visible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve_end: Option<[f64; 3]>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ConnectorView {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: f64,
    pub position: [f64; 3],
    pub direction: [f64; 4],
    pub visible: bool,
    pub bitmask: f64,
    pub id1: f64,
    pub id2: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PanelView {
    pub id: String,
    pub corners: [[f64; 3]; 4],
    pub color: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normal_flip: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rainbow_vertical: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SlideView {
    pub id: String,
    pub top_tube_id: String,
    pub handle_tube_id: String,
    pub color: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CornerView {
    pub id: String,
    pub joint_pos: [f64; 3],
    pub socket_pos: [f64; 3],
    pub dir: [f64; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BridgeView {
    pub id: String,
    pub tube_a_id: String,
    pub tube_b_id: String,
    pub color: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StateView {
    pub design: DesignView,
    pub past: Vec<DesignView>,
    pub future: Vec<DesignView>,
    pub selected_color: String,
    pub selected_length: f64,
    pub selected_id: Option<String>,
    pub selected_ids: Vec<String>,
    pub highlighted_ids: Vec<String>,
    pub panel_first_tube: Option<String>,
    pub slide_first_tube: Option<String>,
    pub bridge_first_tube: Option<String>,
    pub diagonal: bool,
    pub curved: bool,
    pub toast: Option<String>,
}

impl Default for StateView {
    fn default() -> Self {
        Self {
            design: DesignView::default(),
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

impl StateView {
    pub fn from_json(value: &Value) -> Option<Self> {
        serde_json::from_value(value.clone()).ok()
    }
}

impl TubeView {
    pub fn far_point(&self) -> [f64; 3] {
        if self.curved.unwrap_or(false)
            && let Some(curve_end) = self.curve_end
        {
            return curved_endpoint(self.position, self.direction, curve_end, self.length);
        }
        tube_endpoint(self.position, self.direction, self.length + CONNECTOR_SIZE)
    }
}

pub fn tube_endpoint(position: [f64; 3], direction: [f64; 4], length_cm: f64) -> [f64; 3] {
    let magnitude =
        (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2])
            .sqrt();
    if magnitude == 0.0 {
        return position;
    }
    let length = length_cm * 10.0;
    [
        position[0] + direction[0] / magnitude * length,
        position[1] + direction[1] / magnitude * length,
        position[2] + direction[2] / magnitude * length,
    ]
}

pub fn curved_endpoint(
    position: [f64; 3],
    direction: [f64; 4],
    curve_end: [f64; 3],
    radius_cm: f64,
) -> [f64; 3] {
    let magnitude =
        (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2])
            .sqrt();
    if magnitude == 0.0 {
        return position;
    }
    let radius = (radius_cm + CONNECTOR_SIZE) * 10.0;
    [
        position[0] + radius * (direction[0] / magnitude + curve_end[0]),
        position[1] + radius * (direction[1] / magnitude + curve_end[1]),
        position[2] + radius * (direction[2] / magnitude + curve_end[2]),
    ]
}

fn point_key(point: [f64; 3]) -> [i64; 3] {
    [
        point[0].round() as i64,
        point[1].round() as i64,
        point[2].round() as i64,
    ]
}

fn push_point(index: &mut HashMap<[i64; 3], Vec<String>>, point: [f64; 3], id: &str) {
    index
        .entry(point_key(point))
        .or_default()
        .push(id.to_owned());
}

pub fn all_object_ids(design: &DesignView) -> Vec<String> {
    let mut ids = Vec::new();
    ids.extend(design.tubes.iter().map(|item| item.id.clone()));
    ids.extend(design.connectors.iter().map(|item| item.id.clone()));
    ids.extend(design.panels.iter().map(|item| item.id.clone()));
    ids.extend(design.slides.iter().map(|item| item.id.clone()));
    ids.extend(design.corners.iter().map(|item| item.id.clone()));
    ids.extend(design.bridges.iter().map(|item| item.id.clone()));
    ids
}

pub fn move_closure(design: &DesignView, selected: &[String]) -> Vec<String> {
    let tubes: HashMap<&str, &TubeView> = design
        .tubes
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let connectors: HashMap<&str, &ConnectorView> = design
        .connectors
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let panels: HashMap<&str, &PanelView> = design
        .panels
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let corners: HashMap<&str, &CornerView> = design
        .corners
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let slides: HashMap<&str, &SlideView> = design
        .slides
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let bridges: HashMap<&str, &BridgeView> = design
        .bridges
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();

    let mut by_point: HashMap<[i64; 3], Vec<String>> = HashMap::new();
    for connector in &design.connectors {
        push_point(&mut by_point, connector.position, &connector.id);
    }
    for tube in &design.tubes {
        push_point(&mut by_point, tube.position, &tube.id);
        push_point(&mut by_point, tube.far_point(), &tube.id);
    }
    for panel in &design.panels {
        for corner in panel.corners {
            push_point(&mut by_point, corner, &panel.id);
        }
    }
    for corner in &design.corners {
        push_point(&mut by_point, corner.joint_pos, &corner.id);
        push_point(&mut by_point, corner.socket_pos, &corner.id);
    }

    let all: HashSet<String> = all_object_ids(design).into_iter().collect();
    let mut moved = HashSet::new();
    let mut queue = VecDeque::new();
    for id in selected {
        if all.contains(id) && moved.insert(id.clone()) {
            queue.push_back(id.clone());
        }
    }
    let enqueue_at =
        |point: [f64; 3], moved: &mut HashSet<String>, queue: &mut VecDeque<String>| {
            for id in by_point.get(&point_key(point)).into_iter().flatten() {
                if moved.insert(id.clone()) {
                    queue.push_back(id.clone());
                }
            }
        };

    while let Some(id) = queue.pop_front() {
        if let Some(tube) = tubes.get(id.as_str()) {
            enqueue_at(tube.position, &mut moved, &mut queue);
            enqueue_at(tube.far_point(), &mut moved, &mut queue);
            for slide in &design.slides {
                if (slide.top_tube_id == id || slide.handle_tube_id == id)
                    && moved.insert(slide.id.clone())
                {
                    queue.push_back(slide.id.clone());
                }
            }
            for bridge in &design.bridges {
                if (bridge.tube_a_id == id || bridge.tube_b_id == id)
                    && moved.insert(bridge.id.clone())
                {
                    queue.push_back(bridge.id.clone());
                }
            }
        } else if let Some(connector) = connectors.get(id.as_str()) {
            enqueue_at(connector.position, &mut moved, &mut queue);
        } else if let Some(panel) = panels.get(id.as_str()) {
            for corner in panel.corners {
                enqueue_at(corner, &mut moved, &mut queue);
            }
        } else if let Some(corner) = corners.get(id.as_str()) {
            enqueue_at(corner.joint_pos, &mut moved, &mut queue);
            enqueue_at(corner.socket_pos, &mut moved, &mut queue);
        } else if let Some(slide) = slides.get(id.as_str()) {
            for tube_id in [&slide.top_tube_id, &slide.handle_tube_id] {
                if moved.insert(tube_id.clone()) {
                    queue.push_back(tube_id.clone());
                }
            }
        } else if let Some(bridge) = bridges.get(id.as_str()) {
            for tube_id in [&bridge.tube_a_id, &bridge.tube_b_id] {
                if moved.insert(tube_id.clone()) {
                    queue.push_back(tube_id.clone());
                }
            }
        }
    }
    all_object_ids(design)
        .into_iter()
        .filter(|id| moved.contains(id))
        .collect()
}

pub fn selection_center(design: &DesignView, selected: &[String]) -> Option<[f64; 3]> {
    let moved = move_closure(design, selected)
        .into_iter()
        .collect::<HashSet<_>>();
    let mut points = Vec::new();
    for tube in &design.tubes {
        if moved.contains(&tube.id) {
            points.push(tube.position);
            points.push(tube.far_point());
        }
    }
    for connector in &design.connectors {
        if moved.contains(&connector.id) {
            points.push(connector.position);
        }
    }
    for panel in &design.panels {
        if moved.contains(&panel.id) {
            points.extend(panel.corners);
        }
    }
    for corner in &design.corners {
        if moved.contains(&corner.id) {
            points.push(corner.joint_pos);
            points.push(corner.socket_pos);
        }
    }
    let first = *points.first()?;
    let mut minimum = first;
    let mut maximum = first;
    for point in points {
        for axis in 0..3 {
            minimum[axis] = minimum[axis].min(point[axis]);
            maximum[axis] = maximum[axis].max(point[axis]);
        }
    }
    Some([
        (minimum[0] + maximum[0]) * 0.5,
        (minimum[1] + maximum[1]) * 0.5,
        (minimum[2] + maximum[2]) * 0.5,
    ])
}

pub fn translated_design(design: &DesignView, selected: &[String], delta: [f64; 3]) -> DesignView {
    let moved = move_closure(design, selected)
        .into_iter()
        .collect::<HashSet<_>>();
    let mut result = design.clone();
    for tube in &mut result.tubes {
        if moved.contains(&tube.id) {
            translate_point(&mut tube.position, delta);
        }
    }
    for connector in &mut result.connectors {
        if moved.contains(&connector.id) {
            translate_point(&mut connector.position, delta);
        }
    }
    for panel in &mut result.panels {
        if moved.contains(&panel.id) {
            for point in &mut panel.corners {
                translate_point(point, delta);
            }
        }
    }
    for corner in &mut result.corners {
        if moved.contains(&corner.id) {
            translate_point(&mut corner.joint_pos, delta);
            translate_point(&mut corner.socket_pos, delta);
        }
    }
    result
}

fn translate_point(point: &mut [f64; 3], delta: [f64; 3]) {
    point[0] += delta[0];
    point[1] += delta[1];
    point[2] += delta[2];
}

pub fn snap_delta(delta: [f64; 3], free: bool) -> [f64; 3] {
    delta.map(|value| {
        if free {
            value.round()
        } else {
            (value / 100.0).round() * 100.0
        }
    })
}

pub fn color_rgba(color: &str) -> [f32; 4] {
    let hex = color.strip_prefix('#').unwrap_or(color);
    if hex.len() < 6 {
        return [0.5, 0.5, 0.5, 1.0];
    }
    let parse = |start: usize| {
        u8::from_str_radix(&hex[start..start + 2], 16)
            .ok()
            .map(|value| f32::from(value) / 255.0)
            .unwrap_or(0.5)
    };
    [parse(0), parse(2), parse(4), 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tube_endpoint_matches_migrated_geometry() {
        assert_eq!(
            tube_endpoint([0.0, 0.0, 0.0], [4.0, 0.0, 0.0, 0.0], 35.0),
            [350.0, 0.0, 0.0]
        );
    }

    #[test]
    fn selection_closure_contains_connected_tubes_and_slide() {
        let design: DesignView = serde_json::from_value(json!({
            "tubes": [
                {"id":"t1","colorId":2,"color":"red","position":[0,0,0],"direction":[4,0,0,0],"length":35,"visible":true},
                {"id":"t2","colorId":3,"color":"green","position":[400,0,0],"direction":[0,4,0,0],"length":35,"visible":true}
            ],
            "connectors": [
                {"id":"c1","type":1,"position":[0,0,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c2","type":1,"position":[400,0,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c3","type":1,"position":[400,400,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0}
            ],
            "panels": [],
            "slides": [{"id":"s1","topTubeId":"t1","handleTubeId":"t2","color":"#e53e3e"}],
            "corners": [],
            "bridges": []
        }))
        .expect("valid design fixture");
        let closure = move_closure(&design, &["t1".to_owned()]);
        assert!(closure.contains(&"t2".to_owned()));
        assert!(closure.contains(&"s1".to_owned()));
    }

    #[test]
    fn translating_a_selected_assembly_preserves_relative_geometry() {
        let mut design = DesignView::default();
        design.tubes.push(TubeView {
            id: "t1".to_owned(),
            color: "red".to_owned(),
            position: [0.0, 0.0, 0.0],
            direction: [4.0, 0.0, 0.0, 0.0],
            length: 35.0,
            visible: true,
            ..TubeView::default()
        });
        design.connectors.push(ConnectorView {
            id: "c1".to_owned(),
            position: [0.0, 0.0, 0.0],
            ..ConnectorView::default()
        });
        let moved = translated_design(&design, &["t1".to_owned()], [100.0, 0.0, 0.0]);
        assert_eq!(moved.tubes[0].position, [100.0, 0.0, 0.0]);
        assert_eq!(moved.connectors[0].position, [100.0, 0.0, 0.0]);
        assert_eq!(
            moved.tubes[0].far_point(),
            [100.0 + design.tubes[0].far_point()[0], 0.0, 0.0]
        );
    }

    #[test]
    fn snapping_uses_ten_centimetre_steps() {
        assert_eq!(
            snap_delta([149.0, -151.0, 50.0], false),
            [100.0, -200.0, 100.0]
        );
        assert_eq!(
            snap_delta([149.0, -151.0, 50.0], true),
            [149.0, -151.0, 50.0]
        );
    }
}
