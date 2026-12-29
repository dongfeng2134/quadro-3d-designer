use crate::model::DesignView;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug)]
pub struct TubeColorRow {
    pub color: String,
    pub count: usize,
    pub ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct TubeGroup {
    pub length: i64,
    pub count: usize,
    pub ids: Vec<String>,
    pub colors: Vec<TubeColorRow>,
}

#[derive(Clone, Debug)]
pub struct ConnectorGroup {
    pub key: String,
    pub dirs: usize,
    pub directions: Vec<[i32; 3]>,
    pub count: usize,
    pub ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct PanelGroup {
    pub size: String,
    pub count: usize,
    pub ids: Vec<String>,
    pub colors: Vec<(String, usize, Vec<String>)>,
}

#[derive(Clone, Debug)]
pub struct PartsSummary {
    pub tube_groups: Vec<TubeGroup>,
    pub connector_groups: Vec<ConnectorGroup>,
    pub panel_groups: Vec<PanelGroup>,
    pub corner_ids: Vec<String>,
    pub total: usize,
}

fn point_key(point: [f64; 3]) -> String {
    format!(
        "{},{},{}",
        point[0].round() as i64,
        point[1].round() as i64,
        point[2].round() as i64
    )
}

fn normalize_dir(direction: [f64; 3]) -> [i32; 3] {
    let magnitude =
        (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2])
            .sqrt();
    if magnitude == 0.0 {
        return [0, 0, 0];
    }
    [
        (direction[0] / magnitude).round() as i32,
        (direction[1] / magnitude).round() as i32,
        (direction[2] / magnitude).round() as i32,
    ]
}

fn opposite(a: [i32; 3], b: [i32; 3]) -> bool {
    a[0] + b[0] == 0 && a[1] + b[1] == 0 && a[2] + b[2] == 0
}

fn connector_key(dirs: &[[i32; 3]]) -> (&'static str, usize) {
    let count = dirs.len();
    let opposites = (0..count)
        .flat_map(|index| {
            ((index + 1)..count).filter(move |other| opposite(dirs[index], dirs[*other]))
        })
        .count();
    match count {
        0 | 1 => ("conn.1end", 1),
        2 if opposites > 0 => ("conn.2straight", 2),
        2 => ("conn.2L", 2),
        3 if opposites > 0 => ("conn.3T", 3),
        3 => ("conn.3corner", 3),
        4 if opposites == 2 => ("conn.4cross", 4),
        4 if opposites == 1 => ("conn.4Tcross", 4),
        4 => ("conn.4corner", 4),
        5 => ("conn.5way", 5),
        _ => ("conn.6way", 6),
    }
}

pub fn summarize(design: &DesignView) -> PartsSummary {
    let mut tube_lengths: BTreeMap<i64, Vec<(String, Vec<String>)>> = BTreeMap::new();
    for tube in &design.tubes {
        let colors = tube_lengths.entry(tube.length.round() as i64).or_default();
        if let Some((_, ids)) = colors.iter_mut().find(|(color, _)| *color == tube.color) {
            ids.push(tube.id.clone());
        } else {
            colors.push((tube.color.clone(), vec![tube.id.clone()]));
        }
    }
    let mut tube_groups = Vec::new();
    for (length, colors) in tube_lengths {
        let mut rows = Vec::new();
        let mut ids = Vec::new();
        for (color, group_ids) in colors {
            ids.extend(group_ids.iter().cloned());
            rows.push(TubeColorRow {
                color,
                count: group_ids.len(),
                ids: group_ids,
            });
        }
        tube_groups.push(TubeGroup {
            length,
            count: ids.len(),
            ids,
            colors: rows,
        });
    }

    let mut dirs_by_position: HashMap<String, Vec<[i32; 3]>> = HashMap::new();
    for connector in &design.connectors {
        dirs_by_position
            .entry(point_key(connector.position))
            .or_default();
    }
    for tube in &design.tubes {
        let direction = [tube.direction[0], tube.direction[1], tube.direction[2]];
        dirs_by_position
            .entry(point_key(tube.position))
            .or_default()
            .push(normalize_dir(direction));
        let mut reversed = direction;
        reversed[0] = -reversed[0];
        reversed[1] = -reversed[1];
        reversed[2] = -reversed[2];
        dirs_by_position
            .entry(point_key(tube.far_point()))
            .or_default()
            .push(normalize_dir(reversed));
    }
    for corner in &design.corners {
        let direction = normalize_dir(corner.dir);
        dirs_by_position
            .entry(point_key(corner.joint_pos))
            .or_default()
            .push(direction);
        dirs_by_position
            .entry(point_key(corner.socket_pos))
            .or_default()
            .push([-direction[0], -direction[1], -direction[2]]);
    }

    let mut connector_groups: Vec<ConnectorGroup> = Vec::new();
    let mut connector_indices: HashMap<&str, usize> = HashMap::new();
    for connector in &design.connectors {
        let dirs = dirs_by_position
            .get(&point_key(connector.position))
            .cloned()
            .unwrap_or_default();
        let (key, dirs_count) = connector_key(&dirs);
        let index = *connector_indices.entry(key).or_insert_with(|| {
            let index = connector_groups.len();
            connector_groups.push(ConnectorGroup {
                key: key.to_owned(),
                dirs: dirs_count,
                directions: canonical_directions(key),
                count: 0,
                ids: Vec::new(),
            });
            index
        });
        let group = &mut connector_groups[index];
        group.count += 1;
        group.ids.push(connector.id.clone());
    }
    connector_groups.sort_by_key(|group| std::cmp::Reverse(group.dirs));

    let mut panel_map: BTreeMap<String, Vec<(String, Vec<String>)>> = BTreeMap::new();
    for panel in &design.panels {
        let width = ((panel.corners[0][0] - panel.corners[1][0]).powi(2)
            + (panel.corners[0][1] - panel.corners[1][1]).powi(2)
            + (panel.corners[0][2] - panel.corners[1][2]).powi(2))
        .sqrt()
            / 10.0;
        let height = ((panel.corners[0][0] - panel.corners[3][0]).powi(2)
            + (panel.corners[0][1] - panel.corners[3][1]).powi(2)
            + (panel.corners[0][2] - panel.corners[3][2]).powi(2))
        .sqrt()
            / 10.0;
        let short = width.min(height).round() as i64;
        let long = width.max(height).round() as i64;
        let size = format!("{short}×{long}cm");
        let colors = panel_map.entry(size).or_default();
        if let Some((_, ids)) = colors.iter_mut().find(|(color, _)| *color == panel.color) {
            ids.push(panel.id.clone());
        } else {
            colors.push((panel.color.clone(), vec![panel.id.clone()]));
        }
    }
    let mut panel_groups = Vec::new();
    for (size, colors) in panel_map {
        let mut ids = Vec::new();
        let mut rows = Vec::new();
        for (color, group_ids) in colors {
            ids.extend(group_ids.iter().cloned());
            rows.push((color, group_ids.len(), group_ids));
        }
        panel_groups.push(PanelGroup {
            size,
            count: ids.len(),
            ids,
            colors: rows,
        });
    }

    PartsSummary {
        tube_groups,
        connector_groups,
        panel_groups,
        corner_ids: design.corners.iter().map(|item| item.id.clone()).collect(),
        total: design.tubes.len() + design.connectors.len() + design.panels.len(),
    }
}

fn canonical_directions(key: &str) -> Vec<[i32; 3]> {
    match key {
        "conn.1end" => vec![[0, 1, 0]],
        "conn.2straight" => vec![[0, 1, 0], [0, -1, 0]],
        "conn.2L" => vec![[0, 1, 0], [1, 0, 0]],
        "conn.3T" => vec![[1, 0, 0], [-1, 0, 0], [0, 1, 0]],
        "conn.3corner" => vec![[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        "conn.4cross" => vec![[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]],
        "conn.4Tcross" => vec![[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, 0, 1]],
        "conn.4corner" => vec![[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, -1]],
        "conn.5way" => vec![[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, -1]],
        _ => vec![
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a0128_reference_counts_match_parts_total() {
        let design: DesignView = serde_json::from_str(include_str!(
            "../../../tests/ui/baseline/desktop-a0128.state.json"
        ))
        .ok()
        .and_then(|state: serde_json::Value| {
            serde_json::from_value(state.get("saved")?.get("design")?.clone()).ok()
        })
        .expect("fixture state contains a design");
        let summary = summarize(&design);
        assert_eq!(design.tubes.len(), 63);
        assert_eq!(design.connectors.len(), 38);
        assert_eq!(summary.total, 101);
    }

    #[test]
    fn shapes_classify_common_connectors() {
        assert_eq!(connector_key(&[]).0, "conn.1end");
        assert_eq!(connector_key(&[[1, 0, 0], [-1, 0, 0]]).0, "conn.2straight");
        assert_eq!(connector_key(&[[1, 0, 0], [0, 1, 0]]).0, "conn.2L");
    }
}
