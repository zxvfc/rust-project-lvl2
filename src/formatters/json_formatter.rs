use crate::record::Record;

pub fn format_diff(diff: Vec<Record>) -> String {
    serde_json::to_string(&diff).unwrap()
}
