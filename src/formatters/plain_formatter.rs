use std::collections::VecDeque;

use crate::record::{Record, RecordValue, State};

pub fn format_diff(diff: Vec<Record>) -> String {
    let mut res: Vec<String> = Vec::new();

    for Record { state, key, value } in diff {
        let mut stack = VecDeque::new();
        let mut path = Vec::new();
        path.push(key);
        match value {
            RecordValue::Nested(v) => match state {
                State::ADDED | State::REMOVED => {
                    format_nested(state, &path);
                }
                State::CHANGED | State::UNCHANGED => {
                    stack.push_back(v);
                }
            },
            RecordValue::Primitive { old, new } => {
                res.push(format_primitive(state, &path, old, new));
                path.pop();
            }
        }
        while let Some(cur) = stack.pop_back() {
            for r in cur {
                path.push(r.key);
                match r.value {
                    RecordValue::Nested(v) => match r.state {
                        State::ADDED | State::REMOVED => {
                            format_nested(r.state, &path);
                        }
                        State::CHANGED | State::UNCHANGED => {
                            stack.push_back(v);
                        }
                    },
                    RecordValue::Primitive { old, new } => {
                        res.push(format_primitive(r.state, &path, old, new));
                        path.pop();
                    }
                }
            }
        }
    }
    return res.join("\n");
}

fn format_nested(state: State, path: &Vec<String>) -> String {
    match state {
        State::REMOVED => format!("'{}' was removed", path.join(".")),
        State::ADDED => format!("'{}' was added with [complex value]", path.join(".")),
        _ => String::new(),
    }
}

fn format_primitive(
    state: State,
    path: &Vec<String>,
    old: Option<String>,
    new: Option<String>,
) -> String {
    match state {
        State::REMOVED => format!("'{}' was removed", path.join("."),),
        State::ADDED => format!(
            "'{}' was added with value '{}'",
            path.join("."),
            new.unwrap(),
        ),
        State::CHANGED => format!(
            "'{}' was updated. From '{}' to {}",
            path.join("."),
            old.unwrap(),
            new.unwrap(),
        ),
        State::UNCHANGED => String::new(),
    }
}
