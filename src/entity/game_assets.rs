use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_yaml::Value;
use crate::entity::common::UnityReference;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameAssetYaml {
    #[serde(rename = "MonoBehaviour")]
    pub mono_behaviour: MonoBehaviour,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffYaml {
    #[serde(flatten)]
    buffs: HashMap<String, UnityReference>,

    #[serde(rename = "allBuffs")]
    pub all_buffers: Vec<UnityReference>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonoBehaviour{
    #[serde(rename = "buffs")]
    pub buffs: BuffYaml,
}


// The main MonoBehaviour struct
#[derive(Debug, Clone, Serialize, Default, Deserialize)]
#[serde(rename_all = "camelCase")] // Use camelCase for Rust fields to match YAML
pub struct BuffMonoBehaviour {
    // pub m_enabled: u8,
    // #[serde(rename = "m_EditorHideFlags")]
    // pub m_editor_hide_flags: u8,
    // #[serde(rename = "m_Name")]
    // pub m_name: String,
    // #[serde(rename = "m_EditorClassIdentifier")]
    // pub m_editor_class_identifier: Option<String>, // Can be empty/null
    pub id: u32,
    // #[serde(rename = "maxLayers")]
    // pub max_layers: u32,
    // #[serde(rename = "exclusiveTag")]
    // pub exclusive_tag: u32,
    // #[serde(rename = "exclusiveTagPriority")]
    // pub exclusive_tag_priority: u32,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub description: String,
    pub icon: UnityReference, // icon uses the same structure as m_Script
    #[serde(rename = "limitedLifeTime")]
    pub limited_life_time: Option<Value>,
    #[serde(rename = "totalLifeTime")]
    pub total_life_time: Option<Value>,
    // pub effects: Vec<Effect>,
    // pub hide: u8,
    #[serde(rename = "fromWeaponID")]
    pub from_weapon_id: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffMonoBehaviourYaml {
    #[serde(rename = "MonoBehaviour")]
    pub mono_behaviour: BuffMonoBehaviour,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffPrefabYaml{
    #[serde(flatten)]
    #[serde(rename = "MonoBehaviour")]
    pub mono_behaviour: Vec<Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Buff{
    pub guid: String,
    // #[serde(rename = "raw")]
    pub raw: BuffMonoBehaviour,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameAssets {
    pub buffs: Vec<Buff>,
}

