use super::{OptionData, Selection, normalize};
use serde_json::{Value, json};
fn options(spec: &Value) -> Vec<OptionData<String>> {
    let mut result = Vec::new();
    for node in spec["nodes"].as_array().unwrap() {
        let grouped = node.get("options").is_some();
        let rows = if grouped {
            node["options"].as_array().unwrap().clone()
        } else {
            vec![node.clone()]
        };
        for item in rows {
            let text = normalize(item["text"].as_str().unwrap_or_default());
            result.push(OptionData {
                key: item["id"].as_str().unwrap().to_owned(),
                value: item["value"].as_str().unwrap_or(&text).to_owned(),
                text,
                label: item["label"].as_str().map(str::to_owned),
                grouped,
                group_disabled: grouped && node["disabled"] == true,
                disabled: item["disabled"] == true,
                hidden: item["hidden"] == true,
                selected: item["selected"] == true,
                default_selected: false,
                dirty: item["selected"] == true,
            });
        }
    }
    result
}
fn make(spec: &Value) -> Selection<String> {
    let mut model = Selection::new(spec["multiple"] == true);
    for option in options(spec) {
        model.insert(model.options.len(), option);
    }
    model.initialize();
    if let Some(v) = spec
        .get("value")
        .filter(|_| spec.get("controlled").is_some())
        .or_else(|| spec.get("defaultValue"))
    {
        let values = v.as_array().map_or_else(
            || vec![v.as_str().unwrap().to_owned()],
            |vs| vs.iter().map(|v| v.as_str().unwrap().to_owned()).collect(),
        );
        model.apply_property(&values, spec.get("controlled").is_none());
    }
    model
}
fn assert_state(model: &Selection<String>, spec: &Value, expected: &Value, label: &str) {
    assert_eq!(
        model.value(),
        expected["value"].as_str().unwrap(),
        "{label} value"
    );
    assert_eq!(
        model.index().map_or(-1, |v| v as i64),
        expected["index"].as_i64().unwrap(),
        "{label} index"
    );
    assert_eq!(
        model.multiple,
        expected["multiple"] == true,
        "{label} multiple"
    );
    assert_eq!(
        model.value_missing(spec["required"] == true),
        expected["valueMissing"] == true,
        "{label} valueMissing"
    );
    assert_eq!(
        json!(model.entries(Some("fruit"), spec["disabled"] == true)),
        expected["entries"],
        "{label} entries"
    );
    let observed: Vec<_> = model.options.iter().map(|o|json!({"id":o.key,"value":o.value,"text":o.text,"label":o.label.as_deref().unwrap_or(&o.text),"selected":o.selected,"defaultSelected":o.default_selected,"disabled":o.disabled,"groupDisabled":o.group_disabled,"hidden":o.hidden})).collect();
    let wanted: Vec<_> = expected["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            let mut o = o.clone();
            o.as_object_mut().unwrap().remove("group");
            o
        })
        .collect();
    assert_eq!(json!(observed), json!(wanted), "{label} option flags");
}
#[test]
fn native_html_api_and_form_entries_match_the_actual_browser_sequences() {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/native-select-cases.json"
    ))
    .unwrap();
    let reference: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/native-select-semantics-browser.json"
    ))
    .unwrap();
    let mut states = 0;
    for report in reference["reports"].as_array().unwrap() {
        let spec = cases
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == report["name"])
            .unwrap();
        let mut model = make(spec);
        for phase in report["phases"].as_array().unwrap() {
            let op = phase["op"].as_str().unwrap();
            match op {
                "initial" => (),
                "value-last" => {
                    if let Some(value) = model.options.last().map(|o| o.value.clone()) {
                        model.set_value(&value);
                    }
                }
                "selected-off" => {
                    if let Some(i) = model.index() {
                        model.set_selected(i, false);
                    }
                }
                "index-none" => model.set_index(None),
                "first-off" => {
                    if !model.options.is_empty() {
                        model.set_selected(0, false);
                    }
                }
                "reset" | "reset-inserted" | "reset-final" => model.reset(),
                "default-first-on" => {
                    if !model.options.is_empty() {
                        model.set_default(0, true);
                    }
                }
                "first-on" => {
                    if !model.options.is_empty() {
                        model.set_selected(0, true);
                    }
                }
                "default-first-off-dirty" => {
                    if !model.options.is_empty() {
                        model.set_default(0, false);
                    }
                }
                "insert-selected" => model.insert(
                    0,
                    OptionData {
                        key: "inserted".into(),
                        value: "inserted".into(),
                        text: "Inserted option".into(),
                        label: None,
                        grouped: false,
                        group_disabled: false,
                        disabled: false,
                        hidden: false,
                        selected: true,
                        default_selected: true,
                        dirty: false,
                    },
                ),
                "remove-selected" => {
                    if let Some(i) = model.index() {
                        model.remove(i);
                    }
                }
                "toggle-multiple" => model.set_multiple(!model.multiple),
                "missing-value" => model.set_value("not-an-option"),
                _ => panic!("unhandled browser operation {op}"),
            }
            assert_state(
                &model,
                spec,
                &phase["state"],
                &format!("{}/{op}", report["name"]),
            );
            states += 1;
        }
    }
    assert_eq!(states, 34 * 15);
}
#[test]
fn html_text_collapses_only_its_five_space_characters() {
    assert_eq!(normalize("  A\t\n\r\x0c B  "), "A B");
    assert_eq!(
        normalize("A\u{000b}\u{00a0}\u{2003}B"),
        "A\u{000b}\u{00a0}\u{2003}B"
    );
}
#[test]
fn duplicate_values_keep_option_identity_and_required_empty_is_a_structural_placeholder() {
    let spec = json!({"nodes":[{"id":"a","text":"First","value":"x"},{"id":"b","text":"Second","value":"x"}]});
    let mut model = make(&spec);
    model.set_index(Some(1));
    assert_eq!(model.index(), Some(1));
    assert_eq!(model.value(), "x");
    model.set_value("x");
    assert_eq!(model.index(), Some(0));
    let mut grouped = model.options[0].clone();
    grouped.value.clear();
    grouped.grouped = true;
    let mut second = Selection::new(false);
    second.insert(0, grouped);
    assert!(!second.value_missing(true));
    second.options[0].grouped = false;
    assert!(second.value_missing(true));
}
