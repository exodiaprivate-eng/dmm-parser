//! Test fixture resolution for game-file roundtrip tests.
//!
//! # Quick start (after a game update)
//!
//! 1. Extract the new `.pabgb` / `.pabgh` files from the updated game PAZ archives
//!    into a flat directory (e.g. `C:\CDpabgb\2026-05-xx\`).
//!
//! 2. Point the env var at that directory and run the test suite:
//!    ```text
//!    $env:DMM_PARSER_PABGB_DIR = "C:\CDpabgb\2026-05-xx"
//!    cargo test 2>&1 | Select-String "FAILED|ok|SKIP"
//!    ```
//!
//! Any table whose struct no longer round-trips will fail immediately with the
//! exact byte offset and difference — no hex tracing needed.
//!
//! # Env vars
//!
//! | Variable                  | Meaning                                               |
//! |---------------------------|-------------------------------------------------------|
//! | `DMM_PARSER_PABGB_DIR`    | Directory containing `.pabgb` + `.pabgh` files        |
//! | `DMM_PARSER_ITEMINFO_PATH`| Override for `iteminfo.pabgb` specifically            |
//! | `DMM_PARSER_GAME_DIR`     | Game installation root (for PAPGT / PAMT tests)       |

use std::path::PathBuf;

/// Dev-machine fallback directories tried when `DMM_PARSER_PABGB_DIR` is not set.
/// Newest game-version directories listed first so tests automatically pick up
/// the most-recent files when multiple versions are on disk.
///
/// **Add new directories at the TOP when the game updates** so dev machines pick
/// up the new files without touching any env var.
const FALLBACK_DIRS: &[&str] = &[
    // Add new entries here (newest first) after each game update
    // GAME VERSION 2.07.03 - 2026-12-17 (Steam build 27471360, paver 0200070003000100..., with the 2.07.02
    // content): some inline LocalizableStrings became 4-byte localstringinfo references: inventory's four
    // InventoryMoveData texts and factionnode's FactionScheduleInfo.operation_name. 32 tables changed, no
    // other layout drift (storeinfo +99 KB of new shops is content).
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-12-17-20703-legacy",
    // GAME VERSION 2.07.00 - 2026-12-09 (Steam build 27279318, paver 0200070000000100...): ConditionData
    // gained IsFrontVisible at disc 89 (every disc from 89 up +1) and CanPackTradeItem / IsInCollisionWorld-
    // FilterLayer at 504-505. More ConditionInfo-key fields became inline conditions (faction spawn party /
    // schedule / gimmick element / option tags, houseinfo unlock, itemuse base element). Field drift:
    // characterinfo +transform_character_info +transform_condition, PageData +2 conditions, EquipInfoData,
    // DetectReaction, FrameEventAttribute, QuestInfo, InteractionInfo, AutoSpawn*, AIMoveSpeed, HousingObject.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-12-10-20700-legacy",
    // GAME VERSION 2.06.00 - 2026-11-26 (Steam build 26949954, paver 0200060000000100...): record names
    // moved into the .pabgh (binary::named_index). This is the LEGACY-shape copy written by
    // tools/patchday/legacy_fixtures.py, so the table readers see the 2.05 record prelude. Real drift:
    // ConditionInfo-key fields became inline conditions (InlineCondition), DropInfoData lost raw_58,
    // DropSetInfo lost is_to_vehicle, characterinfo +interaction_category_group_info_for_player.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-11-26-20600-legacy",
    // GAME VERSION 2.05.01 - 2026-11-19 hotfix (Steam build 26776744, paver 0200050001000100...): layout
    // changes. ItemInfo +_discardSingleCount u8 after _discardable (1 on 133 items); PageData
    // +_uiTextureRotationType u8 (~800 items gained examine pages: maps, posters, books);
    // MissionResultData +_levelGimmickSceneObjectInfo u32 after _completeStageInfo.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-11-20-20501",
    // GAME VERSION 2.05.00 - 2026-11-12 (Steam build 26636972, paver 0200050000000100...): layout
    // changes. GameCondition +1 from 144; DropInfoData +1 byte after _enchantLevel (dropset +
    // storeinfo copies); dropset isToVehicle; skillgroup groupType; patrol group spawnGroupType +
    // formationInfo; FrameEventAttribute aiMove*; equipslot stringKey filled; detectinfo absorbs
    // DetectDetailInfo; bitmapposition useR/G/B; uimaptexture platform icon fields.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-11-12-205",
    // GAME VERSION 2.04.08 - 2026-11-06 (Steam build 26480954, paver 0200040008000100...): no layout
    // change. Value edits and new records only (action points, one stage, two local strings); no item,
    // recipe or drop table changed in the base game.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-11-06-hotfix8",
    // GAME VERSION 2.04.07 - 2026-11-04 (Steam build 26448710, paver 0200040007000100...): no layout
    // change. New records in iteminfo, multichangeinfo and dropsetinfo, and every recipe from key
    // 1001902 on moved up by 18 numbers.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-11-04-hotfix7",
    // GAME VERSION 2.04.06 - 2026-11-03 (Steam build 26423880, paver 0200040006000100...): ItemInfo
    // +2 fields (8 bytes per record), SpawningPoolAutoSpawnInfo +1 field (1 byte per record), five
    // item keys replaced, new records in condition, gameplaytrigger and string.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-11-03-hotfix6",
    // GAME VERSION 2.04.05 - 2026-11-01 (Steam build 26361232, paver 0200040005000100...): content
    // only. Tables: value edits in uimaptextureinfo; the DLC's stage (+2 records), condition,
    // mission, quest and string tables changed. No table changed size in the base game.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-11-01-hotfix5",
    // GAME VERSION 2.04.04 - 2026-10-31 (Steam build 26356046, paver 0200040004000100...): content
    // only. Tables: value edits in gimmick (one record +525 B)/gimmickgroup/uimaptextureinfo. No
    // field-set change (Mac oracle 581 tables / 5034 fields both).
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-10-31-hotfix4",
    // GAME VERSION 2.04.03 - 2026-10-31 (Steam build 26345091, paver 0200040003000100...): content
    // only. Tables: localstringinfo +1 record, value edits in skill/uimaptextureinfo. No field-set
    // change (Mac oracle 581 tables / 5034 fields both).
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-10-31-hotfix3",
    // GAME VERSION 2.04.02 - 2026-10-30 (Steam build 26329202, paver 0200040002000100...): content
    // only. Tables: skill +1 record, value edits in gimmick/gimmickgroup/condition/uimaptexture/
    // localstringinfo. No field-set change (Mac oracle 581 tables / 5034 fields both).
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-10-30-hotfix2",
    // GAME VERSION 2.04.00 hotfix - 2026-10-30 (Steam build 26317560): the paver did NOT change
    // (still 0200040000000100...), 146 game files did. Tables: value edits in 10, tribeinfo +1
    // record (enum renumber), action_point/game_level/global_stage_sequencer grew (already 100%
    // opaque). No field-set change (Mac oracle 581 tables / 5034 fields both). 714 pass / 0 fail.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-10-30-hotfix",
    // GAME VERSION 2.04.00 - 2026-10-29 (Steam build 26308950, paver 0200040000000100...):
    // the re-sequenced table layer + signed papgt. 714 pass / 0 fail.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-10-29-base",
    // GAME VERSION 2.03.02 hotfix - 2026-09-23 (Steam build 25477059, paver 020003000200e3cc19cb):
    // content only. 5 of 268 files changed, all gimmick tables (gimmickinfo +77 B, the rest
    // value edits), no new tables, no layout drift. Same 680 pass / 20 standing failures as
    // 2.03.01, by name. (Until 2026-10-02 this line read C:<TAB>emp\...\pabgb<U+0082>6-9-23: a shell
    // ate the \t and the \202 when it was written, the folder was never found, and a run with no
    // DMM_PARSER_PABGB_DIR silently used 2.03.01. The 2.01.00 and 2.00.02 lines below had lost
    // the 2 of 2026 the same way.)
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-9-23",
    // GAME VERSION 2.03.01 hotfix — 2026-09-21 (Steam build 25438250, paver 0200030001005b5ed60c):
    // content only. 10 of 268 files changed: one record grew in questinfo (+1 quest),
    // questgroupinfo, knowledgeinfo and uifiltergroupinfo, stageinfo +2 stages. No layout
    // drift, same 680 pass / 20 standing failures as 2.03.00, by name.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-9-21",
    // GAME VERSION 2.03.00 — 2026-09-17 (Steam build 25381195, paver 020003000000385104):
    // 126 of 268 tables changed, 57 drifted by layout; 11 tables regressed vs 2.02
    // (iteminfo +2 B/record, skill, status, region, detect, vehicle, bitmap_position,
    // game_global_effect, mercenary, spawning_pool_auto_spawn, terrain_region_auto_spawn).
    // (This entry and the next read `pabgb\206-9-..` until 2026-09-21: a shell ate `\202` as
    // an octal escape when the line was written. Neither folder existed, so a run with no
    // DMM_PARSER_PABGB_DIR silently fell back to the 2.01.00 set.)
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-9-18",
    // GAME VERSION 2.02.00 — 2026-09-10 (paver 020002000000585c92c8): content-only drift
    // (4 tables, value/enum edits), same 20 standing failures as 2.01.00.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-9-11",
    // GAME VERSION 2.01.00 — 2026-09-03 (Steam build 25116796, paver 020001000000cb5f).
    // ⛔ The tables MOVED and were RENAMED in the archive:
    //   gamedata/binary__/client/bin/<t>.pabgb|.pabgh  ->
    //   gamedata/binarystaticinfo__/bin/<t>.staticinfobody|.staticinfoheader
    // The dump keeps the OLD names on purpose (tools/patchday/extract_fixtures.py maps
    // them) so this list, bytediff and every V3 mod's `"file"` name keep working.
    // Content: 111 of 268 files changed, 46 tables with record drift; regressions on
    // first run: aimove_speed, buff (BuffData disc 120), drop_set (+8 B rollDiceSkipRate),
    // global_stage_sequencer, interaction, mercenary, mercenary_group,
    // part_prefab_dye_slot, relation, status (+12 B), store, vehicle; census: characterinfo
    // 2.4% -> 100% blob, storeinfo 0 -> 100% blob.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-9-3",
    // GAME VERSION 2.00.02 — landed 2026-08-31 23:04 and went UNTRACKED for three days;
    // captured 2026-09-03 minutes before 2.01.00 committed. bytediff vs 2026-8-28:
    // 0 tables drifted; `cargo test --lib` 674/20 with the identical failing set.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-9-1",
    // GAME VERSION 2.00.01 — 2026-08-28 hotfix on top of 2.00.00 (paver
    // 020000000100159a). Parser-neutral: 266 of 268 tables byte-identical, and
    // the only two that changed (actionpointinfo .pabgb/.pabgh) are the SAME
    // SIZE — value edits, no layout drift. `cargo test --lib` gives the
    // identical 20-failure set as 2.00.00 (zero regressions, zero fixes) and the
    // blob census found no rate jump on any table. No table work was needed.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-8-28",
    // GAME VERSION 2.00.00 — 2026-08-25, the Enhanced update. 134 tables.
    //
    // ⚠ ADDING THE CAPTURE IS PART OF THE PATCH, NOT A FOLLOW-UP. Until this
    // entry existed, a plain `cargo test` resolved iteminfo to the 1.18 capture
    // below and read it with the 2.00 layout, so
    // `full_table_every_record_consumes_its_range` failed for a reason that had
    // nothing to do with the code under test. The gate only means anything when
    // the newest capture is the one it reaches by default.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-8-25",
    // GAME VERSION 1.18.01 — 2026-08-16 HOTFIX on top of 1.18.00.
    // ⚠ The version is the 3rd u16 of paver, not the 2nd: `0100 1200 0100` =
    // 1.18.01 vs 1.18.00's `…0000`. The minor (`12` = 18) is UNCHANGED, so a
    // u16@2 comparison sees no patch at all.
    // exe 367,943,576 -> 355,485,592, sha256 974C0446…
    // 268/268 extracted from the UNMOUNTED game. bytediff vs 2026-8-15: only 6
    // tables changed (conditioninfo + its pabgh, itemuseinfo, missioninfo,
    // questinfo, storeinfo) and ALL at identical byte size = value edits, not
    // layout drift. Roundtrip-gated on capture: 130 clean / 0 parse-fail /
    // 0 roundtrip-fail.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-8-16",
    // GAME VERSION 18 (1.18.00) — 2026-08-15 FULL PATCH. paver u16@2: 17 -> 18 (major
    // bump). exe 361,664,408 -> 367,943,576 bytes, new sha256 9A102A9F…
    // 268/270 extracted from the UNMOUNTED game (Steam's own update had just replaced
    // the tree, so it is vanilla by construction).
    // ⚠ zoneinfo.pabgb / zoneinfo.pabgh are GONE — removed or renamed in 1.18.
    // bytediff vs 2026-8-7: 126 tables drifted, 142 unchanged — far broader than the
    // 1.17 patch's 9. Biggest movers: stageinfo +157K, gimmickinfo +145K, missioninfo
    // +102K, actionpointinfo -66K, dropsetinfo -54K, iteminfo +51K, npcinfo +30K,
    // characterinfo -19K. aimovespeedinfo went 2,005 -> 22,974 (11x) so it is
    // structural, not content. Ours specifically: factionspawndatainfo +9,771 (the
    // 1.6.2 fort-garrison preset), skill +4,538, buffinfo +2,353 (SummonBuffData),
    // knowledgeinfo +4,105 (the new "Quests" category from the patch notes).
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-8-15",
    // GAME VERSION 17 — 2026-08-07 FULL PATCH. paver u16@2: 16 -> 17 (major bump, not a
    // hotfix). 270 files / 135 tables from the UNMOUNTED game (the patch itself reverted
    // the install to vanilla — no overlay groups present, only stock 0000-0035).
    // bytediff vs 2026-8-5: only 9 tables drifted, 123 unchanged. iteminfo lost 9 records
    // and shows ENUM RENUMBER (9 diffs of -1, lowest 104 -> 103); itemuseinfo and
    // gimmickinfo are STRUCTURAL; gimmickgroupinfo has a variable-length field drift.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-8-7",
    // GAME VERSION 16 (1.16.04) — 2026-08-05 hotfix. paver 1.16.00 -> 1.16.04 (patch
    // component only). 270 files / 135 tables extracted, 0 missing / 0 err, from the
    // freshly-verified UNMOUNTED game. Table count 132 -> 135, so this hotfix ADDED
    // three tables. Steam applied it mid-session over a live mount, which is what
    // produced the engine's "problem with the game installation" dialog.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-8-5",
    // GAME VERSION 16 (1.16.00) — 2026-08-01. paver u16@2: 15 -> 16. Trading/banking
    // overhaul patch. 264/264 fixtures extracted (0 missing / 0 err) from the
    // freshly-patched, UNMOUNTED game.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-8-1",
    // GAME VERSION 14 — 2026-07-16. paver u16@2: 13 -> 14. papgt 577B (unchanged size,
    // sha differs) + pathc same size = group structure intact, minimal file additions.
    // All 264 fixtures extracted 0 missing/0 err. DRIFT: 2 tables.
    //   • vehicle_info — FIXED: one u32 removed from the rider/vehicle spawn-action
    //     trio (every record -4B). Byte-exact roundtrip restored; V3 130 OK / 0 FAIL.
    //   • global_stage_sequencer_info — typed under-read -1B/record, but BLOB-SAFE
    //     (falls back to opaque blob; no-op dispatch roundtrip byte-exact). NOT
    //     DMM-blocking; joins the known typed-drift set. Fix the typed struct later.
    // Roundtrip baseline on v14 = 659 passed / 22 failed (was 661/20 on 1.13 hotfix;
    // +global_stage_sequencer ×2, -vehicle ×2 after fix).
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-7-16",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-7-16",
    // 1.13.00 HOTFIX — 2026-07-08. paver still v13 (0x1000d). 22 tables changed but DATA-ONLY
    // (dropsetinfo +3 recs, stringinfo +1, conditioninfo +2B; missioninfo pre-existing 100% blob).
    // Zero structure drift — V3 all-tables 130 OK / 0 FAIL. No parser change needed.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-7-8",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-7-8",
    // 1.13.00 (game version 13) — 2026-07-03. Captured vanilla after the 1.12.2→1.13.00 patch.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-7-3",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-7-3",
    // 1.12 (game version 12) — 2026-06-19. Captured vanilla after the 1.11→1.12 patch.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-6-19",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-6-19",
    // 1.11 (game version 11) — 2026-06-11. Captured vanilla after the 1.10→1.11 patch.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-6-11",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-6-11",
    // 1.10 (game version 10) — 2026-06-04. Captured live after the 1.09→1.10 patch.
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-6-4",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-6-4",
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-5-8",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-5-8",
    r"C:\temp\GIT\CrimsonDesertUpdates\pabgb\2026-5-1",
    r"/mnt/c/temp/GIT/CrimsonDesertUpdates/pabgb/2026-5-1",
    // Per-machine fallback for machine-specific backups (e.g. inventory)
    r"C:\Users\justi\Desktop\DMM\backups",
];

/// Resolve a `.pabgb` fixture path by its canonical filename.
///
/// Priority:
///   1. `$DMM_PARSER_PABGB_DIR/<filename>` — set this env var after a game update
///   2. First entry in [`FALLBACK_DIRS`] that contains the file
///   3. Bare `filename` as a relative path — test will skip on `fs::read` failure
///      (no panic, no false-positive)
///
/// # Usage in a table test
///
/// ```ignore
/// fn pabgb_path() -> std::path::PathBuf {
///     crate::testenv::resolve("actionpointinfo.pabgb")
/// }
///
/// #[test]
/// fn roundtrip() {
///     let Ok(data) = std::fs::read(pabgb_path()) else {
///         eprintln!("SKIP: fixture not found");
///         return;
///     };
///     let entries = load_pabgh_offsets(
///         &pabgb_path().with_extension("pabgh").to_string_lossy()
///     );
///     // ...
/// }
/// ```
pub fn resolve(filename: &str) -> PathBuf {
    // 1. Explicit env var override
    if let Ok(dir) = std::env::var("DMM_PARSER_PABGB_DIR") {
        // Return even if the file doesn't exist yet — the test will skip on
        // fs::read failure rather than panicking, giving a clear SKIP message.
        return PathBuf::from(&dir).join(filename);
    }

    // 2. Scan known dev-machine fallback directories
    for base in FALLBACK_DIRS {
        let p = PathBuf::from(base).join(filename);
        if p.exists() {
            return p;
        }
    }

    // 3. No candidate found — return bare filename so test skips cleanly
    PathBuf::from(filename)
}
