use serde_json::Value;
use std::collections::HashMap;

pub enum ContentType {
    JSON,
    YAML,
}

pub fn parse_content(content: String, content_type: ContentType) -> HashMap<String, Value> {
    match content_type {
        ContentType::JSON => read_json(content),
        ContentType::YAML => read_yaml(content),
    }
}

fn read_json(json: String) -> HashMap<String, Value> {
    serde_json::from_str(&json).unwrap()
}

fn read_yaml(yaml: String) -> HashMap<String, Value> {
    serde_yaml::from_str(&yaml).unwrap()
}
