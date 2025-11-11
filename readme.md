# readme.md
提取duckov的有效物品资源

## 获取项目所有资源路径
1. 通过`.env`文件获取游戏资源路径`PROJECT_PATH`

## 主要资源展示
1. ItemAssetsCollection.asset （最重要）
- 路径: `${PROJECT_PATH}/ExportedProject/Assets/Resources/ItemAssetsCollection.asset`
- 包含所有物品的完整配置数据
- 包含信息：物品ID、名称、描述、品质、标签、价格、最大堆叠数等
- 涵盖武器、防具、消耗品、弹药、食物等所有物品类型

2. Items.txt （多语言文本）
- 路径: `${PROJECT_PATH}/ExportedProject/Assets/Resources/{language}/Items.txt`
- 支持多语言（英文、简体中文、繁体中文、日文）
- CSV格式，包含物品的本地化名称和描述

3. GameplayDataSettings.asset
- 路径: `${PROJECT_PATH}/ExportedProject/Assets/Resources/GameplayDataSettings.asset`
- 包含物品标签定义（头盔、防甲、背包、子弹、诱饵等）
 
## 物品关联icon方式
`ItemAssetsCollection.asset`支持`%YAML 1.1`, 每个物品的`metaData`都有`icon`属性，包含了物品的图片信息，以下介绍了遍历方法

1. 复制guid（例如：84c67726536ea1a488611f32c1b6ceb6）
2. 在项目搜索该`guid`
3. 找到对应的`.asset`文件，通过`%YAML 1.1`获取属性`Sprite`里的`m_Name`
4. 在 `${PROJECT_PATH}/ExportedProject/Assets/Texture2D/` 目录查找同名的`${m_Name}`.png文件

## 代码主要功能实现

物品示例
```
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

根据以上提供的方法，当前目录实现一个基于rust的工具。

1. 物品信息转化为json数据格式。数据格式对象为
```
{
    id: number,
    name: string,
    displayName: string,
    description: string,
    maxStackCount: number,
    icon: string,// 图片的名字
    priceEach: string,
}
```
2. 数据目录为当前文件夹下的`assets`。
3. 每次启动清空`assets`下的`images`数据
4. 提取所有的多语言文本,保存至`assets/language`下
5. 提取有用的物品png图片，并输出错误的物品id以及原因.图片输出至`assets/images`

## 物品掉落相关

```
关键字段说明：

  - lootBoxPrefab - 掉落的战利品箱prefab引用
  - itemsToGenerate - 物品生成配置列表
  - itemTypeID - 对应ItemAssetsCollection中的物品ID
  - tags - 通过标签筛选物品
  - qualities - 品质等级分布（1-6级）
  - chance - 掉落概率（0-1）
  - durability - 耐久度范围

相关文件类型：

  1. EnemyPreset_*.asset - 敌人预设（包含掉落信息）
  2. DummyEnemyCharacterRandomPresetLv*.asset - 随机敌人预设
  3. DestroyOnLootBox.asset - LootBox销毁配置
  4. DontDropOnDeadInSlot.asset - 死亡不掉落标签

  如果需要提取掉落数据，应该重点处理MonoBehaviour目录下的EnemyPreset_*.asset和DummyEnemyCharacterRandomPresetLv*.asset文件。

```

```
GameplayDataSettings.asset - 资源管理设置
```