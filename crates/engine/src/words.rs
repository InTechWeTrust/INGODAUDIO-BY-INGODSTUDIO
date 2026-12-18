// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! A Thai voice description in English words for VoxCPM2, which reads Thai descriptions aloud as
//! part of the line. Longest match first; Thai words not in the table are left out. (From INGODVDO.)

const WORDS: &[(&str, &str)] = &[
    ("เด็กผู้หญิง", "little girl"), ("เด็กผู้ชาย", "little boy"), ("ผู้หญิง", "woman"), ("ผู้ชาย", "man"),
    ("หญิงสาว", "young woman"), ("ชายหนุ่ม", "young man"), ("หญิงชรา", "elderly woman"), ("ชายชรา", "elderly man"),
    ("หญิง", "female"), ("ชาย", "male"), ("สาว", "young woman"), ("หนุ่ม", "young man"), ("เด็ก", "child"),
    ("วัยรุ่น", "teenage"), ("วัยกลางคน", "middle-aged"), ("ผู้สูงอายุ", "elderly"), ("คนแก่", "elderly"),
    ("ชรา", "elderly"), ("แก่", "old"), ("ยาย", "grandmother"), ("ป้า", "middle-aged woman"), ("ลุง", "middle-aged man"),
    ("วัยยี่สิบ", "in their twenties"), ("วัยสามสิบ", "in their thirties"), ("วัยสี่สิบ", "in their forties"),
    ("วัยห้าสิบ", "in their fifties"), ("วัยหกสิบ", "in their sixties"), ("วัยเจ็ดสิบ", "in their seventies"),
    ("อายุ", "age"), ("ปี", "years old"),
    ("เสียงนุ่มนวล", "gentle voice"), ("เสียงนุ่ม", "soft voice"), ("เสียงทุ้มต่ำ", "deep low voice"), ("เสียงทุ้ม", "deep voice"),
    ("เสียงต่ำ", "low voice"), ("เสียงสูง", "high voice"), ("เสียงแหลม", "high-pitched voice"), ("เสียงแหบพร่า", "raspy voice"),
    ("เสียงแหบ", "husky voice"), ("เสียงใส", "clear voice"), ("เสียงหวาน", "sweet voice"), ("เสียงดัง", "loud voice"),
    ("เสียงเบา", "quiet voice"), ("นุ่มนวล", "gentle"), ("นุ่ม", "soft"), ("ทุ้ม", "deep"), ("แหลม", "high-pitched"),
    ("แหบ", "husky"), ("กังวาน", "resonant"), ("ใส", "clear"), ("หวาน", "sweet"), ("อบอุ่น", "warm"),
    ("หนักแน่น", "firm"), ("เข้มงวด", "strict"), ("เข้ม", "stern"), ("ดุดัน", "fierce"), ("ดุ", "fierce"),
    ("เย็นชา", "cold"), ("ร่าเริง", "cheerful"), ("สดใส", "bright"), ("ขี้เล่น", "playful"), ("ตลก", "funny"),
    ("ใจดี", "kind"), ("อ่อนโยน", "tender"), ("เศร้า", "sad"), ("โกรธ", "angry"), ("กลัว", "afraid"),
    ("สงบ", "calm"), ("นิ่ง", "composed"), ("จริงจัง", "serious"), ("มั่นใจ", "confident"), ("ห้าว", "tough"),
    ("ลึกลับ", "mysterious"), ("เหนื่อย", "tired"), ("ง่วง", "sleepy"), ("ตื่นเต้น", "excited"), ("ประหม่า", "nervous"),
    ("มีอำนาจ", "commanding"), ("สุภาพ", "polite"), ("กวน", "teasing"), ("หยิ่ง", "haughty"), ("เจ้าเล่ห์", "sly"),
    ("กระซิบ", "whispering"), ("ตะโกน", "shouting"), ("พูดช้า", "speaks slowly"), ("พูดเร็ว", "speaks fast"),
    ("ช้า", "slow"), ("เร็ว", "fast"), ("ชัดเจน", "clear diction"), ("ชัด", "clear diction"),
    ("คนไทย", "Thai"), ("ไทย", "Thai"), ("จีน", "Chinese"), ("ญี่ปุ่น", "Japanese"), ("เกาหลี", "Korean"),
    ("ฝรั่ง", "Western"), ("อังกฤษ", "English"), ("ผู้บรรยาย", "narrator"), ("คนเล่าเรื่อง", "narrator"),
    ("นักข่าว", "news anchor"), ("นักรบ", "warrior"), ("ราชินี", "queen"), ("กษัตริย์", "king"), ("เจ้าหญิง", "princess"),
    ("เจ้าชาย", "prince"), ("หัวหน้า", "boss"), ("ครู", "teacher"), ("แม่", "mother"), ("พ่อ", "father"),
    ("ตัวร้าย", "villain"), ("พระเอก", "leading man"), ("นางเอก", "leading lady"), ("เสียง", "voice"),
];

pub fn is_thai(text: &str) -> bool {
    text.chars().any(|c| ('\u{0E01}'..='\u{0E5B}').contains(&c))
}

/// The description in English: unchanged when it has no Thai.
pub fn english(style: &str) -> String {
    if !is_thai(style) {
        return style.trim().to_owned();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut other = String::new();
    let push = |parts: &mut Vec<String>, part: &str| {
        let part = part.trim_matches(|c: char| c.is_whitespace() || c == ',');
        if !part.is_empty() && parts.last().is_none_or(|last| last != part) {
            parts.push(part.to_owned());
        }
    };
    let mut rest = style;
    while let Some(c) = rest.chars().next() {
        let found = WORDS.iter().filter(|(thai, _)| rest.starts_with(thai)).max_by_key(|(thai, _)| thai.len());
        if let Some((thai, english)) = found {
            push(&mut parts, &other);
            other.clear();
            push(&mut parts, english);
            rest = &rest[thai.len()..];
            continue;
        }
        if is_thai(&c.to_string()) || c == ',' {
            push(&mut parts, &other);
            other.clear();
        } else {
            other.push(c);
        }
        rest = &rest[c.len_utf8()..];
    }
    push(&mut parts, &other);
    if parts.is_empty() { "a natural, clear speaking voice".into() } else { parts.join(", ") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thai_descriptions_become_english() {
        assert_eq!(english("หญิงสาววัยยี่สิบ เสียงนุ่ม อบอุ่น พูดช้า"), "young woman, in their twenties, soft voice, warm, speaks slowly");
        assert_eq!(english("a deep calm male voice"), "a deep calm male voice");
        assert!(!is_thai(&english("นักรบหญิงที่ไม่มีใครรู้จัก")));
    }
}
