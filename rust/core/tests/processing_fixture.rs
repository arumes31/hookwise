//! The pure processing helpers against Python's answers (rust/harness/gen_processing_fixture.py).

use hookwise_core::processing::{cipp, configuration};
use hookwise_core::routing;
use hookwise_core::{jsonpath, pyjson};
use serde_json::{Map, Value as Json};

fn fixture() -> Json {
    pyjson::loads(include_str!("processing_fixture.json")).expect("fixture")
}

#[test]
fn jsonpath_matches_jsonpath_ng() {
    let f = fixture();
    let data = &f["data"];
    for case in f["jsonpath"].as_array().unwrap() {
        let path = case[0].as_str().unwrap();
        let want = case[1].as_str().map(str::to_string);
        let got = jsonpath::resolve(data, path)
            .filter(|v| !v.is_null() || want.as_deref() == Some("None"))
            .map(pyjson::py_str);
        assert_eq!(got, want, "path {path:?}");
    }
}

#[test]
fn routing_matches_python() {
    let f = fixture();
    let data = &f["data"];
    for case in f["mapping"].as_array().unwrap() {
        let got = Json::Object(routing::apply_mapping(data, case[0].as_str()));
        assert_eq!(got, case[1], "mapping {}", case[0]);
    }
    for case in f["rules"].as_array().unwrap() {
        let (o, m) = routing::apply_rules(data, case[0].as_str());
        assert_eq!(
            Json::Array(vec![Json::Object(o), Json::Array(m)]),
            case[1],
            "rules {}",
            case[0]
        );
    }
    for case in f["regex"].as_array().unwrap() {
        assert_eq!(
            routing::routing_regex_matches(case[0].as_str().unwrap(), case[1].as_str().unwrap()),
            case[2].as_bool().unwrap(),
            "regex {case}"
        );
    }
}

#[test]
fn cipp_and_hints_match_python() {
    let f = fixture();
    for case in f["cipp"].as_array().unwrap() {
        assert_eq!(
            cipp::format_results(&case[0]),
            case[1].as_str().unwrap(),
            "cipp {}",
            case[0]
        );
    }
    for case in f["hints"].as_array().unwrap() {
        let mapped: Map<String, Json> = case[1].as_object().cloned().unwrap_or_default();
        let h = configuration::extract_hints(
            &case[0],
            &mapped,
            case[2].as_str().unwrap(),
            case[3].as_str().unwrap(),
        );
        for field in configuration::FIELDS {
            let got: Vec<Json> = h.field(field).iter().map(|c| c.to_json()).collect();
            assert_eq!(
                Json::Array(got),
                case[4][field],
                "hints {field} for {}",
                case[0]
            );
        }
    }
}
