use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub enum MessageType {
    Stop,
    Save,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct Message {
    pub r#type: MessageType,
    pub payload: Option<HashMap<String, String>>,
}