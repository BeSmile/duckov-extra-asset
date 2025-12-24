use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::entity::common::{FileID, FileStringID, UnityReference};


#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct ConstantCollection {
    pub entries: Vec<Constant>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constant {
    pub key: String,
    #[serde(rename = "dataType")]
    pub data_type: i32,
    pub data: Value, // 或者根据data_type解析为具体类型
    pub display: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BaseItemMonoBehaviour {
    // #[serde(rename = "m_Name")]
    // pub m_name: Option<String>,

    #[serde(rename = "typeID")]
    pub type_id: i32,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename(serialize = "icon", deserialize = "Icons"))]
    icon: Option<String>,
    #[serde(rename = "maxStackCount")]
    pub max_stack_count: i32,
    pub value: i32,
    pub quality: i32,
    // // pub display_quality: i32,
    pub weight: f32,
    #[serde(rename(serialize = "tags", deserialize = "Tags"))]
    pub tags: Option<Vec<String>>,
    // // pub tags: TagList,
    // // pub agent_utilities: AgentUtilities,
    // // pub item_graphic: FileID,
    // // pub stats: FileID,
    // // pub slots: FileID,
    // // pub modifiers: FileID,
    // // pub variables: VariableCollection,
    pub constants: ConstantCollection,
    // pub inventory: FileID,
    // pub effects: Vec<Effect>,
    // pub usage_utilities: FileID,
    // pub sound_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotItem {
    pub key: String,
    // pub display: i32,
    #[serde(rename = "slotIcon")]
    pub slot_icon: FileID,
    // #[serde(rename = "requireTags")]
    // pub require_tags: Vec<UnityReference>,
    // #[serde(rename = "excludeTags")]
    // pub exclude_tags: Vec<UnityReference>,
    
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyItem {
    pub key: String,
    pub display: i8,
    #[serde(rename = "baseValue")]
    pub base_value: Option<f64>,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemSlotsMonoBehaviour {
    // #[serde(rename = "m_Name")]
    // pub name: Option<String>,
    // #[serde(rename = "m_Enabled")]
    // pub m_enabled: i8,
    // #[serde(rename = "adsAimMarker")]
    // pub ads: UnityReference,
    // #[serde(rename = "muzzleFxPfb")]
    // pub muzzle: UnityReference,
    // pub slots: FileStringID,
    // pub master: FileID,
    pub list: Vec<SlotItem>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemAttributeMonoBehaviour {
    // #[serde(rename = "m_Name")]
    // pub name: Option<String>,
    // pub master: FileID,
    pub list: Vec<PropertyItem>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum PrefabEnum{
    BaseItemMonoBehaviour(BaseItemMonoBehaviour),
    ItemSlotsMonoBehaviour(ItemSlotsMonoBehaviour),
    ItemAttributeMonoBehaviour(ItemAttributeMonoBehaviour),
}

#[derive(Debug, Serialize)]
pub struct PrefabUnityYaml{
    base: Option<BaseItemMonoBehaviour>,
    slots: Option<ItemSlotsMonoBehaviour>,
    attributes: Option<ItemAttributeMonoBehaviour>,
}

impl PrefabUnityYaml {
    pub fn new() -> Self {
        Self{
            base: None,
            slots: None,
            attributes: None,
        }
    }

    fn parse_content(&mut self, content: &str, icon: &str, tags: &[String]) {
        if content.trim().is_empty() {
            return;
        }
        if let Ok(prefab) = serde_yaml::from_str::<PrefabEnum>(content) {
            match prefab {
                PrefabEnum::BaseItemMonoBehaviour(mut base_item) => {
                    base_item.icon = Some(icon.to_string());
                    base_item.tags = Some(tags.to_vec());
                    self.base = Some(base_item);
                }
                PrefabEnum::ItemSlotsMonoBehaviour(item_slots) => {
                    if !item_slots.list.is_empty() {
                        self.slots = Some(item_slots);
                    }
                }
                PrefabEnum::ItemAttributeMonoBehaviour(item_attr) => {
                    if !item_attr.list.is_empty() {
                        self.attributes = Some(item_attr);
                    }
                }
            }
        }
    }

    pub fn from_str(file_path: PathBuf, icon: &String, tags: &Vec<String>) -> anyhow::Result<Self> {
        let mut yaml = PrefabUnityYaml::new();
        let mut content = String::new();

        let file = File::open(file_path)?;

        let buffer = BufReader::new(file);

        for line in buffer.lines() {
            let line = line?;

            if line.starts_with("---") {
                yaml.parse_content(&content, icon, tags);
                content.clear();
            } else if line.starts_with(' ') {
                content.push_str(&line);
                content.push('\n');
            }
        }

        yaml.parse_content(&content, icon, tags);


        if yaml.base.is_none() {
            println!("Failed to parse prefab content: {}", icon);
        }
        Ok(yaml)
    }
}