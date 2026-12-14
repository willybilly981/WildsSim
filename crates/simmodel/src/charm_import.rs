use uuid::Uuid;

use crate::error::{SimError, SimResult};
use crate::model::{EquipKind, Equipment, SkillLookup};

pub fn parse_exported_talismans(
    text: &str,
    lookup: &SkillLookup,
    max_skill_count: i32,
    max_slot_size: i32,
) -> SimResult<Vec<Equipment>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let max_skill_count = max_skill_count.max(0) as usize;
    let mut charms = Vec::new();
    for (index, record) in reader.records().enumerate() {
        let row = index + 1;
        let record = record.map_err(|error| {
            SimError(format!(
                "護石エクスポートの{}行目の読み込みに失敗しました。: {}",
                row, error
            ))
        })?;
        if record.is_empty() || (record.len() == 1 && record.get(0).unwrap_or("").trim().is_empty())
        {
            continue;
        }
        if record.len() != 12 {
            return Err(SimError(format!(
                "護石エクスポートの{}行目は12列必要ですが{}列です。",
                row,
                record.len()
            )));
        }
        if record.iter().all(|field| field.trim().is_empty()) {
            continue;
        }

        let mut charm = Equipment::new(EquipKind::Charm);
        charm.name = Uuid::new_v4().to_string();
        let mut skill_count = 0;
        for skill_index in 0..3 {
            let name = record.get(skill_index * 2).unwrap_or("").trim();
            let level_text = record.get(skill_index * 2 + 1).unwrap_or("").trim();
            if name.is_empty() {
                if !level_text.is_empty() && level_text != "0" {
                    return Err(SimError(format!(
                        "護石エクスポートの{}行目で、スキル名が空の欄にスキル値があります。",
                        row
                    )));
                }
                continue;
            }
            skill_count += 1;
            if skill_count > max_skill_count {
                return Err(SimError(format!(
                    "護石エクスポートの{}行目のスキル数が設定値{}を超えています。",
                    row, max_skill_count
                )));
            }
            if charm.skills.iter().any(|skill| skill.name == name) {
                return Err(SimError(format!(
                    "護石エクスポートの{}行目でスキル {} が重複しています。",
                    row, name
                )));
            }
            let level = level_text.parse::<i32>().map_err(|_| {
                SimError(format!(
                    "護石エクスポートの{}行目のスキル値が不正です。: {}",
                    row, level_text
                ))
            })?;
            if level <= 0 {
                return Err(SimError(format!(
                    "護石エクスポートの{}行目のスキル値が不正です。: {}",
                    row, level_text
                )));
            }
            charm.skills.push(lookup.make(name, level));
        }

        let armor_slots = parse_slots(&record, 6, row, max_slot_size)?;
        let weapon_slots = parse_slots(&record, 9, row, max_slot_size)?;
        let slot_count = armor_slots
            .iter()
            .chain(weapon_slots.iter())
            .filter(|size| **size > 0)
            .count();
        if slot_count > 3 {
            return Err(SimError(format!(
                "護石エクスポートの{}行目のスロット数が3を超えています。",
                row
            )));
        }
        let slots = weapon_slots
            .iter()
            .filter(|size| **size > 0)
            .map(|size| (*size, 1))
            .chain(
                armor_slots
                    .iter()
                    .filter(|size| **size > 0)
                    .map(|size| (*size, 0)),
            )
            .collect::<Vec<_>>();
        for (index, (size, slot_type)) in slots.iter().enumerate() {
            match index {
                0 => {
                    charm.slot1 = *size;
                    charm.slot_type1 = *slot_type;
                }
                1 => {
                    charm.slot2 = *size;
                    charm.slot_type2 = *slot_type;
                }
                _ => {
                    charm.slot3 = *size;
                    charm.slot_type3 = *slot_type;
                }
            }
        }
        charm.set_charm_disp_name();
        charms.push(charm);
    }
    if charms.is_empty() {
        return Err(SimError(
            "護石エクスポートに有効な行がありません。".to_string(),
        ));
    }
    Ok(charms)
}

fn parse_slots(
    record: &csv::StringRecord,
    start: usize,
    row: usize,
    max_slot_size: i32,
) -> SimResult<[i32; 3]> {
    let mut slots = [0; 3];
    for (index, slot) in slots.iter_mut().enumerate() {
        let text = record.get(start + index).unwrap_or("").trim();
        let value = text.parse::<i32>().map_err(|_| {
            SimError(format!(
                "護石エクスポートの{}行目のスロット値が不正です。: {}",
                row, text
            ))
        })?;
        if value < 0 || value > max_slot_size {
            return Err(SimError(format!(
                "護石エクスポートの{}行目のスロット値が不正です。: {}",
                row, text
            )));
        }
        *slot = value;
    }
    Ok(slots)
}
