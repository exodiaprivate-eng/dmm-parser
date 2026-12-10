//! Hand-corrected: IDA-derived polymorphic parser for `ItemUseInfo.pabgb`.
//!
//! ItemUseInfo entries have a polymorphic `item_use_info_data` payload
//! dispatched on a u8 discriminator. There are 23 known concrete
//! `pa::ItemUseData_*` variants (case 0..=22 in `sub_141E43400`); 19 of
//! them appear in vanilla itemuseinfo.pabgb (5, 11, 21, 22 have 0 entries).
//!
//! Schema strategy:
//!   - All variants share a `BaseUseData` prefix (`sub_141E44520`):
//!     22 fixed bytes + a `CArray<{u32 + u8 + LocalizableString}>`.
//!   - 18 of the 23 add 0..12 bytes of fixed/CString-bearing fields after
//!     the base. These are fully decoded into named fields.
//!   - Disc 2 (RandomBox) is partially typed: the surrounding flag/
//!     lookup fields are field-addressable and the inner `sub_141D03AA0`
//!     polymorphic blob is sized by `extra_size - 4` (4 bytes reserved
//!     for the trailing final_lookup) and rides as opaque
//!     `inner_data_bytes`.
//!   - Disc 13 (CustomizeCharacter) is fully typed: dye_lookup +
//!     CArray<u16> color_data + CArray<u16> texture_data.
//!   - Disc 14 (PlaySequencerOnly) is fully typed via
//!     `SequencerStageChartDescPartial` (sub_141D8C6D0). All 26 wire
//!     fields are field-level addressable. See
//!     `binary::sequencer_stage_chart_desc` for the wrapper and the
//!     full extracted wire layout.
//!
//! The pabgh sister file is consulted to know each entry's total size on
//! disk, which is the only way to bound the variant payload reliably for
//! the complex variants without implementing every recursive sub-reader.
//!
//! IDA function map (v1.0.4.x, current Win exe):
//!   0  Skill                    sub_141E44BB0  base + sub_1410FEBE0 + u32
//!   1  ExpandInventorySlot      sub_141E44F00  base + sub_141103F00 + u16
//!   2  RandomBox                sub_141E45240  base + bool + opt(u32-hash) + bool + opt(sub_141D03AA0) + u32-hash  [DEEP]
//!   3  SummonGimmickWithCatch   sub_141E45680  base + u32 + CString + CString + u32 + u32
//!   4  ConvertCharacter         sub_141E45B70  base + u8
//!   5  ItemDye                  sub_141E45C10  base + u32 + u8                   (0 entries in vanilla)
//!   6  SubLevelUp               sub_141E45CD0  base + sub_141103770
//!   7  FeedVehicle              sub_141E44BB0  same as Skill
//!   8  DestroyOnly              sub_141E44520  base only
//!   9  SealToEquip              sub_141E44520  base only
//!   10 TeleportRevivePoint      sub_141E463C0  base + u32 + u32                  (sub_14FDCEC60 thunk)
//!   11 Projectile               sub_141E458F0  base + u32 + u32                   (0 entries in vanilla)
//!   12 ExpandFarmSlot           sub_141E45B70  same as ConvertCharacter
//!   13 CustomizeCharacter       sub_141E466D0  base + sub_1410FF340 + 2*CArray<u16-hash + u8>  [DEEP]
//!   14 PlaySequencerOnly        sub_141E45ED0  base + sub_141D8C6D0 — 4 nested polymorphic CArrays  [DEEPEST]
//!   15 RegisterReserveSlot      sub_141E46C70  base + sub_141102C40 + u8
//!   16 OpenUI                   sub_141E46E20  base + u8 + CString
//!   17 Inspect                  sub_141E46EA0  base only
//!   18 InventoryBuff            sub_141E46EA0  base only
//!   19 SendEventToDockingGimmick sub_141E44520 base only
//!   20 UseSealed                sub_141E44520  base only
//!   21 UnSealFromEquip          sub_141E44520  base only                          (0 entries in vanilla)
//!   22 SpecialMode              sub_141E44FB0  base + u32                         (0 entries in vanilla)
//!
//! All "u32-hash" reads emit a u32 from stream that the game runtime resolves
//! into a u16 via dictionary lookup; for round-trip we keep the u32 file
//! representation.
//!
//! DO NOT REGENERATE. This file is hand-written; bulk_process.py guards
//! it via the "Hand-corrected" header marker on line 1.

use crate::binary::*;
#[allow(unused_imports)]
use crate::binary::variants::sequencer_stage_chart_desc::SequencerStageChartDescPartial;
use crate::json_traits::{ToJsonValue, WriteJsonValue, get_field as json_get_field};
use crate::py_binary_struct;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde_json::{Map, Value};
use std::io::{self, Write};

// ─────────────────────────────────────────────────────────────────────────────
// Shared base (sub_141E44520)
// ─────────────────────────────────────────────────────────────────────────────

py_binary_struct! {
    pub struct BaseUseDataElem {
        // 2.07.00: a ConditionInfo key no more, an INLINE condition (same name; the oracle cannot see
        // it). On 2.06 it held keys like 1000132; 2.07 writes the condition itself.
        pub key_lookup: crate::binary::optional_game_condition::InlineCondition,
        pub flag: u8,
        // game v16: the `label` LocalizableString was REMOVED, 22 -> 9 wire bytes.
        // Byte-decisive on a disc-0 record with count==1: the element+payload run
        // is 34 B on v15 and 21 B on v16, and the trailing 12 B (the SkillPayload)
        // are byte-identical in both — so the element itself went 22 -> 9, i.e.
        // exactly the 13-byte empty LocalizableString disappeared while
        // key_lookup(4) + flag(1) + tail_lookup(4) survived.
        // ⚠ MOD CONTRACT: `label` no longer exists; a mod addressing it will skip.
        pub tail_lookup: u32,
    }
}

py_binary_struct! {
    pub struct BaseUseData {
        pub flag_a: u8,
        pub flag_b: u8,
        pub flag_c: u8,
        pub flag_d: u8,
        pub group_lookup_a: u32,
        pub group_lookup_b: u32,
        pub flag_e: u8,
        pub flag_f: u8,
        pub group_id: u32,
        pub elements: CArray<BaseUseDataElem>,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Per-variant payload structs (after the base prefix)
// ─────────────────────────────────────────────────────────────────────────────

py_binary_struct! {
    pub struct SkillPayload {
        pub skill_lookup: u32,
        pub level: u32,
    }
}

py_binary_struct! {
    pub struct ExpandInventorySlotPayload {
        pub slot_count_lookup: u16,
        pub extra: u16,
    }
}

py_binary_struct! {
    pub struct SummonGimmickWithCatchPayload<'a> {
        pub gimmick_lookup: u32,
        pub catch_name: CString<'a>,
        pub spawn_tag: CString<'a>,
        pub flags_a: u32,
        pub flags_b: u32,
    }
}

py_binary_struct! {
    pub struct ConvertCharacterPayload {
        pub flag: u8,
    }
}

py_binary_struct! {
    pub struct ItemDyePayload {
        pub dye_lookup: u32,
        pub flag: u8,
    }
}

py_binary_struct! {
    pub struct SubLevelUpPayload {
        pub level_lookup: u32,
    }
}

py_binary_struct! {
    pub struct TeleportRevivePointPayload {
        pub point_id_a: u32,
        pub point_id_b: u32,
    }
}

py_binary_struct! {
    pub struct ProjectilePayload {
        pub projectile_a: u32,
        pub projectile_b: u32,
    }
}

py_binary_struct! {
    pub struct RegisterReserveSlotPayload {
        pub slot_lookup: u32,
        pub flag: u8,
    }
}

py_binary_struct! {
    pub struct OpenUIPayload<'a> {
        pub flag: u8,
        pub ui_name: CString<'a>,
    }
}

py_binary_struct! {
    pub struct SpecialModePayload {
        pub mode_lookup: u32,
    }
}

// RandomBox (variant 2) — sub_141E45240.
// Wire after BaseUseData: u8 flag_a + (if flag_a) u32 lookup_a
// (sub_141100370 → qword_145F113C8) + u8 outer_present + (if
// outer_present) sub_141D03AA0 (= u8 inner_present + sub_141600210
// DropTargetData) + u32 final_lookup (read_u32_lookup_DA30 →
// qword_145F0DA30). Note RandomBox has BOTH the outer presence flag
// AND the inner sub_141D03AA0 presence — two distinct bytes —
// whereas DropSetInfo._list calls sub_141D03AA0 directly so it only
// has the single inner presence. The inner DropTarget is fully
// field-addressable via `crate::binary::variants::drop_target`.
#[derive(Debug)]
pub struct RandomBoxPayload {
    pub lookup_a: Option<u32>,
    /// Outer wrapper around the OptionalDropTarget. `None` when the
    /// outer presence flag is 0; otherwise carries the inner
    /// `OptionalDropTarget` (which itself may be empty when its inner
    /// presence is 0).
    pub inner: Option<crate::binary::variants::drop_target::OptionalDropTarget>,
    pub final_lookup: u32,
}

impl RandomBoxPayload {
    pub fn read_with_size(data: &[u8], offset: &mut usize, extra_size: usize) -> io::Result<Self> {
        let _ = extra_size; // typed reader is byte-perfect; size is informational
        let flag_a = u8::read_from(data, offset)?;
        let lookup_a = if flag_a != 0 { Some(u32::read_from(data, offset)?) } else { None };
        let outer = u8::read_from(data, offset)?;
        let inner = if outer != 0 {
            Some(crate::binary::variants::drop_target::OptionalDropTarget::read_from(data, offset)?)
        } else {
            None
        };
        let final_lookup = u32::read_from(data, offset)?;
        Ok(Self { lookup_a, inner, final_lookup })
    }

    pub fn write_to(&self, w: &mut dyn Write) -> io::Result<()> {
        (self.lookup_a.is_some() as u8).write_to(w)?;
        if let Some(v) = self.lookup_a { v.write_to(w)?; }
        (self.inner.is_some() as u8).write_to(w)?;
        if let Some(ref i) = self.inner { i.write_to(w)?; }
        self.final_lookup.write_to(w)?;
        Ok(())
    }

    pub fn to_json_dict(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("lookup_a".to_string(), match self.lookup_a {
            Some(v) => v.to_json_value(),
            None => Value::Null,
        });
        m.insert("inner".to_string(), match &self.inner {
            Some(i) => i.to_json_value(),
            None => Value::Null,
        });
        m.insert("final_lookup".to_string(), self.final_lookup.to_json_value());
        m
    }

    pub fn write_from_json_dict(w: &mut Vec<u8>, obj: &Map<String, Value>) -> io::Result<()> {
        let lookup_a = obj.get("lookup_a").unwrap_or(&Value::Null);
        if lookup_a.is_null() {
            w.push(0);
        } else {
            w.push(1);
            <u32 as WriteJsonValue>::write_from_json(w, lookup_a)?;
        }
        let inner = obj.get("inner").unwrap_or(&Value::Null);
        if inner.is_null() {
            w.push(0);
        } else {
            w.push(1);
            <crate::binary::variants::drop_target::OptionalDropTarget as WriteJsonValue>::write_from_json(
                w, inner,
            )?;
        }
        <u32 as WriteJsonValue>::write_from_json(w, json_get_field(obj, "final_lookup")?)?;
        Ok(())
    }
}

// CustomizeCharacter (variant 13) — sub_141E466D0.
// Wire: BaseUseData + u32 dye_lookup (sub_1410FF340 → qword_145F0DA08
// character_info ref) + CArray<u16> color_data_list (each element is
// 2 wire bytes read as two sequential u8s, stored as u16) + CArray<u16>
// texture_data_list (same shape).
py_binary_struct! {
    pub struct CustomizeCharacterPayload {
        pub dye_lookup: u32,
        pub color_data_list: CArray<u16>,
        pub texture_data_list: CArray<u16>,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Top-level variant enum
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum ItemUseDataVariant<'a> {
    Skill { base: BaseUseData, payload: SkillPayload },
    ExpandInventorySlot { base: BaseUseData, payload: ExpandInventorySlotPayload },
    RandomBox { base: BaseUseData, payload: RandomBoxPayload },
    SummonGimmickWithCatch { base: BaseUseData, payload: SummonGimmickWithCatchPayload<'a> },
    ConvertCharacter { base: BaseUseData, payload: ConvertCharacterPayload },
    ItemDye { base: BaseUseData, payload: ItemDyePayload },
    SubLevelUp { base: BaseUseData, payload: SubLevelUpPayload },
    FeedVehicle { base: BaseUseData, payload: SkillPayload },
    DestroyOnly { base: BaseUseData },
    SealToEquip { base: BaseUseData },
    TeleportRevivePoint { base: BaseUseData, payload: TeleportRevivePointPayload },
    Projectile { base: BaseUseData, payload: ProjectilePayload },
    ExpandFarmSlot { base: BaseUseData, payload: ConvertCharacterPayload },
    CustomizeCharacter { base: BaseUseData, payload: CustomizeCharacterPayload },
    PlaySequencerOnly { base: BaseUseData, payload: SequencerStageChartDescPartial<'a> },
    RegisterReserveSlot { base: BaseUseData, payload: RegisterReserveSlotPayload },
    OpenUI { base: BaseUseData, payload: OpenUIPayload<'a> },
    Inspect { base: BaseUseData },
    InventoryBuff { base: BaseUseData },
    SendEventToDockingGimmick { base: BaseUseData },
    UseSealed { base: BaseUseData },
    UnSealFromEquip { base: BaseUseData },
    SpecialMode { base: BaseUseData, payload: SpecialModePayload },
}

impl<'a> ItemUseDataVariant<'a> {
    pub fn discriminator(&self) -> u8 {
        match self {
            Self::Skill { .. } => 0,
            Self::ExpandInventorySlot { .. } => 1,
            Self::RandomBox { .. } => 2,
            Self::SummonGimmickWithCatch { .. } => 3,
            Self::ConvertCharacter { .. } => 4,
            Self::ItemDye { .. } => 5,
            Self::SubLevelUp { .. } => 6,
            Self::FeedVehicle { .. } => 7,
            Self::DestroyOnly { .. } => 8,
            Self::SealToEquip { .. } => 9,
            Self::TeleportRevivePoint { .. } => 10,
            Self::Projectile { .. } => 11,
            Self::ExpandFarmSlot { .. } => 12,
            Self::CustomizeCharacter { .. } => 13,
            Self::PlaySequencerOnly { .. } => 14,
            Self::RegisterReserveSlot { .. } => 15,
            Self::OpenUI { .. } => 16,
            Self::Inspect { .. } => 17,
            Self::InventoryBuff { .. } => 18,
            Self::SendEventToDockingGimmick { .. } => 19,
            Self::UseSealed { .. } => 20,
            Self::UnSealFromEquip { .. } => 21,
            Self::SpecialMode { .. } => 22,
        }
    }

    pub fn read_with_size(
        data: &'a [u8],
        offset: &mut usize,
        disc: u8,
        payload_size: usize,
    ) -> io::Result<Self> {
        let payload_end = *offset + payload_size;
        let base = BaseUseData::read_from(data, offset)?;
        let extra_size = payload_end.saturating_sub(*offset);

        let result = match disc {
            0 => Self::Skill { base, payload: SkillPayload::read_from(data, offset)? },
            1 => Self::ExpandInventorySlot {
                base,
                payload: ExpandInventorySlotPayload::read_from(data, offset)?,
            },
            2 => Self::RandomBox {
                base,
                payload: RandomBoxPayload::read_with_size(data, offset, extra_size)?,
            },
            3 => Self::SummonGimmickWithCatch {
                base,
                payload: SummonGimmickWithCatchPayload::read_from(data, offset)?,
            },
            4 => Self::ConvertCharacter {
                base,
                payload: ConvertCharacterPayload::read_from(data, offset)?,
            },
            5 => Self::ItemDye { base, payload: ItemDyePayload::read_from(data, offset)? },
            6 => Self::SubLevelUp { base, payload: SubLevelUpPayload::read_from(data, offset)? },
            7 => Self::FeedVehicle { base, payload: SkillPayload::read_from(data, offset)? },
            8 => Self::DestroyOnly { base },
            9 => Self::SealToEquip { base },
            10 => Self::TeleportRevivePoint {
                base,
                payload: TeleportRevivePointPayload::read_from(data, offset)?,
            },
            11 => Self::Projectile { base, payload: ProjectilePayload::read_from(data, offset)? },
            12 => Self::ExpandFarmSlot {
                base,
                payload: ConvertCharacterPayload::read_from(data, offset)?,
            },
            13 => Self::CustomizeCharacter {
                base,
                payload: CustomizeCharacterPayload::read_from(data, offset)?,
            },
            14 => Self::PlaySequencerOnly {
                base,
                payload: SequencerStageChartDescPartial::read_with_size(data, offset, extra_size)?,
            },
            15 => Self::RegisterReserveSlot {
                base,
                payload: RegisterReserveSlotPayload::read_from(data, offset)?,
            },
            16 => Self::OpenUI { base, payload: OpenUIPayload::read_from(data, offset)? },
            17 => Self::Inspect { base },
            18 => Self::InventoryBuff { base },
            19 => Self::SendEventToDockingGimmick { base },
            20 => Self::UseSealed { base },
            21 => {
                // sub_141E44520 base-only per IDA. 0 vanilla entries, so the
                // path is dead in practice; if a mod ever writes a variant 21
                // record with trailing bytes, our cursor/end assertion in the
                // outer roundtrip test surfaces it.
                if extra_size != 0 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData,
                        format!("UnSealFromEquip: expected base only, got {} extra bytes", extra_size)));
                }
                Self::UnSealFromEquip { base }
            },
            22 => Self::SpecialMode {
                base,
                payload: SpecialModePayload::read_from(data, offset)?,
            },
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unknown ItemUseData discriminator: {}", disc),
                ));
            }
        };
        Ok(result)
    }

    pub fn write_to(&self, w: &mut dyn Write) -> io::Result<()> {
        match self {
            Self::Skill { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::ExpandInventorySlot { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::RandomBox { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::SummonGimmickWithCatch { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::ConvertCharacter { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::ItemDye { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::SubLevelUp { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::FeedVehicle { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::DestroyOnly { base } => base.write_to(w),
            Self::SealToEquip { base } => base.write_to(w),
            Self::TeleportRevivePoint { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::Projectile { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::ExpandFarmSlot { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::CustomizeCharacter { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::PlaySequencerOnly { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::RegisterReserveSlot { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::OpenUI { base, payload } => { base.write_to(w)?; payload.write_to(w) }
            Self::Inspect { base } => base.write_to(w),
            Self::InventoryBuff { base } => base.write_to(w),
            Self::SendEventToDockingGimmick { base } => base.write_to(w),
            Self::UseSealed { base } => base.write_to(w),
            Self::UnSealFromEquip { base } => base.write_to(w),
            Self::SpecialMode { base, payload } => { base.write_to(w)?; payload.write_to(w) }
        }
    }

    /// JSON shape:
    ///   { "kind": "<VariantName>", "discriminator": 0..22,
    ///     "base": <BaseUseData dict>,
    ///     "payload": <typed payload dict>  // null for base-only variants;
    ///                                       // {"_b64": "..."} for the 4 deep
    ///                                       // variants (RandomBox / Customize-
    ///                                       // Character / PlaySequencerOnly /
    ///                                       // UnSealFromEquip)
    ///   }
    /// All typed payload sub-fields are addressable (the macro generates the
    /// dict shape). Deep variants ride as base64; clone-between-entries
    /// stays byte-perfect.
    pub fn to_json_dict(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("discriminator".to_string(), Value::from(self.discriminator()));
        let (kind, base, payload): (&str, &BaseUseData, Value) = match self {
            Self::Skill { base, payload } => ("Skill", base, Value::Object(payload.to_json_dict())),
            Self::ExpandInventorySlot { base, payload } => ("ExpandInventorySlot", base, Value::Object(payload.to_json_dict())),
            Self::RandomBox { base, payload } => ("RandomBox", base, Value::Object(payload.to_json_dict())),
            Self::SummonGimmickWithCatch { base, payload } => ("SummonGimmickWithCatch", base, Value::Object(payload.to_json_dict())),
            Self::ConvertCharacter { base, payload } => ("ConvertCharacter", base, Value::Object(payload.to_json_dict())),
            Self::ItemDye { base, payload } => ("ItemDye", base, Value::Object(payload.to_json_dict())),
            Self::SubLevelUp { base, payload } => ("SubLevelUp", base, Value::Object(payload.to_json_dict())),
            Self::FeedVehicle { base, payload } => ("FeedVehicle", base, Value::Object(payload.to_json_dict())),
            Self::DestroyOnly { base } => ("DestroyOnly", base, Value::Null),
            Self::SealToEquip { base } => ("SealToEquip", base, Value::Null),
            Self::TeleportRevivePoint { base, payload } => ("TeleportRevivePoint", base, Value::Object(payload.to_json_dict())),
            Self::Projectile { base, payload } => ("Projectile", base, Value::Object(payload.to_json_dict())),
            Self::ExpandFarmSlot { base, payload } => ("ExpandFarmSlot", base, Value::Object(payload.to_json_dict())),
            Self::CustomizeCharacter { base, payload } => ("CustomizeCharacter", base, Value::Object(payload.to_json_dict())),
            Self::PlaySequencerOnly { base, payload } => ("PlaySequencerOnly", base, payload.to_json_value()),
            Self::RegisterReserveSlot { base, payload } => ("RegisterReserveSlot", base, Value::Object(payload.to_json_dict())),
            Self::OpenUI { base, payload } => ("OpenUI", base, Value::Object(payload.to_json_dict())),
            Self::Inspect { base } => ("Inspect", base, Value::Null),
            Self::InventoryBuff { base } => ("InventoryBuff", base, Value::Null),
            Self::SendEventToDockingGimmick { base } => ("SendEventToDockingGimmick", base, Value::Null),
            Self::UseSealed { base } => ("UseSealed", base, Value::Null),
            Self::UnSealFromEquip { base } => ("UnSealFromEquip", base, Value::Null),
            Self::SpecialMode { base, payload } => ("SpecialMode", base, Value::Object(payload.to_json_dict())),
        };
        m.insert("kind".to_string(), Value::String(kind.to_string()));
        m.insert("base".to_string(), Value::Object(base.to_json_dict()));
        m.insert("payload".to_string(), payload);
        m
    }

    /// Write the variant's bytes from a JSON dict (as produced by
    /// `to_json_dict`). The discriminator byte is NOT emitted here —
    /// `ItemUseInfo::write_from_json_dict` writes it before calling us.
    pub fn write_from_json_dict(w: &mut Vec<u8>, obj: &Map<String, Value>) -> io::Result<u8> {
        let disc = json_get_field(obj, "discriminator")?
            .as_u64()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData,
                "ItemUseDataVariant.discriminator: expected u8 number"))?;
        if disc > 22 {
            return Err(io::Error::new(io::ErrorKind::InvalidData,
                format!("ItemUseDataVariant.discriminator out of range: {}", disc)));
        }
        let disc = disc as u8;
        let base_obj = json_get_field(obj, "base")?
            .as_object()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData,
                "ItemUseDataVariant.base: expected object"))?;
        BaseUseData::write_from_json_dict(w, base_obj)?;
        let payload = json_get_field(obj, "payload")?;
        match disc {
            0 => SkillPayload::write_from_json_dict(w, payload_obj(payload, "Skill")?)?,
            1 => ExpandInventorySlotPayload::write_from_json_dict(w, payload_obj(payload, "ExpandInventorySlot")?)?,
            2 => RandomBoxPayload::write_from_json_dict(w, payload_obj(payload, "RandomBox")?)?,
            3 => SummonGimmickWithCatchPayload::write_from_json_dict(w, payload_obj(payload, "SummonGimmickWithCatch")?)?,
            4 => ConvertCharacterPayload::write_from_json_dict(w, payload_obj(payload, "ConvertCharacter")?)?,
            5 => ItemDyePayload::write_from_json_dict(w, payload_obj(payload, "ItemDye")?)?,
            6 => SubLevelUpPayload::write_from_json_dict(w, payload_obj(payload, "SubLevelUp")?)?,
            7 => SkillPayload::write_from_json_dict(w, payload_obj(payload, "FeedVehicle")?)?,
            8 | 9 => {} // base only
            10 => TeleportRevivePointPayload::write_from_json_dict(w, payload_obj(payload, "TeleportRevivePoint")?)?,
            11 => ProjectilePayload::write_from_json_dict(w, payload_obj(payload, "Projectile")?)?,
            12 => ConvertCharacterPayload::write_from_json_dict(w, payload_obj(payload, "ExpandFarmSlot")?)?,
            13 => CustomizeCharacterPayload::write_from_json_dict(w, payload_obj(payload, "CustomizeCharacter")?)?,
            14 => SequencerStageChartDescPartial::write_from_json(w, payload)?,
            15 => RegisterReserveSlotPayload::write_from_json_dict(w, payload_obj(payload, "RegisterReserveSlot")?)?,
            16 => OpenUIPayload::write_from_json_dict(w, payload_obj(payload, "OpenUI")?)?,
            17..=20 => {} // base only
            21 => {} // base only — payload should be null on JSON in
            //         and no extra bytes emitted on JSON out.
            22 => SpecialModePayload::write_from_json_dict(w, payload_obj(payload, "SpecialMode")?)?,
            _ => unreachable!("disc {} bounds-checked above", disc),
        }
        Ok(disc)
    }
}

fn payload_obj<'v>(v: &'v Value, kind: &str) -> io::Result<&'v Map<String, Value>> {
    v.as_object().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData,
        format!("ItemUseDataVariant::{}: payload must be an object", kind)))
}

// ─────────────────────────────────────────────────────────────────────────────
// ItemUseInfo top-level
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct ItemUseInfo<'a> {
    pub key: u32,
    pub string_key: CString<'a>,
    pub is_blocked: u8,
    /// ItemUseData polymorphic discriminator (0..=22).
    pub disc: u8,
    /// Fully-typed shared base (sub_141E44520): flags + group lookups +
    /// CArray<BaseUseDataElem>. Field-addressable for V3 modding.
    pub base: BaseUseData,
    /// Per-variant payload AFTER the base, carried opaque (entry-bounded).
    /// 1.11's variant layouts drifted heavily from the v1.0.4.x doc map and
    /// several are deep/nested (disc 14/15) or variable, so rather than risk a
    /// wrong typed decode (which silently drops bytes), the variant extra rides
    /// verbatim → every record round-trips byte-exact while the moddable base
    /// stays typed. Per-disc residual map (to promote these to typed fields
    /// later): dmm_probes/PARSER_RE_FINDINGS_1.11.md.
    pub variant_tail: &'a [u8],
}

impl<'a> ItemUseInfo<'a> {
    pub fn read_with_size(
        data: &'a [u8],
        offset: &mut usize,
        entry_size: usize,
    ) -> io::Result<Self> {
        let start = *offset;
        // 2.04.00: string_key is read before key (Mac reader sub_102065E60).
        let string_key = CString::read_from(data, offset)?;
        let key = u32::read_from(data, offset)?;
        let is_blocked = u8::read_from(data, offset)?;
        let disc = u8::read_from(data, offset)?;
        let base = BaseUseData::read_from(data, offset)?;
        let entry_end = start + entry_size;
        if *offset > entry_end || entry_end > data.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("ItemUseInfo: disc {} base over-read ({}/{} bytes)",
                    disc, *offset - start, entry_size),
            ));
        }
        let variant_tail = &data[*offset..entry_end];
        *offset = entry_end;
        Ok(ItemUseInfo { key, string_key, is_blocked, disc, base, variant_tail })
    }

    pub fn read_tracked_with_size(
        data: &'a [u8],
        offset: &mut usize,
        entry_size: usize,
        path: &mut String,
        ranges: &mut Vec<FieldRange>,
    ) -> io::Result<Self> {
        let start = *offset;
        let string_key = track_read_field::<CString<'a>>(data, offset, path, ranges, "string_key", "CString")?;
        let key = track_read_field::<u32>(data, offset, path, ranges, "key", "u32")?;
        let is_blocked = track_read_field::<u8>(data, offset, path, ranges, "is_blocked", "u8")?;
        let disc = track_read_field::<u8>(data, offset, path, ranges, "disc", "u8")?;
        let base = track_read_with(offset, path, ranges, "base", "BaseUseData", |o| {
            BaseUseData::read_from(data, o)
        })?;
        let entry_end = start + entry_size;
        if *offset > entry_end || entry_end > data.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("ItemUseInfo: disc {} base over-read ({}/{} bytes)",
                    disc, *offset - start, entry_size),
            ));
        }
        let variant_tail = &data[*offset..entry_end];
        *offset = entry_end;
        Ok(ItemUseInfo { key, string_key, is_blocked, disc, base, variant_tail })
    }

    pub fn write_to(&self, w: &mut dyn Write) -> io::Result<()> {
        self.string_key.write_to(w)?;
        self.key.write_to(w)?;
        self.is_blocked.write_to(w)?;
        self.disc.write_to(w)?;
        self.base.write_to(w)?;
        w.write_all(self.variant_tail)
    }

    pub fn to_json_dict(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("key".to_string(), self.key.to_json_value());
        m.insert("string_key".to_string(), self.string_key.to_json_value());
        m.insert("is_blocked".to_string(), self.is_blocked.to_json_value());
        m.insert("discriminator".to_string(), Value::from(self.disc));
        m.insert("base".to_string(), Value::Object(self.base.to_json_dict()));
        m.insert("_variant_tail_b64".to_string(), Value::String(B64.encode(self.variant_tail)));
        m
    }

    pub fn write_from_json_dict(w: &mut Vec<u8>, obj: &Map<String, Value>) -> io::Result<()> {
        <CString as WriteJsonValue>::write_from_json(w, json_get_field(obj, "string_key")?)?;
        <u32 as WriteJsonValue>::write_from_json(w, json_get_field(obj, "key")?)?;
        <u8 as WriteJsonValue>::write_from_json(w, json_get_field(obj, "is_blocked")?)?;
        let disc = json_get_field(obj, "discriminator")?.as_u64()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData,
                "ItemUseInfo.discriminator: expected number"))? as u8;
        w.push(disc);
        let base_obj = json_get_field(obj, "base")?.as_object()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData,
                "ItemUseInfo.base: expected object"))?;
        BaseUseData::write_from_json_dict(w, base_obj)?;
        let b64 = json_get_field(obj, "_variant_tail_b64")?.as_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData,
                "ItemUseInfo._variant_tail_b64: expected string"))?;
        let bytes = B64.decode(b64).map_err(|e| io::Error::new(
            io::ErrorKind::InvalidData, format!("ItemUseInfo variant_tail b64: {}", e)))?;
        w.extend_from_slice(&bytes);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pabgb_path() -> std::path::PathBuf { crate::testenv::resolve("itemuseinfo.pabgb") }
fn parse_pabgh(pabgh: &[u8]) -> Vec<(u32, usize)> {
        let count = u32::from_le_bytes(pabgh[..4].try_into().unwrap()) as usize;
        let mut entries = Vec::with_capacity(count.min(1 << 20));
        for i in 0..count {
            let pos = 4 + i * 8;
            let key = u32::from_le_bytes(pabgh[pos..pos + 4].try_into().unwrap());
            let off = u32::from_le_bytes(pabgh[pos + 4..pos + 8].try_into().unwrap()) as usize;
            entries.push((key, off));
        }
        entries.sort_by_key(|e| e.1);
        entries
    }

    #[test]
    fn roundtrip() {
        let Ok(data) = std::fs::read(pabgb_path()) else {
            eprintln!("SKIP: fixture not found");
            return;
        };
        let Ok(pabgh) = std::fs::read(pabgb_path().with_extension("pabgh")) else {
            eprintln!("SKIP: pabgh not found");
            return;
        };

        let entries = parse_pabgh(&pabgh);
        let mut items = Vec::with_capacity(entries.len());
        for i in 0..entries.len() {
            let off = entries[i].1;
            let next_off = if i + 1 < entries.len() {
                entries[i + 1].1
            } else {
                data.len()
            };
            let entry_size = next_off - off;
            let mut cursor = off;
            let item = ItemUseInfo::read_with_size(&data, &mut cursor, entry_size)
                .unwrap_or_else(|e| {
                    panic!(
                        "parse failed at entry {} (key=0x{:x}, offset 0x{:x}, size {}): {}",
                        i, entries[i].0, off, entry_size, e
                    )
                });
            assert_eq!(
                cursor,
                off + entry_size,
                "entry {} (disc {}) under/over-consumed: read {} bytes, expected {}",
                i, item.disc, cursor - off, entry_size
            );
            items.push(item);
        }

        let mut out = Vec::with_capacity(data.len());
        for item in &items {
            item.write_to(&mut out).unwrap();
        }
        assert_eq!(out.len(), data.len(), "itemuseinfo roundtrip size mismatch");
        assert_eq!(out, data, "itemuseinfo roundtrip bytes mismatch");
    }

    #[test]
    fn json_roundtrip() {
        let Ok(data) = std::fs::read(pabgb_path()) else {
            eprintln!("SKIP: fixture not found");
            return;
        };
        let Ok(pabgh) = std::fs::read(pabgb_path().with_extension("pabgh")) else {
            eprintln!("SKIP: pabgh not found");
            return;
        };

        let entries = parse_pabgh(&pabgh);
        for i in 0..entries.len() {
            let off = entries[i].1;
            let next_off = if i + 1 < entries.len() { entries[i + 1].1 } else { data.len() };
            let entry_size = next_off - off;
            let mut cursor = off;
            let item = ItemUseInfo::read_with_size(&data, &mut cursor, entry_size).unwrap();
            let dict = item.to_json_dict();
            let mut from_typed = Vec::new();
            item.write_to(&mut from_typed).unwrap();
            let mut from_json = Vec::new();
            ItemUseInfo::write_from_json_dict(&mut from_json, &dict)
                .unwrap_or_else(|e| panic!(
                    "entry {} key=0x{:x} disc={}: write_from_json_dict: {}",
                    i, entries[i].0, item.disc, e
                ));
            assert_eq!(
                from_json, from_typed,
                "entry {} key=0x{:x} disc={}: JSON round-trip diverges from typed write",
                i, entries[i].0, item.disc
            );
        }
    }
}
