//! Tier 1 — fully typed (no _tail_b64).
//!
//! Reader: `sub_1410DA3D0` in CrimsonDesert.exe (Win build).
//! Inner readers (decoded for full Tier 1):
//!   - sub_141117AC0: CArray<FactionUiCardEntry>
//!   - sub_141117920: CArray<StealthOption>
//!   - sub_141128990: CArray<FactionEventData> (288-byte composite per
//!     element; built by sub_1410DD2A0 + sub_1410DD420 with sub_1410DD140
//!     nested for the FactionEventNestedData sub-struct)
//!   - 13 fixed slots of CArray<FactionEventData> at struct +88..296
//!     (loop `for i in 0..13` calling sub_141128990(a2+88+16*i))
//!
//! Wire reads, in order (canonical names from Mac Korean error strings
//! / `docs/449_TABLE_CATALOG.md` FactionInfo section, 19 fields + 2
//! catalog-unnamed sub-lookups for represent_faction_info):
//!   1. u32 key
//!   2. CString string_key
//!   3. u8 is_blocked
//!   4. CString memo
//!   5. u8 category_type
//!   6. u32 flag_component_name              (read_u32_lookup_DA30)
//!   7. u32 knowledge_info                   (sub_1411006D0)
//!   8. u32 contribution_sub_level_info      (inline → qword_145F0EF10)
//!   9. u32 contribution_worker_info         (inline → qword_145F0EF10)
//!  10. u32 trade_reward_dropset_info        (inline → qword_145F0DA08)
//!  11. u32 faction_relation_group_info      (inline → qword_145F0DA08)
//!  12. u32 faction_group_info               (sub_141100370)
//!  13. u16 represent_faction_info_lookup_a  (sub_141102410)
//!  14. u16 represent_faction_info_lookup_b  (sub_1411024C0)
//!  15. u32 represent_faction_info           (sub_141100860)
//!  16. u32 stage_icon_path                  (read_u32_lookup_DA30)
//!  17. CArray<FactionUiCardEntry> faction_ui_card_list (sub_141117AC0)
//!  18. CArray<StealthOption> stealth_option_list (sub_141117920)
//!  19. faction_event_data_list: 13 fixed CArray<FactionEventData> slots
//!      (sub_141128990 called 13× with mem offsets +88, +104, ... +280;
//!      each slot is independent, semantics likely event-type-keyed)
//!  20. u8 is_empty_misc                     (a2+296)
//!  21. u32 faction_color                    (a2+300, 4 raw wire bytes —
//!      probably packed RGBA)


// ─────────────────────────────────────────────────────────────────────────
// CANONICAL FIELD CATALOG — pa::FactionInfo
// ─────────────────────────────────────────────────────────────────────────
//
// Schema source: NattKh/CrimsonDesertModdingTools `pabgb_complete_schema.json`
// (canonical PA names extracted from Korean error strings in CrimsonDesert.exe).
//
// Total canonical fields:  19
// Decoded by dmm-parser:   19
// Missing in this struct:  0
//
// ✅ = present in this struct (round-trips via shape='v3.1')
// ⏳ = in canonical schema but not yet decoded by dmm-parser
//
// ✅ _factionEventDataList (direct_u32, stream=4)
// ✅ _stealthOptionList (reader_14B, stream=14)
// ✅ _factionColor (direct_u32, stream=4)
// ✅ _isEmptyMisc (direct_u8, stream=1)
// ✅ _contributionWorkerInfo (direct_u32, stream=4)
// ✅ _contributionSubLevelInfo (direct_u32, stream=4)
// ✅ _factionRelationGroupInfo (reader_2B, stream=2)
// ✅ _tradeRewardDropsetInfo (reader_4B, stream=4)
// ✅ _representFactionInfo (reader_4B, stream=4)
// ✅ _factionGroupInfo (reader_2B, stream=2)
// ✅ _factionUiCardList
// ✅ _stageIconPath (reader_4B, stream=4)
// ✅ _key
// ✅ _isBlocked (direct_u8, stream=1)
// ✅ _stringKey
// ✅ _categoryType (direct_u8, stream=1)
// ✅ _memo
// ✅ _knowledgeInfo (reader_4B, stream=4)
// ✅ _flagComponentName (reader_4B, stream=4)

use crate::binary::*;
use crate::py_binary_struct;

py_binary_struct! {
    pub struct FactionUiCardEntry {
        pub knowledge_info: u32,
        // 2.07.00: `_contentGroupImagePath` (oracle FactionUICardData idx 1), StringInfoKey.
        pub content_group_image_path: u32,
        pub list: CArray<u32>,
    }
}

py_binary_struct! {
    pub struct StealthOption<'a> {
        pub tag: CString<'a>,
        // FactionStealthOptionData `_playerCondition`: 2.06.00 INLINE (was a key). Name kept.
        pub condition_logic: crate::binary::optional_game_condition::InlineCondition,
        pub flag: u8,
    }
}

// Inner sub_1410DD140 — 32 mem bytes / 8 wire fields.
// Wire: u32 + u32 + u8 + u8 + u8 + u32 + u32 + CArray<u32> = 23 + 4N bytes.
py_binary_struct! {
    pub struct FactionEventNestedData {
        pub lookup_a: u32,
        pub lookup_b: u32,
        pub flag_a: u8,
        pub flag_b: u8,
        pub flag_c: u8,
        pub raw_a: u32,
        pub raw_b: u32,
        pub list_a: CArray<u32>,
    }
}

py_binary_struct! {
    /// 2.04.00 `DailyDeliveryItemPair` (Mac reader sub_101A46D1C): ItemKey + count.
    pub struct DailyDeliveryItemPair {
        pub item_info: u32,
        pub count: u64,
    }
}

// 2.04.00 `FactionEventData` element (Mac list reader sub_10209158C): an ExecuteCondition
// (sub_10205E098) followed by the event data itself (sub_10205E548). Rewritten with the game's
// names: the pre-2.04 layout was a width fit with generic names, and the event data changed.
// `nested` is `_blockData` (same shape as before).
py_binary_struct! {
    pub struct FactionEventData<'a> {
        // ExecuteCondition
        pub event_type: u8,
        // 2.06.00: a ConditionInfo key until 2.05, now INLINE. Name kept.
        pub player_condition: crate::binary::optional_game_condition::InlineCondition,
        pub quest_info: u32,
        pub stage_info: u32,
        pub mission_info: u32,
        pub condition_faction_node_info: u32,
        pub condition_faction_info: u32,
        pub game_variable_info: u32,
        pub close_stage_on_end_type: u8,
        pub sub_inner_complete: u8,
        // event data
        pub event_data_type: u8,
        pub faction_info: u32,
        pub faction_node_info: u32,
        pub leader_character_info: u32,
        pub target_faction_node_info: u32,
        pub target_faction_info: u32,
        pub faction_relation: u8,
        pub due_date_in_seconds: u32,
        pub relation_group_info: u16,
        pub conquered_node_info: u32,
        pub is_conquer_enable: u8,
        pub is_capital: u8,
        pub nested: FactionEventNestedData,
        pub is_block_enable: u8,
        pub daily_delivery_item_pair: DailyDeliveryItemPair,
        pub range_value: f32,
        pub spawn_rate: u64,
        pub target_quest_list: CArray<u32>,
        pub target_stage: u32,
        pub target_faction_list: CArray<u32>,
        pub apply_skill_data: u64,
        pub target_faction_node_list: CArray<u32>,
        pub target_region_list: CArray<u16>,
        pub target_position: [f32; 3],
        pub is_skill_enable: u8,
        pub is_revive_enable: u8,
        pub is_save_enable: u8,
        pub is_sub_inner_enable: u8,
        pub is_node_enable: u8,
        pub fire_arm_range_type: u32,
        pub target_faction_type: u8,
        pub level_name: u32,                  // StringInfoKey
        pub alias_name: u32,                  // StringInfoKey
        pub desc: LocalizableString<'a>,
        pub event_data_file_line_number: u32,
        pub event_data_file_name: CString<'a>,
    }
}

// 13 fixed slots of CArray<FactionEventData>. The reader (sub_1410DA3D0)
// loops `for (i = 0; i < 13; ++i) sub_141128990(a2 + 88 + 16*i)` —
// each slot is read independently. Semantic naming TBD when event-type
// enum is decoded; using slot_NN for now.
py_binary_struct! {
    pub struct FactionEventDataSlots<'a> {
        pub slot_00: CArray<FactionEventData<'a>>,
        pub slot_01: CArray<FactionEventData<'a>>,
        pub slot_02: CArray<FactionEventData<'a>>,
        pub slot_03: CArray<FactionEventData<'a>>,
        pub slot_04: CArray<FactionEventData<'a>>,
        pub slot_05: CArray<FactionEventData<'a>>,
        pub slot_06: CArray<FactionEventData<'a>>,
        pub slot_07: CArray<FactionEventData<'a>>,
        pub slot_08: CArray<FactionEventData<'a>>,
        pub slot_09: CArray<FactionEventData<'a>>,
        pub slot_10: CArray<FactionEventData<'a>>,
        pub slot_11: CArray<FactionEventData<'a>>,
        pub slot_12: CArray<FactionEventData<'a>>,
    }
}

py_binary_struct! {
    /// 2.04.00 `FactionDependencyConditionData` (Mac reader sub_10206991C).
    pub struct FactionDependencyData {
        // 2.06.00: `_dependencyCondition`, now INLINE (was a key). Name kept.
        pub dependency_condition_info: crate::binary::optional_game_condition::InlineCondition,
        pub parent_faction_info: u32,
        pub use_self_faction_flag: u8,
    }
}

py_binary_struct! {
    // 2.04.00 order (Mac reader sub_102069E30), with the game's names: the pre-2.04 middle of
    // this record (relation/group/"represent faction" lookups) did not line up with the game's
    // fields. New: fieldInfo, dependencyDataList.
    pub struct FactionInfo<'a> {
        pub string_key: CString<'a>,
        pub key: u32,
        pub is_blocked: u8,
        pub is_empty_misc: u8,
        pub category_type: u8,
        pub faction_group_info: u16,
        pub faction_relation_group_info: u16,
        pub field_info: u32,
        pub stage_icon_path: u32,             // StringInfoKey
        pub flag_component_name: u32,         // StringInfoKey
        pub knowledge_info: u32,
        pub trade_reward_dropset_info: u32,
        // 2.04.00: both contribution fields are a PAIR of keys (Mac readers sub_1020B28E0 /
        // sub_1020B2A84 read twice).
        pub contribution_sub_level_info: u32,
        pub contribution_sub_level_info_2: u32,
        pub faction_color: u32,
        pub contribution_worker_info: u32,
        pub contribution_worker_info_2: u32,
        pub memo: CString<'a>,
        pub faction_ui_card_list: CArray<FactionUiCardEntry>,
        pub stealth_option_list: CArray<StealthOption<'a>>,
        pub dependency_data_list: CArray<FactionDependencyData>,
        pub faction_event_data_list: FactionEventDataSlots<'a>,
    }
}

impl<'a> FactionInfo<'a> {
    pub fn read_with_size(data: &'a [u8], offset: &mut usize, entry_size: usize) -> std::io::Result<Self> {
        let start = *offset;
        let item = Self::read_from(data, offset)?;
        let consumed = *offset - start;
        if consumed != entry_size {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("FactionInfo: consumed {} bytes, expected {}", consumed, entry_size),
            ));
        }
        Ok(item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary::variant::{entry_ranges, load_pabgh_offsets};
    fn pabgb_path() -> std::path::PathBuf { crate::testenv::resolve("faction.pabgb") }
#[test]
    fn roundtrip() {
        let Ok(data) = std::fs::read(pabgb_path()) else { eprintln!("SKIP"); return; };
        let Some(entries) = load_pabgh_offsets(&pabgb_path().with_extension("pabgh").to_string_lossy()) else { eprintln!("SKIP"); return; };
        let ranges = entry_ranges(&entries, data.len());
        let mut items = Vec::new();
        for (i, (k, s, e)) in ranges.iter().enumerate() {
            let mut c = *s;
            let item = FactionInfo::read_from(&data, &mut c)
                .unwrap_or_else(|er| panic!("e{} k=0x{:x}: {}", i, k, er));
            assert_eq!(c, *e, "e{} k=0x{:x}: under/over-read {}/{}", i, k, c - s, e - s);
            items.push(item);
        }
        let mut out = Vec::with_capacity(data.len());
        for it in &items { it.write_to(&mut out).unwrap(); }
        assert_eq!(out, data, "faction roundtrip mismatch");
    }

    #[test]
    fn json_roundtrip() {
        let Ok(data) = std::fs::read(pabgb_path()) else { eprintln!("SKIP"); return; };
        let Some(entries) = load_pabgh_offsets(&pabgb_path().with_extension("pabgh").to_string_lossy()) else { eprintln!("SKIP"); return; };
        let ranges = entry_ranges(&entries, data.len());
        for (i, (key, start, end)) in ranges.iter().enumerate() {
            let mut cursor = *start;
            let item = FactionInfo::read_from(&data, &mut cursor).unwrap();
            assert_eq!(cursor, *end, "entry {} key=0x{:x}: under/over-read", i, key);
            let dict = item.to_json_dict();
            let mut from_typed = Vec::new();
            item.write_to(&mut from_typed).unwrap();
            let mut from_json = Vec::new();
            FactionInfo::write_from_json_dict(&mut from_json, &dict)
                .unwrap_or_else(|e| panic!("entry {} key=0x{:x}: write_from_json_dict: {}", i, key, e));
            assert_eq!(
                from_json, from_typed,
                "entry {} key=0x{:x}: JSON round-trip diverges from typed write", i, key
            );
        }
    }
}
