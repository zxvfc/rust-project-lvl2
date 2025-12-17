use crate::record::{Record, RecordValue, State};

const INDENT_SYMBOL: &str = "  ";

pub fn format_diff(diff: Vec<Record>, indent_level: usize, need_status: bool) -> String {
    let indent = INDENT_SYMBOL.repeat(indent_level);
    let mut to_print = String::from("{\n");
    for Record { state, key, value } in diff {
        let part = match value {
            RecordValue::Primitive { old, new } => match state {
                State::ADDED => format!(
                    "{indent}{} {key}: {}\n",
                    if need_status { "+" } else { " " },
                    new.unwrap()
                ),
                State::REMOVED => format!(
                    "{indent}{} {key}: {}\n",
                    if need_status { "-" } else { " " },
                    old.unwrap()
                ),
                State::UNCHANGED => format!("{indent}  {key}: {}\n", old.unwrap()),
                State::CHANGED => format!(
                    "{}{}",
                    format!(
                        "{indent}{} {key}: {}\n",
                        if need_status { "-" } else { " " },
                        old.unwrap()
                    ),
                    format!(
                        "{indent}{} {key}: {}\n",
                        if need_status { "+" } else { " " },
                        new.unwrap()
                    ),
                ),
            },
            RecordValue::Nested(v) => {
                let state_sign = match state {
                    State::REMOVED => "-",
                    State::ADDED => "+",
                    State::CHANGED | State::UNCHANGED => " ",
                };
                format!(
                    "{indent}{} {key}: {}",
                    if need_status { state_sign } else { " " },
                    format_diff(
                        v,
                        indent_level + 1,
                        state == State::UNCHANGED || state == State::CHANGED,
                    )
                )
            }
        };
        to_print.push_str(&part);
    }
    to_print.push_str(&"  ".repeat(indent_level - 1));
    to_print.push_str("}\n");
    to_print
}
