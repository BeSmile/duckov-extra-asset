use serde::{Deserialize, Serialize};
use crate::entity::{Color, LootConfig, UnityReference, Vector2};
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestRelation {

    #[serde(rename = "m_Name")]
    pub name: String,

    #[serde(rename = "_serializedGraph")]
    pub serialized_graph: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphYaml{
    #[serde(rename = "MonoBehaviour")]
    pub graph: QuestRelation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode{
    #[serde(rename = "questID")]
    pub quest_id: Option<i32>,

    #[serde(rename(serialize = "name", deserialize = "_name"))]
    pub name: String,

    #[serde(rename(serialize = "color", deserialize = "_color"))]
    pub color: Option<Color>,

    #[serde(rename(serialize = "tag", deserialize = "_tag"))]
    pub tag: Option<String>,

    #[serde(rename(serialize = "position", deserialize = "_position"))]
    pub position: Vector2,

    #[serde(rename(serialize = "comment", deserialize = "_comment"))]
    pub comment: String,

    #[serde(rename = "$type")]
    pub node_type: String,

    #[serde(rename = "$id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeReference {
    #[serde(rename = "$ref")]
    pub ref_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphConnection{
    #[serde(rename(serialize = "sourceNode", deserialize = "_sourceNode"))]
    pub source_node: NodeReference,

    #[serde(rename(serialize = "targetNode", deserialize = "_targetNode"))]
    pub target_node: NodeReference,

    #[serde(rename = "$type")]
    pub connection_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestGraph {
    #[serde(rename = "type")]
    pub _type: String,
    nodes: Vec<GraphNode>,
    connections: Vec<GraphConnection>,
}


impl GraphYaml{
    pub fn decode(&self) -> Result<QuestGraph>{
        let graph = serde_json::from_str::<QuestGraph>(&self.graph.serialized_graph)?;
        Ok(graph)
    }
}