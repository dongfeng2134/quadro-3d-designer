mod selection;

use clap::{Parser, Subcommand};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "quadro", about = "QUADRO Designer file CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Inspect {
        file: PathBuf,
        #[arg(long)]
        brief: bool,
    },
    Move {
        file: PathBuf,
        #[arg(long)]
        ids: String,
        #[arg(long)]
        by: String,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long = "in-place")]
        in_place: bool,
        #[arg(long)]
        preview: bool,
    },
    AddTube {
        file: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long)]
        from: String,
        #[arg(long)]
        axis: String,
        #[arg(long)]
        length: String,
        #[arg(long)]
        color: String,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long = "in-place")]
        in_place: bool,
        #[arg(long)]
        preview: bool,
    },
    Delete {
        file: PathBuf,
        #[arg(long)]
        ids: String,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long = "in-place")]
        in_place: bool,
    },
    DeleteConnectors {
        file: PathBuf,
        #[arg(long)]
        ids: String,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long = "in-place")]
        in_place: bool,
    },
    Apply {
        file: PathBuf,
        #[arg(long)]
        operations: String,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long = "in-place")]
        in_place: bool,
        #[arg(long)]
        preview: bool,
    },
    Preview {
        file: Option<PathBuf>,
        #[arg(long)]
        background: bool,
        #[arg(long)]
        status: bool,
        #[arg(long)]
        stop: bool,
    },
}

struct LoadedDesign {
    design: Value,
    format: &'static str,
    file: PathBuf,
}

#[derive(Clone)]
struct MoveOperation {
    ids: Vec<String>,
    delta_cm: [f64; 3],
}

struct AddTubeRequest {
    id: String,
    from: [f64; 3],
    axis: [f64; 4],
    length: f64,
    color: (&'static str, u64),
    out: Option<PathBuf>,
    in_place: bool,
    preview: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("quadro: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Inspect { file, brief } => inspect(&file, brief),
        Command::Move {
            file,
            ids,
            by,
            out,
            in_place,
            preview,
        } => {
            reject_both_outputs(&out, in_place)?;
            let ids = parse_ids(&ids)?;
            let delta = read_vector(&by, "--by")?;
            mutate_moves(
                &file,
                &[MoveOperation {
                    ids,
                    delta_cm: delta,
                }],
                out.as_deref(),
                in_place,
                preview,
            )
        }
        Command::AddTube {
            file,
            id,
            from,
            axis,
            length,
            color,
            out,
            in_place,
            preview,
        } => {
            reject_both_outputs(&out, in_place)?;
            let length = length
                .parse::<f64>()
                .map_err(|_| "--length must be a finite number".to_owned())?;
            add_tube(
                &file,
                AddTubeRequest {
                    id,
                    from: read_vector(&from, "--from")?,
                    axis: read_axis(&axis)?,
                    length,
                    color: read_color(&color)?,
                    out,
                    in_place,
                    preview,
                },
            )
        }
        Command::Delete {
            file,
            ids,
            out,
            in_place,
        } => {
            reject_both_outputs(&out, in_place)?;
            delete_objects(&file, &parse_ids(&ids)?, out.as_deref(), in_place)
        }
        Command::DeleteConnectors {
            file,
            ids,
            out,
            in_place,
        } => {
            reject_both_outputs(&out, in_place)?;
            delete_connectors(&file, &parse_ids(&ids)?, out.as_deref(), in_place)
        }
        Command::Apply {
            file,
            operations,
            out,
            in_place,
            preview,
        } => {
            reject_both_outputs(&out, in_place)?;
            let operations = parse_operations(&operations)?;
            mutate_moves(&file, &operations, out.as_deref(), in_place, preview)
        }
        Command::Preview {
            file,
            background: _,
            status,
            stop,
        } => preview(file.as_deref(), status, stop),
    }
}

fn reject_both_outputs(out: &Option<PathBuf>, in_place: bool) -> Result<(), String> {
    if out.is_some() && in_place {
        Err("use either --out or --in-place, not both".to_owned())
    } else {
        Ok(())
    }
}

fn parse_ids(value: &str) -> Result<Vec<String>, String> {
    let ids = value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .fold(Vec::new(), |mut ids, item| {
            if !ids.iter().any(|existing| existing == item) {
                ids.push(item.to_owned());
            }
            ids
        });
    if ids.is_empty() {
        Err("--ids must contain at least one object ID".to_owned())
    } else {
        Ok(ids)
    }
}

fn read_vector(value: &str, label: &str) -> Result<[f64; 3], String> {
    let atoms = value.split(',').map(str::trim).collect::<Vec<_>>();
    let numbers = atoms
        .iter()
        .map(|value| {
            value
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
        })
        .collect::<Option<Vec<_>>>();
    match numbers {
        Some(numbers) if numbers.len() == 3 => Ok([numbers[0], numbers[1], numbers[2]]),
        _ => Err(format!(
            "{label} must contain three finite numbers in x,y,z order"
        )),
    }
}

fn read_axis(value: &str) -> Result<[f64; 4], String> {
    match value.to_ascii_uppercase().as_str() {
        "+X" => Ok([4.0, 0.0, 0.0, 0.0]),
        "-X" => Ok([-4.0, 0.0, 0.0, 0.0]),
        "+Y" => Ok([0.0, 4.0, 0.0, 0.0]),
        "-Y" => Ok([0.0, -4.0, 0.0, 0.0]),
        "+Z" => Ok([0.0, 0.0, 4.0, 0.0]),
        "-Z" => Ok([0.0, 0.0, -4.0, 0.0]),
        _ => Err("--axis must be +X, -X, +Y, -Y, +Z, or -Z".to_owned()),
    }
}

fn read_color(value: &str) -> Result<(&'static str, u64), String> {
    match value.to_ascii_lowercase().as_str() {
        "red" => Ok(("red", 2)),
        "green" => Ok(("green", 3)),
        "blue" => Ok(("blue", 4)),
        "yellow" => Ok(("yellow", 5)),
        _ => Err("--color must be red, green, blue, or yellow".to_owned()),
    }
}

fn parse_operations(value: &str) -> Result<Vec<MoveOperation>, String> {
    let parsed: Value = serde_json::from_str(value)
        .map_err(|error| format!("--operations is not valid JSON: {error}"))?;
    let entries = parsed
        .as_array()
        .filter(|entries| !entries.is_empty())
        .ok_or_else(|| "--operations must be a non-empty JSON array".to_owned())?;
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let object = entry
                .as_object()
                .ok_or_else(|| format!("operation {index} must be an object"))?;
            let ids = object
                .get("ids")
                .and_then(Value::as_array)
                .filter(|ids| {
                    !ids.is_empty()
                        && ids
                            .iter()
                            .all(|id| id.as_str().is_some_and(|id| !id.is_empty()))
                })
                .ok_or_else(|| format!("operation {index}.ids must be a non-empty string array"))?
                .iter()
                .filter_map(Value::as_str)
                .fold(Vec::new(), |mut ids, id| {
                    if !ids.iter().any(|existing| existing == id) {
                        ids.push(id.to_owned());
                    }
                    ids
                });
            let by = object
                .get("by")
                .and_then(Value::as_array)
                .filter(|values| values.len() == 3)
                .and_then(|values| {
                    values
                        .iter()
                        .map(|value| value.as_f64().filter(|value| value.is_finite()))
                        .collect::<Option<Vec<_>>>()
                })
                .ok_or_else(|| {
                    format!("operation {index}.by must contain three finite numbers in x,y,z order")
                })?;
            Ok(MoveOperation {
                ids,
                delta_cm: [by[0], by[1], by[2]],
            })
        })
        .collect()
}

fn absolute(path: &Path) -> Result<PathBuf, String> {
    std::path::absolute(path)
        .map_err(|error| format!("cannot resolve \"{}\": {error}", path.display()))
}

fn normalize_design(value: Value) -> Result<Value, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "file does not contain a Design object".to_owned())?;
    let mut normalized = Map::new();
    for field in [
        "tubes",
        "connectors",
        "panels",
        "slides",
        "corners",
        "bridges",
    ] {
        let items = match object.get(field) {
            None | Some(Value::Null) => json!([]),
            Some(items) => items.clone(),
        };
        let array = items
            .as_array()
            .ok_or_else(|| format!("Design.{field} must be an array"))?;
        for item in array {
            if !item
                .as_object()
                .and_then(|object| object.get("id"))
                .and_then(Value::as_str)
                .is_some()
            {
                return Err(format!(
                    "every item in Design.{field} must have a string id"
                ));
            }
        }
        normalized.insert(field.to_owned(), items);
    }
    Ok(Value::Object(normalized))
}

fn load_design(path: &Path) -> Result<LoadedDesign, String> {
    let file = absolute(path)?;
    let text = fs::read_to_string(&file)
        .map_err(|error| format!("cannot read \"{}\": {error}", file.display()))?;
    let format = if file
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        || text.trim_start().starts_with('{')
    {
        "json"
    } else {
        "qdf"
    };
    let raw = if format == "json" {
        serde_json::from_str(&text).map_err(|error| error.to_string())
    } else {
        quadro_core::port::parse_qdf(text)
    }
    .map_err(|error| {
        format!(
            "cannot parse \"{}\" as {}: {error}",
            file.display(),
            format.to_ascii_uppercase()
        )
    })?;
    Ok(LoadedDesign {
        design: normalize_design(raw)?,
        format,
        file,
    })
}

fn inspect(path: &Path, brief: bool) -> Result<(), String> {
    let loaded = load_design(path)?;
    let design = &loaded.design;
    let mut output = Map::new();
    output.insert("file".to_owned(), json!(loaded.file.to_string_lossy()));
    output.insert("format".to_owned(), json!(loaded.format));
    output.insert(
        "counts".to_owned(),
        Value::Object(selection::counts(design)?),
    );

    if brief {
        output.insert(
            "tubes".to_owned(),
            Value::Array(
                items(design, "tubes")?
                    .iter()
                    .map(|tube| {
                        json!({
                            "id": tube.get("id").cloned().unwrap_or(Value::Null),
                            "color": tube.get("color").cloned().unwrap_or(Value::Null),
                            "lengthCm": tube.get("length").cloned().unwrap_or(Value::Null),
                            "position": tube.get("position").cloned().unwrap_or(Value::Null),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert(
            "connectors".to_owned(),
            Value::Array(
                items(design, "connectors")?
                    .iter()
                    .map(|connector| {
                        json!({
                            "id": connector.get("id").cloned().unwrap_or(Value::Null),
                            "position": connector.get("position").cloned().unwrap_or(Value::Null),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert(
            "panels".to_owned(),
            Value::Array(
                items(design, "panels")?
                    .iter()
                    .map(|panel| {
                        json!({
                            "id": panel.get("id").cloned().unwrap_or(Value::Null),
                            "material": panel.get("material").cloned().unwrap_or_else(|| json!("solid")),
                            "center": average(
                                panel.get("corners").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]),
                            ),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert("slides".to_owned(), slide_output(design)?);
        output.insert(
            "corners".to_owned(),
            Value::Array(
                items(design, "corners")?
                    .iter()
                    .map(|corner| {
                        json!({
                            "id": corner.get("id").cloned().unwrap_or(Value::Null),
                            "position": average(&[
                                corner.get("jointPos").cloned().unwrap_or(Value::Null),
                                corner.get("socketPos").cloned().unwrap_or(Value::Null),
                            ]),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert("bridges".to_owned(), bridge_output(design)?);
        print_compact(&Value::Object(output))
    } else {
        output.insert(
            "tubes".to_owned(),
            Value::Array(
                items(design, "tubes")?
                    .iter()
                    .map(|tube| {
                        json!({
                            "id": tube.get("id").cloned().unwrap_or(Value::Null),
                            "color": tube.get("color").cloned().unwrap_or(Value::Null),
                            "lengthCm": tube.get("length").cloned().unwrap_or(Value::Null),
                            "position": tube.get("position").cloned().unwrap_or(Value::Null),
                            "direction": tube.get("direction").cloned().unwrap_or(Value::Null),
                            "curved": tube.get("curved").and_then(Value::as_bool).unwrap_or(false),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert(
            "connectors".to_owned(),
            Value::Array(
                items(design, "connectors")?
                    .iter()
                    .map(|connector| {
                        json!({
                            "id": connector.get("id").cloned().unwrap_or(Value::Null),
                            "position": connector.get("position").cloned().unwrap_or(Value::Null),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert(
            "panels".to_owned(),
            Value::Array(
                items(design, "panels")?
                    .iter()
                    .map(|panel| {
                        json!({
                            "id": panel.get("id").cloned().unwrap_or(Value::Null),
                            "corners": panel.get("corners").cloned().unwrap_or(Value::Null),
                            "material": panel.get("material").cloned().unwrap_or_else(|| json!("solid")),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert("slides".to_owned(), slide_output(design)?);
        output.insert(
            "corners".to_owned(),
            Value::Array(
                items(design, "corners")?
                    .iter()
                    .map(|corner| {
                        json!({
                            "id": corner.get("id").cloned().unwrap_or(Value::Null),
                            "jointPos": corner.get("jointPos").cloned().unwrap_or(Value::Null),
                            "socketPos": corner.get("socketPos").cloned().unwrap_or(Value::Null),
                        })
                    })
                    .collect(),
            ),
        );
        output.insert("bridges".to_owned(), bridge_output(design)?);
        print_pretty(&Value::Object(output))
    }
}

fn items<'a>(design: &'a Value, field: &str) -> Result<&'a Vec<Value>, String> {
    design
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("Design.{field} must be an array"))
}

fn average(points: &[Value]) -> Value {
    if points.is_empty() {
        return Value::Null;
    }
    let mut result = [0.0_f64; 3];
    for point in points {
        if let Some(value) = point.as_array() {
            for (axis, result) in result.iter_mut().enumerate() {
                *result += value.get(axis).and_then(Value::as_f64).unwrap_or(0.0);
            }
        }
    }
    let count = points.len() as f64;
    Value::Array(
        result
            .into_iter()
            .map(|value| selection::number_value(value / count))
            .collect(),
    )
}

fn slide_output(design: &Value) -> Result<Value, String> {
    Ok(Value::Array(
        items(design, "slides")?
            .iter()
            .map(|slide| {
                json!({
                    "id": slide.get("id").cloned().unwrap_or(Value::Null),
                    "topTubeId": slide.get("topTubeId").cloned().unwrap_or(Value::Null),
                    "handleTubeId": slide.get("handleTubeId").cloned().unwrap_or(Value::Null),
                })
            })
            .collect(),
    ))
}

fn bridge_output(design: &Value) -> Result<Value, String> {
    Ok(Value::Array(
        items(design, "bridges")?
            .iter()
            .map(|bridge| {
                json!({
                    "id": bridge.get("id").cloned().unwrap_or(Value::Null),
                    "tubeAId": bridge.get("tubeAId").cloned().unwrap_or(Value::Null),
                    "tubeBId": bridge.get("tubeBId").cloned().unwrap_or(Value::Null),
                })
            })
            .collect(),
    ))
}

fn print_compact(value: &Value) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string(value).map_err(|error| error.to_string())?
    );
    Ok(())
}

fn print_pretty(value: &Value) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(value).map_err(|error| error.to_string())?
    );
    Ok(())
}

fn validate_output(
    loaded: &LoadedDesign,
    out: Option<&Path>,
    in_place: bool,
    preview: bool,
) -> Result<Option<PathBuf>, String> {
    if preview {
        return Err(
            "preview is not available in the Rust file CLI; use the browser preview workflow"
                .to_owned(),
        );
    }
    if out.is_some_and(|path| {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("qdf"))
    }) {
        return Err(
            "--out must be JSON; QDF export drops panels, slides, corners, and bridges".to_owned(),
        );
    }
    if in_place && loaded.format != "json" {
        return Err(
            "--in-place requires Design JSON; use --out to create a JSON working file".to_owned(),
        );
    }
    match (in_place, out) {
        (true, _) => Ok(Some(loaded.file.clone())),
        (false, Some(path)) => Ok(Some(absolute(path)?)),
        (false, None) => Ok(None),
    }
}

fn write_design(path: &Path, design: &Value) -> Result<(), String> {
    let text = format!(
        "{}\n",
        serde_json::to_string_pretty(design).map_err(|error| error.to_string())?
    );
    fs::write(path, text).map_err(|error| format!("cannot write \"{}\": {error}", path.display()))
}

fn mutate_moves(
    file: &Path,
    operations: &[MoveOperation],
    out: Option<&Path>,
    in_place: bool,
    preview: bool,
) -> Result<(), String> {
    let loaded = load_design(file)?;
    let output_path = validate_output(&loaded, out, in_place, preview)?;
    let mut next = loaded.design;
    let mut moved = Vec::new();
    let mut moved_seen = HashSet::new();
    let mut operation_results = Vec::new();
    for operation in operations {
        let missing = operation
            .ids
            .iter()
            .filter(|id| !selection::has_object(&next, id))
            .cloned()
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(format!("unknown object ID(s): {}", missing.join(", ")));
        }
        let result = selection::translate(
            &next,
            &operation.ids,
            [
                operation.delta_cm[0] * 10.0,
                operation.delta_cm[1] * 10.0,
                operation.delta_cm[2] * 10.0,
            ],
        )?;
        next = result.design;
        for id in &result.moved_ids {
            if moved_seen.insert(id.clone()) {
                moved.push(id.clone());
            }
        }
        operation_results.push(json!({
            "selectedIds": operation.ids,
            "movedIds": result.moved_ids,
            "deltaCm": numbers(&operation.delta_cm),
        }));
    }

    let Some(output_path) = output_path else {
        return print_pretty(&next);
    };
    write_design(&output_path, &next)?;

    let mut summary = Map::new();
    summary.insert(
        "file".to_owned(),
        json!(output_path.to_string_lossy().to_string()),
    );
    if operations.len() == 1 {
        summary.insert("selectedIds".to_owned(), json!(operations[0].ids));
    }
    summary.insert("movedIds".to_owned(), json!(moved));
    if operations.len() == 1 {
        summary.insert(
            "deltaCm".to_owned(),
            numbers(operations[0].delta_cm.as_slice()),
        );
    } else {
        summary.insert("operations".to_owned(), Value::Array(operation_results));
    }
    summary.insert("inPlace".to_owned(), json!(in_place));
    summary.insert(
        "counts".to_owned(),
        Value::Object(selection::counts(&next)?),
    );
    print_pretty(&Value::Object(summary))
}

fn add_tube(file: &Path, request: AddTubeRequest) -> Result<(), String> {
    let loaded = load_design(file)?;
    if selection::has_object(&loaded.design, &request.id) {
        return Err(format!("object ID already exists: {}", request.id));
    }
    if ![15.0, 25.0, 35.0].contains(&request.length) {
        return Err("--length must be 15, 25, or 35".to_owned());
    }
    let output_path = validate_output(
        &loaded,
        request.out.as_deref(),
        request.in_place,
        request.preview,
    )?;
    let magnitude = (request.axis[0] * request.axis[0]
        + request.axis[1] * request.axis[1]
        + request.axis[2] * request.axis[2])
        .sqrt();
    let span = (request.length + 5.0) * 10.0;
    let far = [
        (request.from[0] + request.axis[0] / magnitude * span).round(),
        (request.from[1] + request.axis[1] / magnitude * span).round(),
        (request.from[2] + request.axis[2] / magnitude * span).round(),
    ];
    let key = |point: [f64; 3]| {
        format!(
            "{},{},{}",
            point[0].round() as i64,
            point[1].round() as i64,
            point[2].round() as i64
        )
    };
    let connector_points = items(&loaded.design, "connectors")?
        .iter()
        .filter_map(|connector| connector.get("position").and_then(Value::as_array))
        .filter_map(|point| {
            Some([
                point.first()?.as_f64()?,
                point.get(1)?.as_f64()?,
                point.get(2)?.as_f64()?,
            ])
        })
        .map(key)
        .collect::<HashSet<_>>();
    if !connector_points.contains(&key(request.from)) || !connector_points.contains(&key(far)) {
        return Err(format!(
            "tube endpoints require connectors at {} and {}",
            key(request.from),
            key(far)
        ));
    }
    let mut next = loaded.design;
    if let Some(tubes) = next.get_mut("tubes").and_then(Value::as_array_mut) {
        tubes.push(json!({
            "id": &request.id,
            "colorId": request.color.1,
            "color": request.color.0,
            "position": numbers(&request.from),
            "direction": numbers(&request.axis),
            "length": selection::number_value(request.length),
            "visible": true,
        }));
    }
    let Some(output_path) = output_path else {
        return print_pretty(&next);
    };
    write_design(&output_path, &next)?;
    let mut summary = Map::new();
    summary.insert(
        "file".to_owned(),
        json!(output_path.to_string_lossy().to_string()),
    );
    summary.insert("addedId".to_owned(), json!(&request.id));
    summary.insert("inPlace".to_owned(), json!(request.in_place));
    summary.insert(
        "counts".to_owned(),
        Value::Object(selection::counts(&next)?),
    );
    print_pretty(&Value::Object(summary))
}

fn delete_objects(
    file: &Path,
    ids: &[String],
    out: Option<&Path>,
    in_place: bool,
) -> Result<(), String> {
    let loaded = load_design(file)?;
    let missing = ids
        .iter()
        .filter(|id| !selection::has_object(&loaded.design, id))
        .cloned()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!("unknown object ID(s): {}", missing.join(",")));
    }
    let output_path = validate_output(&loaded, out, in_place, false)?;
    let delete_ids = ids.iter().cloned().collect::<HashSet<_>>();
    let mut next = Map::new();
    for field in [
        "tubes",
        "connectors",
        "panels",
        "slides",
        "corners",
        "bridges",
    ] {
        next.insert(
            field.to_owned(),
            Value::Array(
                items(&loaded.design, field)?
                    .iter()
                    .filter(|item| {
                        !item
                            .get("id")
                            .and_then(Value::as_str)
                            .is_some_and(|id| delete_ids.contains(id))
                    })
                    .cloned()
                    .collect(),
            ),
        );
    }
    let next = Value::Object(next);
    let Some(output_path) = output_path else {
        return print_pretty(&next);
    };
    write_design(&output_path, &next)?;
    print_delete_summary(&output_path, ids, in_place, &next)
}

fn delete_connectors(
    file: &Path,
    ids: &[String],
    out: Option<&Path>,
    in_place: bool,
) -> Result<(), String> {
    let loaded = load_design(file)?;
    let connector_ids = items(&loaded.design, "connectors")?
        .iter()
        .filter_map(|connector| connector.get("id").and_then(Value::as_str))
        .collect::<HashSet<_>>();
    let missing = ids
        .iter()
        .filter(|id| !connector_ids.contains(id.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!("unknown connector ID(s): {}", missing.join(",")));
    }
    let output_path = validate_output(&loaded, out, in_place, false)?;
    let delete_ids = ids.iter().cloned().collect::<HashSet<_>>();
    let mut next = loaded.design;
    if let Some(connectors) = next.get_mut("connectors").and_then(Value::as_array_mut) {
        connectors.retain(|connector| {
            !connector
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| delete_ids.contains(id))
        });
    }
    let Some(output_path) = output_path else {
        return print_pretty(&next);
    };
    write_design(&output_path, &next)?;
    print_delete_summary(&output_path, ids, in_place, &next)
}

fn print_delete_summary(
    output_path: &Path,
    ids: &[String],
    in_place: bool,
    design: &Value,
) -> Result<(), String> {
    let mut summary = Map::new();
    summary.insert(
        "file".to_owned(),
        json!(output_path.to_string_lossy().to_string()),
    );
    summary.insert("deletedIds".to_owned(), json!(ids));
    summary.insert("inPlace".to_owned(), json!(in_place));
    summary.insert(
        "counts".to_owned(),
        Value::Object(selection::counts(design)?),
    );
    print_pretty(&Value::Object(summary))
}

fn preview(file: Option<&Path>, status: bool, stop: bool) -> Result<(), String> {
    if status && stop {
        return Err("use either --status or --stop, not both".to_owned());
    }
    if file.is_some() {
        return Err(
            "preview is not available in the Rust file CLI; use the browser preview workflow"
                .to_owned(),
        );
    }
    if status {
        print_pretty(&json!({ "running": false }))
    } else if stop {
        print_pretty(&json!({ "stopped": false, "running": false }))
    } else {
        Err("preview requires an input file".to_owned())
    }
}

fn numbers(values: &[f64]) -> Value {
    Value::Array(
        values
            .iter()
            .map(|value| selection::number_value(*value))
            .collect(),
    )
}
