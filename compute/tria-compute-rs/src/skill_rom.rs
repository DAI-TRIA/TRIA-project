use std::collections::BTreeMap;

use crate::json::{obj, parse_json, JsonValue};
use crate::ops::OP_CATALOG;
use crate::render::decode_base64;

const SKILLS_ROM_B64: &str = include_str!("../skill-rom/skills_rom_rs.bin.b64");
const SKILLS_MANIFEST: &str = include_str!("../skill-rom/skills_rom_rs.manifest.json");
const MACRO_STEPS_B64: &str = include_str!("../skill-rom/macro_steps_rs.bin.b64");
const MACRO_MANIFEST: &str = include_str!("../skill-rom/macro_steps_rs.manifest.json");

const ROM_VERSION: u16 = 1;
const HEADER_LEN: usize = 16;
const ENTRY_LEN: usize = 24;
const STEP_LEN: usize = 8;

#[derive(Debug, Clone)]
struct SkillEntry {
    skill_id: i64,
    op_id: i64,
    name: String,
    kind: String,
    category: String,
    summary: String,
    keywords: Vec<String>,
    priority: i64,
    action_kind: i64,
    target_port: i64,
    req_args: i64,
    opt_args: i64,
    trigger_mask: i64,
    ref_flags: i64,
    on_fail: i64,
    on_fail_name: String,
}

#[derive(Debug, Clone)]
struct MacroStep {
    step_index: i64,
    step_id: String,
    op: String,
    primitive_skill_id: i64,
}

#[derive(Debug, Clone)]
struct MacroDef {
    macro_skill_id: i64,
    macro_op: String,
    steps: Vec<MacroStep>,
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn read_u16(data: &[u8], offset: usize) -> Result<u16, String> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or_else(|| "skill ROM truncated".to_string())?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Result<u32, String> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or_else(|| "skill ROM truncated".to_string())?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn verify_table(data: &[u8], magic: &[u8; 4], record_len: usize) -> Result<usize, String> {
    if data.len() < HEADER_LEN {
        return Err("skill ROM table truncated".to_string());
    }
    if &data[0..4] != magic {
        return Err("skill ROM table magic mismatch".to_string());
    }
    let version = read_u16(data, 4)?;
    if version != ROM_VERSION {
        return Err(format!("unsupported skill ROM version {}", version));
    }
    let count = read_u16(data, 6)? as usize;
    let expected_crc = read_u32(data, 8)?;
    let payload = &data[HEADER_LEN..];
    if payload.len() != count * record_len {
        return Err("skill ROM table size mismatch".to_string());
    }
    if crc32(payload) != expected_crc {
        return Err("skill ROM table CRC32 mismatch".to_string());
    }
    Ok(count)
}

fn json_i64(value: &JsonValue, key: &str) -> Result<i64, String> {
    value
        .get(key)
        .and_then(|v| v.as_i64())
        .ok_or_else(|| format!("skill ROM manifest missing integer {}", key))
}

fn json_str(value: &JsonValue, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("skill ROM manifest missing string {}", key))
}

fn load_entries() -> Result<Vec<SkillEntry>, String> {
    let rom = decode_base64(SKILLS_ROM_B64)?;
    let count = verify_table(&rom, b"SROM", ENTRY_LEN)?;
    let manifest = parse_json(SKILLS_MANIFEST)?;
    if json_i64(&manifest, "rom_version")? != ROM_VERSION as i64 {
        return Err("skill ROM manifest version mismatch".to_string());
    }
    if json_i64(&manifest, "entry_count")? != count as i64 {
        return Err("skill ROM manifest count mismatch".to_string());
    }
    if json_i64(&manifest, "rom_bytes")? != rom.len() as i64 {
        return Err("skill ROM manifest byte-size mismatch".to_string());
    }
    let manifest_entries = manifest
        .get("entries")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "skill ROM manifest missing entries".to_string())?;
    if manifest_entries.len() != count {
        return Err("skill ROM manifest entry length mismatch".to_string());
    }

    let mut entries = Vec::with_capacity(count);
    for (index, item) in manifest_entries.iter().enumerate() {
        let offset = HEADER_LEN + index * ENTRY_LEN;
        let binary_skill_id = read_u16(&rom, offset)? as i64;
        let binary_op_id = read_u16(&rom, offset + 2)? as i64;
        let binary_priority = rom[offset + 4] as i64;
        let binary_action_kind = rom[offset + 5] as i64;
        let binary_target_port = read_u16(&rom, offset + 6)? as i64;
        let binary_req_args = rom[offset + 8] as i64;
        let binary_opt_args = rom[offset + 9] as i64;
        let binary_trigger_mask = read_u32(&rom, offset + 10)? as i64;
        let binary_ref_flags = read_u32(&rom, offset + 14)? as i64;
        let binary_on_fail = read_u16(&rom, offset + 18)? as i64;

        let entry = SkillEntry {
            skill_id: json_i64(item, "skill_id")?,
            op_id: json_i64(item, "op_id")?,
            name: json_str(item, "name")?,
            kind: json_str(item, "kind")?,
            category: json_str(item, "category")?,
            summary: item
                .get("summary")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            keywords: item
                .get("keywords")
                .and_then(|v| v.as_array())
                .map(|values| {
                    values
                        .iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            priority: json_i64(item, "priority")?,
            action_kind: json_i64(item, "action_kind")?,
            target_port: json_i64(item, "target_port")?,
            req_args: json_i64(item, "req_args")?,
            opt_args: json_i64(item, "opt_args")?,
            trigger_mask: json_i64(item, "trigger_mask")?,
            ref_flags: json_i64(item, "ref_flags")?,
            on_fail: json_i64(item, "on_fail")?,
            on_fail_name: json_str(item, "on_fail_name")?,
        };

        if entry.skill_id != binary_skill_id
            || entry.op_id != binary_op_id
            || entry.priority != binary_priority
            || entry.action_kind != binary_action_kind
            || entry.target_port != binary_target_port
            || entry.req_args != binary_req_args
            || entry.opt_args != binary_opt_args
            || entry.trigger_mask != binary_trigger_mask
            || entry.ref_flags != binary_ref_flags
            || entry.on_fail != binary_on_fail
        {
            return Err(format!(
                "skill ROM binary/manifest mismatch at entry {}",
                entry.name
            ));
        }
        entries.push(entry);
    }
    Ok(entries)
}

fn load_macros() -> Result<Vec<MacroDef>, String> {
    let table = decode_base64(MACRO_STEPS_B64)?;
    let count = verify_table(&table, b"MSTP", STEP_LEN)?;
    let manifest = parse_json(MACRO_MANIFEST)?;
    if json_i64(&manifest, "version")? != ROM_VERSION as i64 {
        return Err("macro step manifest version mismatch".to_string());
    }
    if json_i64(&manifest, "step_record_count")? != count as i64 {
        return Err("macro step manifest count mismatch".to_string());
    }
    if json_i64(&manifest, "bin_bytes")? != table.len() as i64 {
        return Err("macro step manifest byte-size mismatch".to_string());
    }

    let mut binary_steps: BTreeMap<i64, Vec<(i64, i64)>> = BTreeMap::new();
    for index in 0..count {
        let offset = HEADER_LEN + index * STEP_LEN;
        let macro_id = read_u16(&table, offset)? as i64;
        let step_index = read_u16(&table, offset + 2)? as i64;
        let primitive_id = read_u16(&table, offset + 4)? as i64;
        binary_steps
            .entry(macro_id)
            .or_default()
            .push((step_index, primitive_id));
    }
    for steps in binary_steps.values_mut() {
        steps.sort();
    }

    let manifest_macros = manifest
        .get("macros")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "macro step manifest missing macros".to_string())?;
    if json_i64(&manifest, "macro_count")? != manifest_macros.len() as i64 {
        return Err("macro step manifest macro-count mismatch".to_string());
    }

    let mut macros = Vec::with_capacity(manifest_macros.len());
    for item in manifest_macros {
        let macro_skill_id = json_i64(item, "macro_skill_id")?;
        let macro_op = json_str(item, "macro_op")?;
        let manifest_steps = item
            .get("steps")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "macro step manifest missing steps".to_string())?;
        let mut steps = Vec::with_capacity(manifest_steps.len());
        for step in manifest_steps {
            steps.push(MacroStep {
                step_index: json_i64(step, "step_index")?,
                step_id: json_str(step, "step_id")?,
                op: json_str(step, "op")?,
                primitive_skill_id: json_i64(step, "primitive_skill_id")?,
            });
        }
        steps.sort_by_key(|step| step.step_index);
        let manifest_pairs: Vec<(i64, i64)> = steps
            .iter()
            .map(|step| (step.step_index, step.primitive_skill_id))
            .collect();
        if binary_steps.get(&macro_skill_id) != Some(&manifest_pairs) {
            return Err(format!(
                "macro step binary/manifest mismatch for {}",
                macro_op
            ));
        }
        macros.push(MacroDef {
            macro_skill_id,
            macro_op,
            steps,
        });
    }
    Ok(macros)
}

fn op_summary_and_params(name: &str) -> Option<(&'static str, &'static str)> {
    OP_CATALOG
        .iter()
        .find(|op| op.name == name)
        .map(|op| (op.summary, op.params_json))
}

fn entry_summary(entry: &SkillEntry) -> String {
    if entry.kind == "op" {
        if let Some((summary, _)) = op_summary_and_params(&entry.name) {
            return summary.to_string();
        }
    }
    entry.summary.clone()
}

fn entry_json(entry: &SkillEntry, macros: &[MacroDef], include_steps: bool) -> JsonValue {
    let mut pairs = vec![
        ("skill_id", JsonValue::Int(entry.skill_id)),
        ("op_id", JsonValue::Int(entry.op_id)),
        ("name", JsonValue::Str(entry.name.clone())),
        ("kind", JsonValue::Str(entry.kind.clone())),
        ("category", JsonValue::Str(entry.category.clone())),
        ("summary", JsonValue::Str(entry_summary(entry))),
        (
            "keywords",
            JsonValue::Array(
                entry
                    .keywords
                    .iter()
                    .map(|keyword| JsonValue::Str(keyword.clone()))
                    .collect(),
            ),
        ),
        ("priority", JsonValue::Int(entry.priority)),
        ("action_kind", JsonValue::Int(entry.action_kind)),
        ("target_port", JsonValue::Int(entry.target_port)),
        ("req_args", JsonValue::Int(entry.req_args)),
        ("opt_args", JsonValue::Int(entry.opt_args)),
        ("trigger_mask", JsonValue::Int(entry.trigger_mask)),
        ("ref_flags", JsonValue::Int(entry.ref_flags)),
        ("on_fail", JsonValue::Int(entry.on_fail)),
        ("on_fail_name", JsonValue::Str(entry.on_fail_name.clone())),
    ];

    if entry.kind == "op" {
        if let Some((_, params)) = op_summary_and_params(&entry.name) {
            pairs.push(("params_example", JsonValue::Str(params.to_string())));
        }
    }

    if include_steps && entry.kind == "macro" {
        if let Some(macro_def) = macros
            .iter()
            .find(|candidate| candidate.macro_skill_id == entry.skill_id)
        {
            let steps = macro_def
                .steps
                .iter()
                .map(|step| {
                    let mut step_pairs = vec![
                        ("step_index", JsonValue::Int(step.step_index)),
                        ("step_id", JsonValue::Str(step.step_id.clone())),
                        ("op", JsonValue::Str(step.op.clone())),
                        (
                            "primitive_skill_id",
                            JsonValue::Int(step.primitive_skill_id),
                        ),
                    ];
                    if let Some((summary, params)) = op_summary_and_params(&step.op) {
                        step_pairs.push(("summary", JsonValue::Str(summary.to_string())));
                        step_pairs
                            .push(("params_example", JsonValue::Str(params.to_string())));
                    }
                    obj(step_pairs)
                })
                .collect();
            pairs.push(("steps", JsonValue::Array(steps)));
        }
    }

    obj(pairs)
}

pub fn skill_list_json(kind: Option<&str>) -> Result<JsonValue, String> {
    let entries = load_entries()?;
    let macros = load_macros()?;
    let selected: Vec<JsonValue> = entries
        .iter()
        .filter(|entry| kind.map_or(true, |wanted| entry.kind == wanted))
        .map(|entry| entry_json(entry, &macros, false))
        .collect();
    Ok(obj(vec![
        ("rom_version", JsonValue::Int(ROM_VERSION as i64)),
        ("count", JsonValue::Int(selected.len() as i64)),
        ("entries", JsonValue::Array(selected)),
    ]))
}

fn search_score(entry: &SkillEntry, query: &str, tokens: &[String]) -> i64 {
    let name = entry.name.to_lowercase();
    let category = entry.category.to_lowercase();
    let summary = entry_summary(entry).to_lowercase();
    let keywords: Vec<String> = entry
        .keywords
        .iter()
        .map(|keyword| keyword.to_lowercase())
        .collect();
    let mut score = 0;
    if name == query {
        score += 100;
    }
    if name.contains(query) {
        score += 50;
    }
    if category == query {
        score += 30;
    }
    if keywords.iter().any(|keyword| keyword == query) {
        score += 40;
    }
    if summary.contains(query) {
        score += 15;
    }
    for token in tokens {
        if token.is_empty() || token == query {
            continue;
        }
        if name.contains(token) {
            score += 12;
        }
        if category.contains(token) {
            score += 8;
        }
        if keywords.iter().any(|keyword| keyword.contains(token)) {
            score += 10;
        }
        if summary.contains(token) {
            score += 4;
        }
    }
    score
}

pub fn skill_search_json(query: &str, limit: usize) -> Result<JsonValue, String> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Err("skill search query must not be empty".to_string());
    }
    let tokens: Vec<String> = query
        .split(|ch: char| ch.is_whitespace() || ch == ',' || ch == '、')
        .filter(|token| !token.is_empty())
        .map(|token| token.to_string())
        .collect();
    let entries = load_entries()?;
    let macros = load_macros()?;
    let mut scored: Vec<(i64, &SkillEntry)> = entries
        .iter()
        .map(|entry| (search_score(entry, &query, &tokens), entry))
        .filter(|(score, _)| *score > 0)
        .collect();
    fn kind_rank(kind: &str) -> i64 {
        match kind {
            "op" => 0,
            "macro" => 1,
            _ => 2,
        }
    }
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| kind_rank(&a.1.kind).cmp(&kind_rank(&b.1.kind)))
            .then_with(|| a.1.priority.cmp(&b.1.priority))
            .then_with(|| a.1.skill_id.cmp(&b.1.skill_id))
    });
    let results: Vec<JsonValue> = scored
        .into_iter()
        .take(limit.clamp(1, 59))
        .map(|(score, entry)| {
            let mut value = entry_json(entry, &macros, entry.kind == "macro");
            if let JsonValue::Object(map) = &mut value {
                map.insert("score".to_string(), JsonValue::Int(score));
            }
            value
        })
        .collect();
    Ok(obj(vec![
        ("query", JsonValue::Str(query)),
        ("count", JsonValue::Int(results.len() as i64)),
        ("results", JsonValue::Array(results)),
    ]))
}

pub fn skill_expand_json(selector: &str) -> Result<JsonValue, String> {
    let entries = load_entries()?;
    let macros = load_macros()?;
    let selector_id = selector.parse::<i64>().ok();
    let entry = entries
        .iter()
        .find(|entry| entry.name == selector || Some(entry.skill_id) == selector_id)
        .ok_or_else(|| format!("unknown skill '{}'", selector))?;
    Ok(entry_json(entry, &macros, true))
}

pub fn verify_skill_rom() -> Result<(usize, usize), String> {
    let entries = load_entries()?;
    let macros = load_macros()?;

    let control_count = entries.iter().filter(|entry| entry.kind == "control").count();
    let op_entries: Vec<&SkillEntry> = entries
        .iter()
        .filter(|entry| entry.kind == "op")
        .collect();
    let macro_entries: Vec<&SkillEntry> = entries
        .iter()
        .filter(|entry| entry.kind == "macro")
        .collect();
    if entries.len() != 59 || control_count != 8 || op_entries.len() != 39 || macro_entries.len() != 12 {
        return Err(format!(
            "skill ROM count mismatch: total={} control={} ops={} macros={}",
            entries.len(),
            control_count,
            op_entries.len(),
            macro_entries.len()
        ));
    }
    if macros.len() != 12 {
        return Err("skill ROM macro table count mismatch".to_string());
    }

    for (index, (entry, op)) in op_entries.iter().zip(OP_CATALOG.iter()).enumerate() {
        if entry.name != op.name || entry.op_id != (index + 1) as i64 {
            return Err(format!(
                "skill ROM op mismatch at {}: {} != {}",
                index, entry.name, op.name
            ));
        }
    }

    let by_id: BTreeMap<i64, &SkillEntry> =
        entries.iter().map(|entry| (entry.skill_id, entry)).collect();
    for macro_def in &macros {
        let macro_entry = by_id
            .get(&macro_def.macro_skill_id)
            .ok_or_else(|| format!("macro entry missing: {}", macro_def.macro_op))?;
        if macro_entry.name != macro_def.macro_op || macro_entry.kind != "macro" {
            return Err(format!("macro entry mismatch: {}", macro_def.macro_op));
        }
        for step in &macro_def.steps {
            let primitive = by_id
                .get(&step.primitive_skill_id)
                .ok_or_else(|| format!("macro step missing: {}", step.op))?;
            if primitive.name != step.op || primitive.kind != "op" {
                return Err(format!("macro step mismatch: {}", step.op));
            }
        }
    }

    let tts = entries
        .iter()
        .find(|entry| entry.name == "audio.tts_formant")
        .ok_or_else(|| "audio.tts_formant skill entry missing".to_string())?;
    if tts.ref_flags & (1 << 7) == 0 {
        return Err("audio.tts_formant must carry the NOT_TTS flag".to_string());
    }

    Ok((entries.len(), macros.len()))
}
