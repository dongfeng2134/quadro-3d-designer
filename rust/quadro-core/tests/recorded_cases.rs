use quadro_core::{js, port};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");
const FUNCTIONS: [&str; 10] = [
    "computeCurvedEndpoint",
    "computeTubeEndpoint",
    "designToQDF",
    "designToQDFResult",
    "getSelectionCandidates",
    "hasObject",
    "parseQDF",
    "rectsIntersect",
    "snapTranslationDelta",
    "tubeFarConnector",
];

fn argument(args: &[Value], index: usize) -> Result<&Value, String> {
    args.get(index)
        .ok_or_else(|| format!("missing argument {index}"))
}

fn string_argument(args: &[Value], index: usize) -> Result<String, String> {
    argument(args, index)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("argument {index} is not a string"))
}

fn number_argument(args: &[Value], index: usize) -> Result<f64, String> {
    js::as_number(argument(args, index)?).ok_or_else(|| format!("argument {index} is not a number"))
}

fn call(name: &str, args: &[Value]) -> Result<Value, String> {
    match name {
        "hasObject" => port::has_object(argument(args, 0)?.clone(), string_argument(args, 1)?)
            .and_then(|value| serde_json::to_value(value).map_err(|error| error.to_string())),
        "getSelectionCandidates" => port::get_selection_candidates(argument(args, 0)?.clone())
            .and_then(|value| serde_json::to_value(value).map_err(|error| error.to_string())),
        "snapTranslationDelta" => {
            let free = args.get(1).and_then(Value::as_bool);
            let step = args.get(2).cloned().unwrap_or_else(js::undefined);
            port::snap_translation_delta(argument(args, 0)?.clone(), free, step)
        }
        "rectsIntersect" => {
            port::rects_intersect(argument(args, 0)?.clone(), argument(args, 1)?.clone())
                .and_then(|value| serde_json::to_value(value).map_err(|error| error.to_string()))
        }
        "parseQDF" => port::parse_qdf(string_argument(args, 0)?),
        "designToQDFResult" => port::design_to_qdf_result(argument(args, 0)?.clone()),
        "designToQDF" => port::design_to_qdf(argument(args, 0)?.clone())
            .and_then(|value| serde_json::to_value(value).map_err(|error| error.to_string())),
        "computeTubeEndpoint" => port::compute_tube_endpoint(
            argument(args, 0)?.clone(),
            argument(args, 1)?.clone(),
            number_argument(args, 2)?,
        ),
        "computeCurvedEndpoint" => port::compute_curved_endpoint(
            argument(args, 0)?.clone(),
            argument(args, 1)?.clone(),
            argument(args, 2)?.clone(),
            number_argument(args, 3)?,
        ),
        "tubeFarConnector" => port::tube_far_connector(argument(args, 0)?.clone()),
        other => Err(format!("unknown recorded function {other}")),
    }
}

fn assert_json_eq(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(actual), Value::Number(expected)) => assert!(
            numbers_close(actual.as_f64(), expected.as_f64()),
            "numeric mismatch at {path}: {actual} != {expected}"
        ),
        (Value::Array(actual), Value::Array(expected)) => {
            assert_eq!(
                actual.len(),
                expected.len(),
                "array length mismatch at {path}"
            );
            for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                assert_json_eq(actual, expected, &format!("{path}[{index}]"));
            }
        }
        (Value::Object(actual), Value::Object(expected)) => {
            let actual_keys = actual.keys().collect::<Vec<_>>();
            let expected_keys = expected.keys().collect::<Vec<_>>();
            assert_eq!(
                actual_keys, expected_keys,
                "object key order mismatch at {path}"
            );
            for (key, actual) in actual {
                assert_json_eq(actual, &expected[key], &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(actual, expected, "value mismatch at {path}"),
    }
}

fn numbers_close(actual: Option<f64>, expected: Option<f64>) -> bool {
    let (Some(actual), Some(expected)) = (actual, expected) else {
        return false;
    };
    if actual == expected {
        return true;
    }
    if !actual.is_finite()
        || !expected.is_finite()
        || actual.is_sign_negative() != expected.is_sign_negative()
    {
        return false;
    }
    actual.to_bits().abs_diff(expected.to_bits()) <= 8
}

fn assert_case(line_number: usize, case: &Value) {
    let name = case["fn"].as_str().expect("case function name");
    let args = case["args"].as_array().expect("case arguments");
    let result = call(name, args);
    if let Some(error_type) = case.get("error_type").and_then(Value::as_str) {
        let error = result.expect_err(&format!("line {line_number} {name}: expected {error_type}"));
        assert!(
            error.starts_with(error_type),
            "line {line_number} {name}: expected {error_type}, got {error}"
        );
        return;
    }
    if case.get("error").is_some() {
        assert!(
            result.is_err(),
            "line {line_number} {name}: expected an error"
        );
        return;
    }
    let actual = result.unwrap_or_else(|error| panic!("line {line_number} {name}: {error}"));
    let expected = &case["ok"];
    assert_json_eq(&actual, expected, &format!("line {line_number} {name}"));
}

fn run_recorded(function: &str, expected_count: usize) {
    let mut count = 0;
    for (index, line) in CASES.lines().enumerate() {
        let case: Value = serde_json::from_str(line)
            .unwrap_or_else(|error| panic!("line {}: {error}", index + 1));
        if case["fn"] == function {
            assert_case(index + 1, &case);
            count += 1;
        }
    }
    assert_eq!(count, expected_count, "{function} case count");
}

#[test]
fn recorded_case_inventory_is_frozen() {
    let count = CASES.lines().count();
    assert_eq!(count, 3779);
    let mut found = std::collections::BTreeSet::new();
    for line in CASES.lines() {
        let case: Value = serde_json::from_str(line).expect("recorded JSON");
        found.insert(case["fn"].as_str().expect("function name").to_owned());
    }
    assert_eq!(
        found.into_iter().collect::<Vec<_>>(),
        FUNCTIONS.map(str::to_owned)
    );
}

#[test]
fn recorded_has_object_cases() {
    run_recorded("hasObject", 417);
}

#[test]
fn recorded_selection_candidates_cases() {
    run_recorded("getSelectionCandidates", 263);
}

#[test]
fn recorded_translation_snap_cases() {
    run_recorded("snapTranslationDelta", 403);
}

#[test]
fn recorded_rectangle_intersection_cases() {
    run_recorded("rectsIntersect", 399);
}

#[test]
fn recorded_qdf_parser_cases() {
    run_recorded("parseQDF", 278);
}

#[test]
fn recorded_qdf_export_cases() {
    run_recorded("designToQDFResult", 400);
}

#[test]
fn recorded_qdf_text_cases() {
    run_recorded("designToQDF", 399);
}

#[test]
fn recorded_tube_endpoint_cases() {
    run_recorded("computeTubeEndpoint", 409);
}

#[test]
fn recorded_curved_endpoint_cases() {
    run_recorded("computeCurvedEndpoint", 409);
}

#[test]
fn recorded_tube_far_connector_cases() {
    run_recorded("tubeFarConnector", 402);
}
