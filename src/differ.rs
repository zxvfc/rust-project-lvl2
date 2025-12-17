use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use crate::record::{Record, RecordValue, State};

fn build_record(state: State, key: &str, old: Option<&Value>, new: Option<&Value>) -> Record {
    Record {
        state,
        key: key.to_string(),
        value: match (&old, &new) {
            (Some(Value::Object(v1)), Some(Value::Object(v2))) => {
                RecordValue::Nested(compare_nested(&v1, &v2))
            }
            (Some(Value::Object(v1)), None) => {
                RecordValue::Nested(compare_nested(&v1, &Map::new()))
            }
            (None, Some(Value::Object(v2))) => {
                RecordValue::Nested(compare_nested(&Map::new(), &v2))
            }
            _ => RecordValue::Primitive {
                old: old.map(|v| v.to_string()),
                new: new.map(|v| v.to_string()),
            },
        },
    }
}

pub fn compare(c1: &HashMap<String, Value>, c2: &HashMap<String, Value>) -> Vec<Record> {
    let all_keys: HashSet<_> = c1.keys().chain(c2.keys()).collect();

    let mut diff = Vec::new();
    for key in all_keys {
        let record = match (c1.get(key), c2.get(key)) {
            (Some(old), Some(new)) => build_record(
                if old != new {
                    State::CHANGED
                } else {
                    State::UNCHANGED
                },
                key,
                Some(old),
                Some(new),
            ),
            (Some(old), None) => build_record(State::REMOVED, key, Some(old), None),
            (None, Some(new)) => build_record(State::ADDED, key, None, Some(new)),
            (None, None) => unreachable!(),
        };
        diff.push(record);
    }
    diff.sort_by(|a, b| a.key.cmp(&b.key));
    diff
}

fn compare_nested(c1: &Map<String, Value>, c2: &Map<String, Value>) -> Vec<Record> {
    let all_keys: HashSet<_> = c1.keys().chain(c2.keys()).collect();

    let mut diff = Vec::new();
    for key in all_keys {
        let record = match (c1.get(key), c2.get(key)) {
            (Some(old), Some(new)) => build_record(
                if old != new {
                    State::CHANGED
                } else {
                    State::CHANGED
                },
                key,
                Some(old),
                Some(new),
            ),
            (Some(old), None) => build_record(State::REMOVED, key, Some(old), None),
            (None, Some(new)) => build_record(State::ADDED, key, None, Some(new)),
            (None, None) => unreachable!(),
        };
        diff.push(record);
    }
    diff.sort_by(|a, b| a.key.cmp(&b.key));
    diff
}
