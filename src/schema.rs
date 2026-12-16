use serde_json::json;

fn schema(selectors: &[&str]) -> serde_json::Value {
    let nonempty = json!({ "type": "string", "minLength": 1 });
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["changes"],
        "properties": {
            "changes": {
                "type": "array",
                "minItems": 1,
                "maxItems": 8,
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["selector", "property", "old", "new"],
                    "properties": {
                        "selector": { "type": "string", "enum": selectors },
                        "property": nonempty,
                        "old": nonempty,
                        "new": nonempty
                    }
                }
            }
        }
    })
}

pub fn for_css(css: &str, task: &str) -> Result<serde_json::Value, String> {
    let words = task.to_ascii_lowercase();
    let words = words
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .collect::<Vec<_>>();
    let mut matched = Vec::new();
    let mut schema = schema(&[]);
    let changes = &mut schema["properties"]["changes"];
    let mut variants = Vec::new();
    for rule in css.trim().split_terminator('}') {
        let (sel, props) = rule.split_once('{').ok_or("Missing rule")?;
        for decl in props.trim().split_terminator(';') {
            let (prop, value) = decl.split_once(':').ok_or("Missing declaration")?;
            let prop = prop.trim();
            let pattern = match prop {
                "color" | "background" | "background-color" | "border-color" | "outline-color" => {
                    "^#[0-9a-fA-F]{6}$"
                }
                "font-weight" => "^(normal|bold|[4-8]00)$",
                "margin" | "padding" | "gap" | "border-radius" | "font-size" | "width"
                | "height" | "max-width" => "^[0-9]{1,3}(px|rem|em|%|vw|vh)$",
                _ => continue,
            };
            let mut item = changes["items"].clone();
            for (key, v) in [
                ("selector", sel.trim()),
                ("property", prop),
                ("old", value.trim()),
            ] {
                item["properties"][key]["enum"] = json!([v]);
            }
            item["properties"]["new"]["pattern"] = json!(pattern);
            if words.contains(&prop)
                || (words.contains(&"colors") && (prop.ends_with("color") || prop == "background"))
            {
                matched.push(item.clone());
            }
            variants.push(item);
        }
    }
    if !matched.is_empty() {
        variants = matched;
    }
    if variants.is_empty() {
        return Err("No supported CSS properties.".into());
    }
    changes["maxItems"] = json!(variants.len().min(8));
    changes["items"] = json!({"anyOf":variants});
    Ok(schema)
}
pub fn allowed(schema: &serde_json::Value, change: &serde_json::Value) -> bool {
    schema["properties"]["changes"]["items"]["anyOf"]
        .as_array()
        .is_some_and(|variants| {
            variants.iter().any(|item| {
                ["selector", "property", "old"]
                    .iter()
                    .all(|k| item["properties"][*k]["enum"][0] == change[*k])
            })
        })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ollama_changes_schema() {
        let s = schema(&[".btn", "#hero"]);
        let changes = &s["properties"]["changes"];
        let item = &changes["items"];
        assert_eq!(s["additionalProperties"], false);
        assert_eq!(changes["minItems"], 1);
        assert_eq!(changes["maxItems"], 8);
        assert_eq!(item["additionalProperties"], false);
        assert_eq!(
            item["required"],
            json!(["selector", "property", "old", "new"])
        );
        assert_eq!(
            item["properties"]["selector"]["enum"],
            json!([".btn", "#hero"])
        );
        for key in ["property", "old", "new"] {
            assert_eq!(item["properties"][key]["type"], "string");
            assert_eq!(item["properties"][key]["minLength"], 1);
        }
    }

    #[test]
    fn named_change_cannot_expand_scope() {
        let schema = for_css("body{color:red;padding:8px;}", "change color to #123456").unwrap();
        assert!(!allowed(
            &schema,
            &json!({"selector":"body","property":"padding","old":"8px","new":"123em"})
        ));
    }
}
