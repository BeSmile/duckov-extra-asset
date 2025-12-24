mod entity;
mod format;

use anyhow::{Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use image::ImageReader;
use walkdir::WalkDir;
use log::info;
use crate::entity::common::UnityReference;
use crate::entity::loot::{LootConfig, LootYaml};
use crate::entity::tag::Tag;
use crate::format::convert_with_quality;
use crate::entity::game_assets::{Buff, BuffMonoBehaviour, BuffMonoBehaviourYaml, BuffPrefabYaml, GameAssetYaml, GameAssets};
use crate::entity::prefab::PrefabUnityYaml;
use crate::entity::quest::GraphYaml;

#[derive(Debug, Deserialize)]
struct ItemAssetsCollection {
    #[serde(rename = "MonoBehaviour")]
    mono_behaviour: MonoBehaviourData,
}

#[derive(Debug, Deserialize)]
struct MonoBehaviourData {
    #[serde(rename = "entries")]
    entries: Vec<ItemEntry>,
}

#[derive(Debug, Deserialize)]
struct ItemEntry {
    #[serde(rename = "typeID")]
    #[allow(dead_code)]
    type_id: i32,
    prefab: UnityReference,
    #[serde(rename = "metaData")]
    meta_data: ItemMetaData,
}

#[derive(Debug, Deserialize)]
struct ItemMetaData {
    id: i32,
    quality: i16,
    name: String,
    #[serde(rename = "displayName")]
    display_name: String,
    description: String,
    #[serde(rename = "maxStackCount")]
    max_stack_count: i32,
    icon: IconRef,
    #[serde(rename = "priceEach")]
    price_each: i32,
    tags: Vec<Tag>
}

#[derive(Debug, Deserialize)]
struct IconRef {
    guid: Option<String>,
}

#[derive(Debug, Serialize)]
struct OutputItem {
    id: i32,
    name: String,
    quality: i16,
    prefab: UnityReference,
    #[serde(rename = "displayName")]
    display_name: String,
    description: String,
    #[serde(rename = "maxStackCount")]
    max_stack_count: i32,
    icon: String,
    #[serde(rename = "priceEach")]
    price_each: String,
    tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct SpriteAsset {
    #[serde(rename = "Sprite")]
    sprite: Sprite,
}

#[derive(Debug, Deserialize)]
struct Sprite{
    #[serde(rename = "m_Name")]
    m_name: String,
}

struct AssetExtractor {
    project_path: PathBuf,
    target_path: PathBuf,
    guid_to_file: HashMap<String, String>,
    // 掉落路径
    loot_pool_guids: HashMap<String, String>,
    quest_relation: Option<PathBuf>,
}

impl AssetExtractor {
    fn new(project_path: PathBuf, target_path: PathBuf) -> Self {
        Self {
            project_path,
            target_path,
            guid_to_file: HashMap::new(),
            loot_pool_guids: HashMap::new(),
            quest_relation: None,
        }
    }

    fn build_guid_index(&mut self) -> Result<()> {
        println!("Building GUID index from .meta files...");
        let meta_regex = Regex::new(r"guid:\s*([a-f0-9]{32})\n")?;
        let enemy_loot_regex = Regex::new(r"EnemyPreset_[0-9a-zA-z_]+\.asset")?;
        let quest_relation = Regex::new(r"QuestRelation\.asset")?;

        for entry in WalkDir::new(&self.project_path)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("meta") {

                // if path.display().to_string().contains("MonoBehaviour") {
                //     println!("Building .meta file {}, include{}", path.display(),  path.extension().and_then(|s| s.to_str()) == Some("meta"));
                // }

                if let Ok(content) = fs::read_to_string(path) {
                    if let Some(captures) = meta_regex.captures(&content) {
                        let guid = captures[1].to_string();
                        if let Some(original_path) = path.to_str() {
                            // Remove .meta extension to get original file
                            let original_file = original_path.trim_end_matches(".meta");
                            if enemy_loot_regex.is_match(original_path) {
                                self.loot_pool_guids
                                    .insert(guid.clone(), original_file.to_string());
                            }
                            if quest_relation.is_match(original_path) {
                                self.quest_relation = Some(PathBuf::from(original_file.to_string()));
                            }

                            self.guid_to_file
                                .insert(guid, original_file.to_string());
                        }
                    }
                }
            }
            // if let (Some("asset"),  Some(original_path) ) = ( path.extension().and_then(|s| s.to_str()), path.to_str()){
            //
            // }
        }

        println!("Indexed {} GUIDs", self.guid_to_file.len());
        let index_file = &self.target_path.join("guid.json");
        let json_string = serde_json::to_string(&self.guid_to_file).unwrap();
        fs::write(index_file, json_string)?;
        Ok(())
    }

    fn find_path_by_guid(&self, guid: &str) -> Result<PathBuf> {
        let Some(file_path) = self.guid_to_file.get(guid) else {
            return Err(anyhow::anyhow!("GUID not found: {}", guid));  // 或者 return Err(...), panic!(), continue, break 等
        };


        let path = PathBuf::from(file_path);

        // 文件不存在直接返回
        if !path.exists() {
            return Err(anyhow::anyhow!("File not found: {}", guid));
        };

        Ok(path)
    }

    // 获取guid对应的png路径
    fn find_icon_by_guid(&self, guid: &str) -> Result<Option<PathBuf>> {
        // 通过之前遍历的meta获取文件路径
        let Some(file_path) = self.guid_to_file.get(guid) else {
            return Err(anyhow::anyhow!("GUID not found: {}", guid));  // 或者 return Err(...), panic!(), continue, break 等
        };

        let path = self.find_path_by_guid(guid)?;

        let content = fs::read_to_string(path)?;

        let assets: SpriteAsset = serde_yaml::from_str(&content).context("Failed to parse ItemAssetsCollection.asset as YAML")?;


        let texture_dir = self
            .project_path
            .join("ExportedProject/Assets/Texture2D");

        let icon_full_path = texture_dir.join(format!("{}.png", assets.sprite.m_name));

        // println!("find_icon_by_guid:: {}", &icon_full_path.to_string_lossy());

        let icon_path = PathBuf::from(icon_full_path);

        if !icon_path.exists() {
            return Err(anyhow::anyhow!("Png File not found: {}", icon_path.to_string_lossy()));
        }

        Ok(Some(icon_path))
    }

    fn extra_quest_relation(&self) -> Result<()> {
        let path = self.quest_relation.clone().unwrap();
        println!("QuestRelation: {}", path.display());
        let content = fs::read_to_string(path)?;
        let graph_yaml = serde_yaml::from_str::<GraphYaml>(&content)?;
        let graph = graph_yaml.decode()?;
        let output = serde_json::to_string(&graph)?;
        let output_path = self.target_path.join("quest.json");

        fs::write(output_path, output)?;

        Ok(())
    }
    
    fn extract_items(&mut self) -> Result<()> {
        println!("Extracting items from ItemAssetsCollection.asset...");

        let asset_path = self
            .project_path
            .join("ExportedProject/Assets/Resources/ItemAssetsCollection.asset");

        if !asset_path.exists() {
            anyhow::bail!("ItemAssetsCollection.asset not found at {:?}", asset_path);
        }

        let content = fs::read_to_string(&asset_path)
            .context("Failed to read ItemAssetsCollection.asset")?;

        // Parse YAML
        let collection: ItemAssetsCollection = serde_yaml::from_str(&content)
            .context("Failed to parse ItemAssetsCollection.asset as YAML")?;

        let mut output_items = Vec::new();
        let mut errors = Vec::new();

        // Clear and recreate images directory
        let images_dir = self.target_path.join("images");
        if images_dir.exists() {
            fs::remove_dir_all(&images_dir)
                .context("Failed to clear images directory")?;
            println!("✓ Cleared images directory");
        }
        fs::create_dir_all(&images_dir)?;

        for item in collection.mono_behaviour.entries {
            let meta = item.meta_data;
            // println!("Extracting item from {} to {:?}", meta.id, &meta.icon);
            let guid = &meta.icon.guid.unwrap_or_default();

            // e2041ab0422c40348b7246fcedf8fc30 是一张十字的占位图
            if guid.eq("e2041ab0422c40348b7246fcedf8fc30") {
                continue;
            }

            // Find and copy icon
            let icon_name = if let Ok(Some(icon_path)) = self.find_icon_by_guid(guid) {
                if let Some(file_name) = icon_path.file_name() {
                    
                    let webp_name = format!("{}.{}", file_name.to_string_lossy().trim_end_matches(".png"), "webp");
                    // println!("Extracting icon {}, sourch: {}", &file_name.to_string_lossy(), &icon_path.to_string_lossy());
                    let dest_path = images_dir.join(webp_name.clone());


                    // 这里开关输出images
                    // webp_name
                    // 图片的icon地址
                    match convert_with_quality(&icon_path.to_string_lossy(), &dest_path.to_string_lossy(), 75.0) {
                        Ok(_) => webp_name,
                        Err(e) => {
                            println!("Failed to copy icon {}: {}", &icon_path.to_string_lossy(), e);
                            errors.push(format!(
                                "Item ID {}: Failed to copy icon: {}",
                                meta.id, e
                            ));
                            format!("missing_{}.png", guid)
                        }
                    }
                } else {
                    errors.push(format!("Item ID {}: Invalid icon file name", meta.id));
                    format!("missing_{}.png", guid)
                }
            } else {
                errors.push(format!(
                    "Item ID {}: Icon not found for GUID {}",
                    meta.id, guid
                ));
                format!("missing_{}.png", guid)
            };

            // 处理tags标签
            let tags: Vec<String>= meta.tags.iter().flat_map(|e| {
                let path = self.find_path_by_guid(&e.guid).ok()?;
                // println!("Tags for {}: {:?}", e.guid, path);
                let mono = e.into_mono_behaviour(&path).ok()?;
                // 获取路径Path进行content
                Some(mono.m_name.clone())
            }).collect();
            // 处理prefab的问题

            if let Some(file_name) =self.guid_to_file.get(&item.prefab.guid){
                println!("prefab_name: {}, Id: {}", file_name, meta.id);
                let prefab_path = PathBuf::from(file_name);
                let prefab = PrefabUnityYaml::from_str(prefab_path, &icon_name, &tags)?;
                let prefab_dir = self.target_path.join("prefabs");
                fs::create_dir_all(&prefab_dir)?;
                let file_prefab = prefab_dir.join(format!("{}.prefab", meta.id));
                fs::write(file_prefab, serde_json::to_string(&prefab)?)?;
            }

            output_items.push(OutputItem {
                id: meta.id,
                quality: meta.quality,
                name: meta.name,
                display_name: meta.display_name,
                description: meta.description,
                max_stack_count: meta.max_stack_count,
                icon: icon_name,
                price_each: meta.price_each.to_string(),
                tags,
                prefab: item.prefab
            });
        }

        // Write JSON output
        let json_path = self.target_path.join("items.json");
        let json_content = serde_json::to_string_pretty(&output_items)?;
        fs::write(&json_path, json_content)?;
        println!("✓ Extracted {} items to {:?}", output_items.len(), json_path);

        // Write errors to file
        if !errors.is_empty() {
            let errors_path = self.target_path.join("errors.txt");
            fs::write(&errors_path, errors.join("\n"))?;
            println!(
                "⚠ {} errors occurred, saved to {:?}",
                errors.len(),
                errors_path
            );
        }

        Ok(())
    }

    // 解析掉落池
    fn extract_loot(&self) -> Result<()> {
        let mut loot_pools: HashMap<String, LootConfig> = HashMap::new();
        for (guid, path_str) in &self.loot_pool_guids {
            let path = PathBuf::from(path_str);
            let content = fs::read_to_string(path)?;
            let content = serde_yaml::from_str::<LootYaml>(&content)?;
            // println!("读取掉落池文件{:#?}", content.loog_config.m_name);
            loot_pools.insert(guid.clone(), content.loog_config);
        }
        let output_path = self.target_path.join("loot.json");
        let json_content = serde_json::to_string_pretty(&loot_pools)?;
        fs::write(output_path, json_content)?;

        Ok(())
    }

    fn extract_game_assets(&self) -> Result<()> {
        let game_asset_path = self.project_path.join("ExportedProject/Assets/Resources/GameplayDataSettings.asset");
println!("game_asset_path: {:?}", game_asset_path);
        let content = fs::read_to_string(game_asset_path)?;

        let asset_yaml = serde_yaml::from_str::<GameAssetYaml>(&content)?;

        print!("总buff数量: {}", asset_yaml.mono_behaviour.buffs.all_buffers.len());
        let mut count = 0;
        let mut game_assets= GameAssets::default();
        // 处理all buffers
        for buffer in asset_yaml.mono_behaviour.buffs.all_buffers.iter() {
            // println!("buffer: {:?}", self.guid_to_file.get(&buffer.guid));
            if let Some(file_path) = self.guid_to_file.get(&buffer.guid) { 
                let buff_content = fs::read_to_string(file_path)?;

                // 清理 Unity 特定标签
                let cleaned = buff_content
                    .lines()
                    .filter(|line| !line.trim().starts_with("%"))  // 移除 YAML 指令
                    .map(|line| {
                        // 移除 Unity 类型标签如 "!u!114 &1234567890"
                        if line.contains("!u!") {
                            if let Some(pos) = line.find("!u!") {
                                &line[..pos]
                            } else {
                                line
                            }
                        } else {
                            line
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");

                for doc_str in cleaned.split("---").filter(|s| !s.trim().is_empty()) {
                    if let Ok(doc) = serde_yaml::from_str::<BuffMonoBehaviourYaml>(doc_str) {
                        // println!("doc {:#?}", doc.mono_behaviour.id);
                        count += 1;
                        game_assets.buffs.push(Buff{
                            guid: buffer.guid.to_string(),
                            raw: doc.mono_behaviour,
                        })
                    }
                }
            }
        }

        let assets_out = serde_json::to_string(&game_assets)?;
        let output_path = self.target_path.join("game_assets.json");
        fs::write(output_path, assets_out)?;
        println!("成功数量： {}", count);

        Ok(())
    }

    fn extract_languages(&self) -> Result<()> {
        println!("Extracting language files...");

        let languages = vec![
            "chinesesimplified",
            "chinesetraditional",
            "japanese",
            "english"
        ];

        let cp_files = vec![
            "Items",
            "Tags",
            "Characters",
            "Buffs",
        ];

        let lang_parent_dir = self.target_path.join("language");
        fs::create_dir_all(&lang_parent_dir)?;

        let mut extracted_count = 0;

        for lang in languages {
            let lang_dir = lang_parent_dir.join(lang);
            fs::create_dir_all(&lang_dir)?;

            for file in &cp_files {
                let source_path = self
                    .project_path
                    .join(format!("ExportedProject/Assets/Resources/{}/{}.txt", lang, file));

                if source_path.exists() {
                    let dest_path = lang_dir.join(format!("{}.txt", file));
                    fs::copy(&source_path, &dest_path)
                        .with_context(|| format!("Failed to copy {} language file", lang))?;
                    extracted_count += 1;
                    println!("  ✓ Copied {} language file", lang);
                } else {
                    println!("  ⚠ {} language file not found", lang);
                }
            }

        }

        println!("✓ Extracted {} language files", extracted_count);
        Ok(())
    }

    fn run(&mut self) -> Result<()> {
        println!("=== Duckov Asset Extractor ===\n");

        // Create target directory
        fs::create_dir_all(&self.target_path)
            .context("Failed to create target directory")?;

        // Build GUID index
        self.build_guid_index()?;

        println!("xxxx");
        self.extract_game_assets().map_err(|e| {
            println!("extract_game_assets: {:?}", e);
            e
        })?;

        // Extract items
        self.extract_items()?;

        self.extra_quest_relation()?;

        self.extract_loot().map_err(|e| {
            println!("loop error: {:#?}", e);
            e
        })?;

        // Extract language files
        self.extract_languages()?;

        println!("\n=== Extraction Complete ===");
        if let Ok(la) = self.find_path_by_guid("c8852dc85ea187a48847a1652f0ae88c") {
            println!("la: {}", la.to_string_lossy())
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    // Load .env file
    dotenv::dotenv().ok();

    let project_path = std::env::var("PROJECT_PATH")
        .context("PROJECT_PATH not found in .env file")?;

    let target_path = std::env::var("TARGET_PATH")
        .unwrap_or_else(|_| "./assets".to_string());

    let mut extractor = AssetExtractor::new(
        PathBuf::from(project_path),
        PathBuf::from(target_path),
    );



    extractor.run()
}