use std::fs;
use std::path::PathBuf;
use serde::Deserialize;
use crate::entity::{MonoBehaviour, UnityYaml};

#[derive(Debug, Deserialize)]
pub struct Tag{
    #[serde(rename = "fileID")]
    #[allow(dead_code)]
    pub file_id: i32,
    pub guid: String,
}

impl Tag{
    pub fn into_mono_behaviour(&self, path: &PathBuf) -> anyhow::Result<MonoBehaviour> {
        let content = fs::read_to_string(path)?;
        let behaviour: UnityYaml = serde_yaml::from_str(&content)?;
        Ok(behaviour.mono_behaviour)
    }
}