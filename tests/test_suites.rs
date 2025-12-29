#![cfg(feature = "serde")]

use std::{collections::BTreeMap, fmt::Debug, path::Path};

use serde::Deserialize;
use uri_template::{UriTemplate, Value};

mod uritemplate_test {
    use super::check_test_suite;
    #[test]
    fn test_spec_examples() {
        check_test_suite("uritemplate-test/spec-examples.json");
    }

    #[test]
    fn test_spec_examples_by_section() {
        check_test_suite("uritemplate-test/spec-examples-by-section.json");
    }

    #[test]
    fn test_negative_tests() {
        check_test_suite("uritemplate-test/negative-tests.json");
    }

    #[test]
    fn test_extended_tests() {
        check_test_suite("uritemplate-test/extended-tests.json");
    }
}

mod std_uritemplate_tests {
    use super::check_test_suite;
    #[test]
    fn test_std_uritemplate_tests() {
        check_test_suite("std-uritemplate/edge-cases.json");
    }
}

mod additional_tests {
    use super::check_test_suite;
    #[test]
    fn test_parse() {
        check_test_suite("additional/parse.json");
    }

    #[test]
    fn test_negative() {
        check_test_suite("additional/unicode.json");
    }
}

fn check_test_suite(file_name: &str) {
    let test_groups = load_test_suite(file_name);
    println!("Testing {file_name}");
    for (group_name, group) in test_groups {
        println!("Testing group: {group_name}");
        for (idx, (template, expected)) in group.testcases.into_iter().enumerate() {
            println!(
                "Testing group: {group_name}, case({}): template={template:?} expected={expected:#?}",
                idx + 1,
            );
            let template = UriTemplate::parse(template);
            match expected {
                Expected::Bool(false) => match template {
                    Err(e) => {
                        println!("parse error: {}", e);
                    }
                    Ok(t) => {
                        let expanded = t.expand(&group.variables);
                        assert!(
                            expanded.is_err(),
                            "Expected error but got: {}",
                            expanded.unwrap()
                        );
                    }
                },
                Expected::Str(expected) => {
                    assert!(
                        template.is_ok(),
                        "expected Ok but got error {}",
                        template.unwrap_err()
                    );
                    let template = template.unwrap();
                    let expanded = template.expand(&group.variables);
                    assert!(
                        expanded.is_ok(),
                        "expected Ok but got error {}",
                        expanded.unwrap_err()
                    );
                    let expanded = expanded.unwrap();
                    assert_eq!(expanded, expected, "{template:#?}");
                }
                Expected::List(expected) if !expected.is_empty() => {
                    assert!(template.is_ok());
                    let template = template.unwrap();
                    let expanded = template.expand(&group.variables);
                    assert!(
                        expanded.is_ok(),
                        "expected Ok but got error {}",
                        expanded.unwrap_err()
                    );
                    let expanded = expanded.unwrap();
                    assert!(expected.iter().any(|exp| &expanded == exp));
                }
                _ => panic!("invalid expected data"),
            }
        }
    }
}

fn load_test_suite(file_name: &str) -> BTreeMap<String, TestGroup<'static>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(file_name);
    println!("{path:?}");
    let s = std::fs::read_to_string(&path).expect("Unable to read json file");
    serde_json::from_str::<BTreeMap<String, TestGroup<'_>>>(&s)
        .expect("Unable to parse json")
        .into_iter()
        .map(|(k, tg)| {
            (
                k,
                TestGroup {
                    variables: tg
                        .variables
                        .into_iter()
                        .map(|(k, v)| {
                            let v_owned = v.map(|val| val.into_owned());
                            (k, v_owned)
                        })
                        .collect(),
                    ..tg
                },
            )
        })
        .collect()
}

#[derive(Debug, Deserialize)]
struct TestGroup<'a> {
    #[serde(borrow)]
    pub variables: BTreeMap<String, Option<Value<'a>>>,
    pub testcases: Vec<(String, Expected)>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Expected {
    Str(String),
    List(Vec<String>),
    Bool(bool),
}

impl Debug for Expected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expected::Str(s) => Debug::fmt(s, f),
            Expected::List(l) => Debug::fmt(l, f),
            Expected::Bool(b) => Debug::fmt(b, f),
        }
    }
}
