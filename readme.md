# 逃离鸭科夫资源提取工具

一个基于 Rust 的工具，用于提取 Duckov 游戏的物品资源数据。

## 快速开始

### 环境配置

在项目根目录创建 `.env` 文件，配置游戏资源路径：

```env
PROJECT_PATH=/path/to/your/game/resources
```

### 运行命令

```bash
cargo run build
```

## 功能特性

- 📦 解析物品配置，转换为 JSON 格式
- 🖼️ 自动提取物品图标（PNG 格式）
- 🌐 支持多语言文本提取（英文、简中、繁中、日文）
- ⚠️ 输出错误物品 ID 及原因

## 输出目录结构

```
assets/
├── items.json          # 物品数据（JSON 格式）
├── images/             # 物品图标（每次运行自动清空）
│   ├── item_001.png
│   └── ...
└── language/           # 多语言文本
    ├── en/
    ├── zh-CN/
    ├── zh-TW/
    └── ja/
```

## 输出数据格式

每个物品对象包含以下字段：

```json
{
  "id": 1,
  "name": "ItemName",
  "displayName": "Item_DisplayName",
  "description": "Item_Description",
  "maxStackCount": 1,
  "icon": "icon_name.png",
  "priceEach": "100"
}
```

---

## 游戏资源文件说明

### 核心资源文件

| 文件 | 路径 | 说明 |
|------|------|------|
| **ItemAssetsCollection.asset** | `Resources/ItemAssetsCollection.asset` | 所有物品的完整配置（ID、名称、品质、标签、价格等） |
| **Items.txt** | `Resources/{language}/Items.txt` | 物品本地化文本（CSV 格式） |
| **GameplayDataSettings.asset** | `Resources/GameplayDataSettings.asset` | 物品标签定义（头盔、防甲、背包等） |

> 所有路径相对于 `${PROJECT_PATH}/ExportedProject/Assets/`

### 物品数据示例

`ItemAssetsCollection.asset` 使用 YAML 1.1 格式：

```yaml
- typeID: 0
  prefab: {fileID: 114647635971447899, guid: f9760d0c91b54994691bae0b63a80b77, type: 2}
  metaData:
    id: 0
    quality: 999
    tags:
      - {fileID: 11400000, guid: 00d63d3b3e4231a4783c14c67b0aa13d, type: 2}
      - {fileID: 11400000, guid: 8914ad8127fd8ed4d9f7f2ac5aeb75f5, type: 2}
    name: Character
    displayName: Item_Character
    description: Item_Character_Desc
    maxStackCount: 1
    defaultStackCount: 1
    icon: {fileID: 21300000, guid: a9c474f36ecf1d04fa22df9c84a8c460, type: 2}
    displayQuality: 0
    priceEach: 0
    caliber:
```

### 图标提取流程

物品的 `icon` 字段包含 GUID 引用，提取步骤如下：

1. 从 `icon` 字段获取 `guid`（如：`a9c474f36ecf1d04fa22df9c84a8c460`）
2. 在项目中搜索该 GUID 对应的 `.asset` 文件
3. 解析 YAML，获取 `Sprite.m_Name` 属性值
4. 在 `Assets/Texture2D/` 目录查找 `{m_Name}.png` 文件

---

## 物品掉落系统（扩展）

### 关键字段

| 字段 | 说明 |
|------|------|
| `lootBoxPrefab` | 掉落的战利品箱 Prefab 引用 |
| `itemsToGenerate` | 物品生成配置列表 |
| `itemTypeID` | 对应 ItemAssetsCollection 中的物品 ID |
| `tags` | 通过标签筛选物品 |
| `qualities` | 品质等级分布（1-6 级） |
| `chance` | 掉落概率（0-1） |
| `durability` | 耐久度范围 |

### 相关文件

| 文件模式 | 说明 |
|----------|------|
| `EnemyPreset_*.asset` | 敌人预设（包含掉落信息） |
| `DummyEnemyCharacterRandomPresetLv*.asset` | 随机敌人预设 |
| `DestroyOnLootBox.asset` | LootBox 销毁配置 |
| `DontDropOnDeadInSlot.asset` | 死亡不掉落标签 |

> 💡 提取掉落数据时，重点处理 `MonoBehaviour/` 目录下的 `EnemyPreset_*.asset` 和 `DummyEnemyCharacterRandomPresetLv*.asset` 文件。