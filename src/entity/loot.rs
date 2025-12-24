use serde::{Deserialize, Serialize};
use crate::entity::common::{UnityReference, Vector2};

#[derive(Debug, Deserialize)]
pub struct LootYaml {
    #[serde(rename = "MonoBehaviour")]
    pub loog_config: LootConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LootConfig {
    #[serde(rename = "m_Name")]
    pub m_name: String,
    #[serde(rename = "nameKey")]
    pub name_key: String,
    pub health: i16,
    pub exp: i16,
    #[serde(rename = "characterModel")]
    pub character_model: UnityReference,

    #[serde(rename = "shootCanMove")]
    pub shoot_can_move: i32,

    #[serde(rename = "sightDistance")]
    pub sight_distance: f32,

    #[serde(rename = "sightAngle")]
    pub sight_angle: f32,

    #[serde(rename = "reactionTime")]
    pub reaction_time: f32,

    #[serde(rename = "nightReactionTimeFactor")]
    pub night_reaction_time_factor: f32,

    #[serde(rename = "shootDelay")]
    pub shoot_delay: f32,

    // #[serde(rename = "shootTimeRange")]
    // pub shoot_time_range: Vector2,
    //
    // #[serde(rename = "shootTimeSpaceRange")]
    // pub shoot_time_space_range: Vector2,
    //
    // #[serde(rename = "combatMoveTimeRange")]
    // pub combat_move_time_range: Vector2,

    #[serde(rename = "hearingAbility")]
    pub hearing_ability: f32,

    #[serde(rename = "patrolRange")]
    pub patrol_range: f32,

    #[serde(rename = "combatMoveRange")]
    pub combat_move_range: f32,

    #[serde(rename = "canDash")]
    pub can_dash: i32,

    // #[serde(rename = "dashCoolTimeRange")]
    // pub dash_cool_time_range: Vector2,

    #[serde(rename = "minTraceTargetChance")]
    pub min_trace_target_chance: f32,

    #[serde(rename = "maxTraceTargetChance")]
    pub max_trace_target_chance: f32,

    #[serde(rename = "forgetTime")]
    pub forget_time: f32,

    #[serde(rename = "defaultWeaponOut")]
    pub default_weapon_out: i32,

    #[serde(rename = "canTalk")]
    pub can_talk: i32,

    #[serde(rename = "patrolTurnSpeed")]
    pub patrol_turn_speed: f32,

    #[serde(rename = "combatTurnSpeed")]
    pub combat_turn_speed: f32,

    #[serde(rename = "wantItem")]
    pub want_item: i32,

    #[serde(rename = "moveSpeedFactor")]
    pub move_speed_factor: f32,

    #[serde(rename = "bulletSpeedMultiplier")]
    pub bullet_speed_multiplier: f32,

    #[serde(rename = "gunDistanceMultiplier")]
    pub gun_distance_multiplier: f32,

    #[serde(rename = "nightVisionAbility")]
    pub night_vision_ability: f32,

    #[serde(rename = "gunScatterMultiplier")]
    pub gun_scatter_multiplier: f32,

    #[serde(rename = "scatterMultiIfTargetRunning")]
    pub scatter_multi_if_target_running: f32,

    #[serde(rename = "scatterMultiIfOffScreen")]
    pub scatter_multi_if_off_screen: f32,

    #[serde(rename = "damageMultiplier")]
    pub damage_multiplier: f32,

    #[serde(rename = "gunCritRateGain")]
    pub gun_crit_rate_gain: f32,

    #[serde(rename = "aiCombatFactor")]
    pub ai_combat_factor: f32,

    #[serde(rename = "hasSkill")]
    pub has_skill: i32,

    #[serde(rename = "hasSkillChance")]
    pub has_skill_chance: f32,

    #[serde(rename = "skillSuccessChance")]
    pub skill_success_chance: f32,

    #[serde(rename = "itemSkillChance")]
    pub item_skill_chance: f32,

    #[serde(rename = "itemSkillCoolTime")]
    pub item_skill_cool_time: f32,

    // pub buffs: Vec<String>,

    // #[serde(rename = "buffResist")]
    // pub buff_resist: String,

    #[serde(rename = "elementFactor_Physics")]
    pub element_factor_physics: f32,

    #[serde(rename = "elementFactor_Fire")]
    pub element_factor_fire: f32,

    #[serde(rename = "elementFactor_Poison")]
    pub element_factor_poison: f32,

    #[serde(rename = "elementFactor_Electricity")]
    pub element_factor_electricity: f32,

    #[serde(rename = "elementFactor_Space")]
    pub element_factor_space: f32,

    #[serde(rename = "elementFactor_Ghost")]
    pub element_factor_ghost: f32,

    #[serde(rename = "itemsToGenerate")]
    pub items_to_generate: Vec<LootItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LootItem {
    pub comment: String,

    pub chance: f32,

    #[serde(rename = "randomCount")]
    pub random_count: Vector2,

    #[serde(rename = "controlDurability")]
    pub control_durability: i32,

    pub durability: Vector2,

    #[serde(rename = "durabilityIntegrity")]
    pub durability_integrity: Vector2,

    #[serde(rename = "randomFromPool")]
    pub random_from_pool: i32,
    

    #[serde(rename = "itemPool")]
    pub item_pool: WeightedPool<ItemPoolEntry>,

    // pub tags: WeightedPool<UnityReference>,

    // #[serde(rename = "addtionalRequireTags")]
    // pub additional_require_tags: Vec<UnityReference>,

    // #[serde(rename = "excludeTags")]
    // pub exclude_tags: Vec<UnityReference>,

    pub qualities: WeightedPool<i32>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightedPool<T> {
    pub entries: Vec<WeightedEntry<T>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightedEntry<T> {
    pub value: T,
    pub weight: f32,

    #[serde(default)]
    pub percent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemPoolEntry {
    #[serde(rename = "itemTypeID")]
    pub item_type_id: i32,
}
