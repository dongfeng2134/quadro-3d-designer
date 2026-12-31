use quadro_domain::{js, port};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn call(name: &str, args: &[Value]) -> Result<Value, String> {
    match name {
        "initialState" => port::initial_state(),
        "reduceDesignStateJson" => {
            let state = args
                .first()
                .ok_or_else(|| "missing state argument".to_owned())?
                .clone();
            let action = args
                .get(1)
                .ok_or_else(|| "missing action argument".to_owned())?
                .clone();
            let id_seed = js::as_number(
                args.get(2)
                    .ok_or_else(|| "missing id seed argument".to_owned())?,
            )
            .ok_or_else(|| "id seed is not a number".to_owned())?;
            port::reduce_design_state_json(state, action, id_seed)
        }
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

fn normalize_random_tube(action: &Value, state: &Value, actual: &mut Value, expected: &mut Value) {
    if action["type"] != "ADD_TUBE" || state["selectedColor"] != "random" {
        return;
    }
    let existing = state["design"]["tubes"]
        .as_array()
        .map(|tubes| {
            tubes
                .iter()
                .filter_map(|tube| tube["id"].as_str())
                .collect::<std::collections::HashSet<_>>()
        })
        .unwrap_or_default();
    for value in [actual, expected] {
        let Some(tubes) = value["design"]["tubes"].as_array_mut() else {
            continue;
        };
        let Some(tube) = tubes
            .iter_mut()
            .find(|tube| tube["id"].as_str().is_some_and(|id| !existing.contains(id)))
        else {
            continue;
        };
        let color = tube["color"].as_str().expect("new tube color");
        let color_id = tube["colorId"].as_f64().expect("new tube colorId");
        let expected_id = match color {
            "red" => 2.0,
            "green" => 3.0,
            "blue" => 4.0,
            "yellow" => 5.0,
            other => panic!("unexpected random tube color {other}"),
        };
        assert_eq!(color_id, expected_id);
        tube["color"] = Value::String("random-color".to_owned());
        tube["colorId"] = Value::from(0);
    }
}

#[test]
fn recorded_case_inventory_is_frozen() {
    assert_eq!(CASES.lines().count(), 258);
    for line in CASES.lines() {
        let case: Value = serde_json::from_str(line).expect("recorded JSON");
        assert!(matches!(
            case["fn"].as_str(),
            Some("initialState" | "reduceDesignStateJson")
        ));
    }
}

#[test]
fn recorded_reducer_cases_match() {
    let mut count = 0;
    for (index, line) in CASES.lines().enumerate() {
        let case: Value = serde_json::from_str(line)
            .unwrap_or_else(|error| panic!("line {}: {error}", index + 1));
        let name = case["fn"].as_str().expect("function name");
        let args = case["args"].as_array().expect("case arguments");
        let result = call(name, args);
        if case.get("error").is_some() {
            assert!(
                result.is_err(),
                "line {} {name}: expected an error",
                index + 1
            );
        } else {
            let mut actual =
                result.unwrap_or_else(|error| panic!("line {} {name}: {error}", index + 1));
            let mut expected = case["ok"].clone();
            if name == "reduceDesignStateJson" {
                normalize_random_tube(&args[1], &args[0], &mut actual, &mut expected);
            }
            assert_json_eq(&actual, &expected, &format!("line {} {name}", index + 1));
        }
        count += 1;
    }
    assert_eq!(count, 258);
}
