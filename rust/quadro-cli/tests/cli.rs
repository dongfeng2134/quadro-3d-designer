use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_quadro"))
        .args(args)
        .output()
        .expect("run quadro")
}

fn small_design() -> Value {
    json!({
        "tubes": [
            {
                "id": "t_1",
                "colorId": 2,
                "color": "red",
                "position": [0, 0, 0],
                "direction": [4, 0, 0, 0],
                "length": 35,
                "visible": true
            },
            {
                "id": "t_2",
                "colorId": 3,
                "color": "green",
                "position": [400, 0, 0],
                "direction": [0, 4, 0, 0],
                "length": 35,
                "visible": true
            }
        ],
        "connectors": [
            {
                "id": "c_1",
                "type": 1,
                "position": [0, 0, 0],
                "direction": [4, 0, 0, 0],
                "visible": true,
                "bitmask": 4095,
                "id1": 0,
                "id2": 0
            },
            {
                "id": "c_2",
                "type": 1,
                "position": [400, 0, 0],
                "direction": [4, 0, 0, 0],
                "visible": true,
                "bitmask": 4095,
                "id1": 0,
                "id2": 0
            },
            {
                "id": "c_3",
                "type": 1,
                "position": [400, 400, 0],
                "direction": [4, 0, 0, 0],
                "visible": true,
                "bitmask": 4095,
                "id1": 0,
                "id2": 0
            }
        ],
        "panels": [],
        "slides": [{
            "id": "sl_1",
            "topTubeId": "t_1",
            "handleTubeId": "t_2",
            "color": "#e53e3e"
        }],
        "corners": [],
        "bridges": []
    })
}

#[test]
fn inspect_brief_reads_the_fixture_qdf() {
    let qdf = repository_root().join("tests/ui/fixtures/a0128.qdf");
    let output = run(&["inspect", &qdf.to_string_lossy(), "--brief"]);
    assert!(output.status.success(), "{output:?}");
    let json: Value = serde_json::from_slice(&output.stdout).expect("inspect JSON");
    assert_eq!(json["format"], "qdf");
    assert_eq!(json["counts"]["tubes"], 63);
    assert_eq!(json["counts"]["connectors"], 38);
}

#[test]
fn move_preserves_connected_geometry_and_writes_json() {
    let directory = tempfile::tempdir().expect("temp dir");
    let input = directory.path().join("input.json");
    let output_path = directory.path().join("moved.json");
    fs::write(
        &input,
        serde_json::to_string_pretty(&small_design()).expect("serialize"),
    )
    .expect("write input");

    let output = run(&[
        "move",
        &input.to_string_lossy(),
        "--ids",
        "t_1",
        "--by",
        "10,0,0",
        "--out",
        &output_path.to_string_lossy(),
    ]);
    assert!(output.status.success(), "{output:?}");
    let summary: Value = serde_json::from_slice(&output.stdout).expect("summary JSON");
    assert_eq!(summary["deltaCm"], json!([10, 0, 0]));
    assert!(
        summary["movedIds"]
            .as_array()
            .expect("moved ids")
            .iter()
            .any(|id| id == "sl_1")
    );

    let moved: Value =
        serde_json::from_slice(&fs::read(output_path).expect("moved file")).expect("design JSON");
    assert_eq!(moved["tubes"][0]["position"], json!([100, 0, 0]));
    assert_eq!(moved["tubes"][1]["position"], json!([500, 0, 0]));
    assert_eq!(moved["connectors"][2]["position"], json!([500, 400, 0]));
    assert_eq!(moved["slides"][0]["id"], "sl_1");
}

#[test]
fn add_tube_requires_both_endpoint_connectors() {
    let directory = tempfile::tempdir().expect("temp dir");
    let input = directory.path().join("input.json");
    let output_path = directory.path().join("added.json");
    fs::write(
        &input,
        serde_json::to_string(&small_design()).expect("serialize"),
    )
    .expect("write input");

    let output = run(&[
        "add-tube",
        &input.to_string_lossy(),
        "--id",
        "t_new",
        "--from",
        "0,0,0",
        "--axis",
        "+X",
        "--length",
        "35",
        "--color",
        "blue",
        "--out",
        &output_path.to_string_lossy(),
    ]);
    assert!(output.status.success(), "{output:?}");
    let added: Value =
        serde_json::from_slice(&fs::read(output_path).expect("added file")).expect("design JSON");
    assert_eq!(added["tubes"].as_array().map(Vec::len), Some(3));
    assert_eq!(added["tubes"][2]["id"], "t_new");
    assert_eq!(added["tubes"][2]["colorId"], 4);
}

#[test]
fn unsafe_or_unimplemented_output_modes_fail_explicitly() {
    let directory = tempfile::tempdir().expect("temp dir");
    let input = directory.path().join("input.json");
    fs::write(
        &input,
        serde_json::to_string(&small_design()).expect("serialize"),
    )
    .expect("write input");
    let qdf_output = directory.path().join("out.qdf");
    let rejected = run(&[
        "move",
        &input.to_string_lossy(),
        "--ids",
        "t_1",
        "--by",
        "1,0,0",
        "--out",
        &qdf_output.to_string_lossy(),
    ]);
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("--out must be JSON"));

    let preview = run(&[
        "move",
        &input.to_string_lossy(),
        "--ids",
        "t_1",
        "--by",
        "1,0,0",
        "--out",
        &directory.path().join("preview.json").to_string_lossy(),
        "--preview",
    ]);
    assert!(!preview.status.success());
    assert!(String::from_utf8_lossy(&preview.stderr).contains("preview is not available"));
}

#[test]
fn delete_connectors_removes_only_requested_connectors() {
    let directory = tempfile::tempdir().expect("temp dir");
    let input = directory.path().join("input.json");
    let output_path = directory.path().join("deleted.json");
    fs::write(
        &input,
        serde_json::to_string(&small_design()).expect("serialize"),
    )
    .expect("write input");
    let output = run(&[
        "delete-connectors",
        &input.to_string_lossy(),
        "--ids",
        "c_2",
        "--out",
        &output_path.to_string_lossy(),
    ]);
    assert!(output.status.success(), "{output:?}");
    let deleted: Value =
        serde_json::from_slice(&fs::read(output_path).expect("deleted file")).expect("design JSON");
    assert_eq!(deleted["connectors"].as_array().map(Vec::len), Some(2));
    assert_eq!(deleted["tubes"].as_array().map(Vec::len), Some(2));
}
