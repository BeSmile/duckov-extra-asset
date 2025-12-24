use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileID {
    pub fileID: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileStringID {
    pub fileID: String,
}

#[derive(Debug, Clone, Serialize, Default, Deserialize)]
pub struct UnityReference {
    #[serde(rename = "fileID")]
    pub file_id: i64,
    pub guid: String,
    #[serde(rename = "type")]
    pub ref_type: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vector2 {
    pub x: Option<f32>,
    pub y: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}