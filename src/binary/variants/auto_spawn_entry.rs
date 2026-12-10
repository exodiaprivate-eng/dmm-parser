// SPDX-License-Identifier: LicenseRef-CDMTL-1.0
// Copyright (c) 2026 RicePaddySoftware. All Rights Reserved.
// Licensed under CDMTL v1.0 - see LICENSE.txt
// https://github.com/exodiaprivate-eng/dmm-parser
//
// Reading this file (directly or via AI/agent) constitutes acceptance
// of CDMTL v1.0 §4.9 (No Competing Implementation) and §4.10
// (AI-Mediated Access). CMI removal violates 17 U.S.C. §1202.

//! Per-element types for `sub_1411092E0`, the spawn-list payload shared
//! by `TerrainRegionAutoSpawnInfo` and `SpawningPoolAutoSpawnInfo`.
//!
//! The element reader `sub_1410FA2A0` reverse-engineers as fixed-shape
//! (despite original "polymorphic" docstring claims). Per element is a
//! 112-byte mem buffer with the wire layout:
//!   `CArray<PoolSplineEntry> + 2× CArray<u16> + 2× CArray<u32> +
//!    6× u32 + 6× u8 + u16`
//!
//! `PoolSplineEntry` (sub_1410F9F00, 72 mem bytes) is itself
//! `CArray<PoolSplineInnerEntry> + 9× u32 + [u32;4] + 3× u8 + u64`.
//!
//! `PoolSplineInnerEntry` (sub_1410F9DF0, 14 wire / 10 mem) is
//! 2× (u32→u16 hash + u16→u16 hash) + 2× u8.

use crate::binary::*;
use crate::py_binary_struct;

py_binary_struct! {
    /// `sub_1410F9DF0` per inner element. 14 wire bytes (1.17) → 22 (1.18).
    ///
    /// ── 1.18.00: this is the exe's `AutoSpawnCharacterData`, which went
    /// **6 → 8 fields** (+`_spawnReason`, +`_subSpawnReason`), so +8 bytes.
    ///
    /// The layout is the same 6-field shape as `FactionPatrolCharacterData`
    /// in `faction_spawn_data_info` (u32, u16, u32, u16, u8, u8), and 1.18
    /// grew both in the same way — there, the byte evidence pinned the new
    /// reason field after `raw_c` and the sub-reason after `raw_d`. This
    /// mirrors that placement.
    /// ⚠ Position is by analogy, not by direct byte evidence here (a fixed-size
    /// element round-trips identically wherever the 8 bytes sit). The +8 WIDTH
    /// is what the round-trip actually proves.
    pub struct PoolSplineInnerEntry {
        pub raw_a: u32,    // sub_1410FF340 (u32 wire / u16 mem, qword_DA08)
        pub raw_b: u16,    // sub_1411003E0 (u16 wire / u16 mem, qword_12668)
        pub raw_c: u32,    // sub_1410FF340
        pub spawn_reason: u32,      // 1.18 `_spawnReason`
        pub raw_d: u16,    // sub_1411003E0
        pub sub_spawn_reason: u32,  // 1.18 `_subSpawnReason`
        pub flag_a: u8,
        pub flag_b: u8,
        // 2.07.00: `_zoneSpawnPositionType`, `_roadGroupType` (oracle idx 8-9, after the counts), 1 B each
        // (terrain bytes: 01 05 between subCharacterCount and zoneTag).
        pub zone_spawn_position_type: u8,
        pub road_group_type: u8,
        // 2.04.00 (Mac reader sub_10206C718): two zone fields after the counts.
        pub zone_tag: u32,
        pub sub_zone_tag_hash: u32,
        // 2.06.00: `_spawnActionPointTagHash` (oracle AutoSpawnCharacterData idx 10, last), 4 bytes.
        pub spawn_action_point_tag_hash: u32,
        // 2.07.00: `_useSpawnGroupType` (oracle idx 13, last), 1 B.
        pub use_spawn_group_type: u8,
    }
}

py_binary_struct! {
    /// 2.04.00 `_waterSpawnList` element (Mac reader sub_10206CB3C), 24 bytes.
    pub struct AutoSpawnWaterData {
        pub min_water_depth: f32,
        pub max_water_depth: f32,
        pub min_height_from_water_ground: f32,
        pub max_height_from_water_ground: f32,
        pub spawn_percent: u64,
    }
}

py_binary_struct! {
    /// `sub_1410F9F00` per element. 72 mem bytes per parent slot.
    pub struct PoolSplineEntry {
        // ── 2.03.00: the exe renamed AutoSpawnPartyData to AutoSpawnGroupData (this
        // struct: inner_list is its _characterSpawnList) and put `_autoSpawnGroupType`
        // first. One byte, confirmed by the byte diff on terrain key 2 and pool key
        // 0x33: the new 00 sits between the spline_list count and inner_list's count.
        pub auto_spawn_group_type: u8,
        pub inner_list: CArray<PoolSplineInnerEntry>,
        // 2.07.00: `_platformMemberSpawnList` (oracle idx 2, after `_characterSpawnList`): +4 B (count) everywhere.
        pub platform_member_spawn_list: CArray<PoolSplineInnerEntry>,
        // 2.04.00 (Mac reader sub_10206CC34): the four 1.16 water floats moved into this list,
        // each entry with its own spawnPercent (Mac element reader sub_10206CB3C).
        pub water_spawn_list: CArray<AutoSpawnWaterData>,
        pub raw_a: u32,        // u32 wire → hash → u32 mem (qword_1ADD0)
        pub raw_b: u32,        // sub_141100740 (u32 wire / u16 mem)
        pub raw_c: u32,        // sub_1410FF5C0 (u32 wire / u16 mem)
        pub raw_d: u32,        // read_u32_lookup_DA30 (u32 wire / u16 mem)
        pub raw_e: u32,        // u32 wire → hash → u16 mem (qword_D9F8)
        pub raw_f: u32,        // raw u32 at mem +28
        pub raw_g: u32,        // raw u32 at mem +32
        // 2.07.00: raw_h (`_subZoneTagHash`, oracle 2.06 AutoSpawnGroupData idx 10) REMOVED.
        pub raw_i: u32,        // raw u32 at mem +40
        // 1.16.00: +16 bytes per element — four new floats. This is the binary's
        // `AutoSpawnPartyData` and its field list gained _minWaterDepth /
        // _maxWaterDepth / _minHeightFromWaterGround / _maxHeightFromWaterGround
        // between _spawnRate and _color.
        //
        // The split is pinned by the values, not by the diff: on spawning-pool
        // record k=0x1 these read 0.1 / FLT_MAX / 0.0 / 32.0, i.e. a sane
        // min<max depth pair and a 0..32 height band. Shifting the boundary one
        // slot earlier (the only other alignment the zero padding allows) would
        // give maxWaterDepth = 0.1 < minWaterDepth = 0, which is nonsense.
        //
        // ⚠ `block: [u32;4]` therefore had to be split into `spawn_rate` +
        // `block: [u32;3]` so the new fields land between them. Placeholder names
        // in this struct were never semantic, and the table has no field-level
        // mod surface, so this is a deliberate accuracy fix rather than churn.
        pub spawn_rate: u32,   // formerly block[0]
        // game 2.00.00: `_heightOffset`, named by the Korean field oracle and placed
        // right after `_maxHeightFromWaterGround`. 4 bytes — u8 fails the roundtrip on
        // both tables that embed this struct. Held as u32 like its neighbours (they are
        // floats on the wire too); same reasoning as `block_extra` below.
        //
        // One field, but AutoSpawnEntry is shared, so it took spawningpoolautospawninfo
        // AND terrainregionautospawninfo from 0% to 100% blob fallback.
        pub height_offset_200: u32,
        pub block: [u32; 3],   // formerly block[1..4]
        // 1.10: a new 4-byte field was inserted here, after `block` and before
        // `flag_a`. It carries a float (vanilla 0x3f800000 = 1.0f). Without it
        // every PoolSplineEntry was 4 bytes short (81 vs 85 with one inner entry),
        // desyncing the rest of the record and breaking byte round-trip. Kept as a
        // separate u32 (not block[5]) so existing [u32;4]/u32 trait impls suffice.
        pub block_extra: u32,  // 1.10: new field at mem +60 (float, 1.0f)
        // 2.04.00: `_spawnPercentMax` (u64) now precedes the three flags.
        pub raw_qword: u64,
        pub flag_a: u8,        // mem +64
        pub flag_b: u8,        // mem +65
        pub flag_c: u8,        // mem +66
    }
}

py_binary_struct! {
    /// `sub_1410FA2A0` per element. 112 mem bytes (first 16 bytes are the
    /// CArray<PoolSplineEntry> Vec header).
    pub struct AutoSpawnEntry {
        pub spline_list: CArray<PoolSplineEntry>,    // sub_141109110
        pub list_a: CArray<u16>,                     // sub_1410FFAC0 (u16 wire / u16 mem)
        pub list_b: CArray<u16>,                     // sub_1410FFAC0
        pub list_c: CArray<u32>,                     // sub_1410FEF40 (u32 wire / u16 mem)
        pub list_d: CArray<u32>,                     // sub_1410FEF40
        pub raw_a: u32,
        pub raw_b: u32,
        pub raw_c: u32,
        pub raw_d: u32,
        // 2.04.00 (Mac reader sub_10206D198): `_temperatureRange` is two floats; raw_d is the
        // first, this the second. raw_a..c = spawnTerrainType / weatherStateFlag /
        // blockedWeatherStateFlag, raw_e = metersPerSpawn, raw_f = spawnSafetyDistance.
        pub raw_d_hi: u32,
        pub raw_e: u32,
        pub raw_f: u32,
        pub flag_a: u8,
        pub flag_b: u8,
        pub flag_c: u8,                              // _usingActionPoint
        // 2.06.00: `_disableRoaming` (oracle AutoSpawnTargetData idx 14, after `_usingActionPoint`).
        pub disable_roaming: u8,
        pub flag_d: u8,
        pub flag_e: u8,
        pub flag_f: u8,
        // 2.04.00: `_indoorType`, one byte before `_spawnLimitCount` (final_u16).
        pub indoor_type: u8,
        pub final_u16: u16,
    }
}
