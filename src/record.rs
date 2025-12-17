use serde::Serialize;

#[derive(Serialize, PartialEq)]
pub enum State {
    ADDED,
    REMOVED,
    CHANGED,
    UNCHANGED,
}

#[derive(Serialize)]
pub enum RecordValue {
    Primitive {
        old: Option<String>,
        new: Option<String>,
    },
    Nested(Vec<Record>),
}

#[derive(Serialize)]
pub struct Record {
    pub state: State,
    pub key: String,
    pub value: RecordValue,
}
