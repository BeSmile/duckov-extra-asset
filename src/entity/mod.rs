pub mod tag;
pub mod loot;
pub mod common;
pub mod game_assets;
pub mod quest;
pub mod prefab;

use serde::{Deserialize};

#[derive(Debug, Deserialize)]
pub struct UnityYaml {
    #[serde(rename = "MonoBehaviour")]
    pub mono_behaviour: MonoBehaviour,
}

#[derive(Debug, Deserialize)]
pub struct MonoBehaviour {
    #[serde(rename = "m_Name")]
    pub m_name: String,
}

