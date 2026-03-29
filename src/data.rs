use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Component {
    pub c_type: char,
    pub name: String,
    pub nodes: [u8; 2],
    pub value: f64,
}
