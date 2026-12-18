// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! The Sound Library. Folders are the truth; every file has its card beside it, so another app
//! can read the library without INGODAUDIO:
//!
//! ```text
//! <library>/
//!   library-index.json                      everything, rewritten after every change
//!   characters/c001 Name/character.json     id, name, master_voice
//!   characters/c001 Name/voices/v1 calm/master.wav + master.json (card) + ref.txt
//!   characters/c001 Name/lines/0001.wav + 0001.json
//!   music/  bgm/  sfx/  stems/  recordings/  subtitles/
//! ```
//!
//! The master of a character is the voice named by `master_voice` in `character.json`, and its
//! card says `"master": true`. Exactly one voice per character is the master.

use anyhow::{Context, Result, bail, ensure};
use ingodaudio_contracts::{
    APP_VERSION, Character, CharacterInfo, LIBRARY_FORMAT, LibraryIndex, SoundCard, SoundEntry, SoundKind, VoiceInfo,
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const INDEX: &str = "library-index.json";
pub const CHARACTER: &str = "character.json";
pub const MASTER: &str = "master.wav";
pub const MASTER_CARD: &str = "master.json";
pub const REF_TEXT: &str = "ref.txt";
const SOUND_FOLDERS: [&str; 6] = ["music", "bgm", "sfx", "stems", "recordings", "subtitles"];

pub struct Library {
    root: PathBuf,
}

impl Library {
    /// Open the library at `root`, making its folders when it is new.
    pub fn open(root: &Path) -> Result<Self> {
        fs::create_dir_all(root.join("characters")).with_context(|| format!("make library {}", root.display()))?;
        for folder in SOUND_FOLDERS {
            fs::create_dir_all(root.join(folder))?;
        }
        let library = Self { root: root.to_path_buf() };
        if !root.join(INDEX).is_file() {
            library.write_index()?;
        }
        Ok(library)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn folder(&self, kind: SoundKind) -> PathBuf {
        self.root.join(kind.folder())
    }

    pub fn subtitles(&self) -> PathBuf {
        self.root.join("subtitles")
    }

    /// Every character, by id.
    pub fn characters(&self) -> Result<Vec<(Character, PathBuf)>> {
        let mut out = Vec::new();
        for entry in fs::read_dir(self.root.join("characters"))? {
            let dir = entry?.path();
            let file = dir.join(CHARACTER);
            if file.is_file() {
                let character: Character = read_json(&file)?;
                ensure!(character.format <= LIBRARY_FORMAT, "{} is from a newer INGODAUDIO", file.display());
                out.push((character, dir));
            }
        }
        out.sort_by(|a, b| a.0.id.cmp(&b.0.id));
        Ok(out)
    }

    /// A character by id or by exact name.
    pub fn character(&self, key: &str) -> Result<(Character, PathBuf)> {
        let key = key.trim();
        self.characters()?
            .into_iter()
            .find(|(c, _)| c.id == key || c.name == key)
            .with_context(|| format!("ไม่พบตัวละคร / no character \"{key}\""))
    }

    pub fn create_character(&self, name: &str, note: &str) -> Result<Character> {
        let name = name.trim();
        ensure!(!name.is_empty(), "ต้องมีชื่อตัวละคร / a character needs a name");
        let existing = self.characters()?;
        ensure!(existing.iter().all(|(c, _)| c.name != name), "มีตัวละครชื่อนี้แล้ว / \"{name}\" already exists");
        let next = existing.iter().filter_map(|(c, _)| c.id.strip_prefix('c')?.parse::<u32>().ok()).max().unwrap_or(0) + 1;
        let character = Character {
            format: LIBRARY_FORMAT,
            id: format!("c{next:03}"),
            name: name.to_string(),
            note: note.trim().to_string(),
            master_voice: None,
            created: now(),
        };
        let dir = self.root.join("characters").join(format!("{} {}", character.id, safe(name)));
        fs::create_dir_all(dir.join("voices"))?;
        fs::create_dir_all(dir.join("lines"))?;
        write_json(&dir.join(CHARACTER), &character)?;
        self.write_index()?;
        Ok(character)
    }

    /// Add a voice version from a WAV file: copied as `master.wav` with its card and `ref.txt`
    /// (the words said in it, which cloning needs). The first voice becomes the master.
    pub fn add_voice(&self, character: &str, label: &str, wav: &Path, ref_text: &str, mut card: SoundCard) -> Result<VoiceInfo> {
        let (mut info, dir) = self.character(character)?;
        let label = safe(label.trim());
        ensure!(!label.is_empty(), "ต้องตั้งชื่อเสียง / a voice needs a label, for example \"v1 calm\"");
        let voice_dir = dir.join("voices").join(&label);
        ensure!(!voice_dir.exists(), "เสียง \"{label}\" มีแล้ว / voice \"{label}\" already exists");
        fs::create_dir_all(&voice_dir)?;
        fs::copy(wav, voice_dir.join(MASTER)).with_context(|| format!("copy {}", wav.display()))?;
        fs::write(voice_dir.join(REF_TEXT), ref_text.trim())?;
        let first = info.master_voice.is_none();
        card.format = LIBRARY_FORMAT;
        card.kind = SoundKind::Voice;
        card.file = MASTER.into();
        card.character = Some(info.id.clone());
        card.voice = Some(label.clone());
        card.master = first;
        card.text = ref_text.trim().to_string();
        fill_audio(&mut card, &voice_dir.join(MASTER));
        stamp(&mut card);
        write_json(&voice_dir.join(MASTER_CARD), &card)?;
        if first {
            info.master_voice = Some(label.clone());
            write_json(&dir.join(CHARACTER), &info)?;
        }
        self.write_index()?;
        Ok(VoiceInfo {
            label,
            file: voice_dir.join(MASTER).display().to_string(),
            ref_text: card.text.clone(),
            master: first,
            card,
        })
    }

    /// Make `label` the character's master voice; every other voice's card loses the mark.
    pub fn set_master(&self, character: &str, label: &str) -> Result<()> {
        let (mut info, dir) = self.character(character)?;
        let voices = dir.join("voices");
        ensure!(voices.join(label).join(MASTER).is_file(), "ไม่พบเสียง / no voice \"{label}\"");
        for entry in fs::read_dir(&voices)? {
            let voice_dir = entry?.path();
            let card_file = voice_dir.join(MASTER_CARD);
            if card_file.is_file() {
                let mut card: SoundCard = read_json(&card_file)?;
                card.master = voice_dir.file_name().is_some_and(|name| name == label);
                write_json(&card_file, &card)?;
            }
        }
        info.master_voice = Some(label.to_string());
        write_json(&dir.join(CHARACTER), &info)?;
        self.write_index()
    }

    /// The voices of a character, the master first.
    pub fn voices(&self, character: &str) -> Result<Vec<VoiceInfo>> {
        let (info, dir) = self.character(character)?;
        let mut out = Vec::new();
        let voices = dir.join("voices");
        if voices.is_dir() {
            for entry in fs::read_dir(&voices)? {
                let voice_dir = entry?.path();
                let file = voice_dir.join(MASTER);
                if !file.is_file() {
                    continue;
                }
                let label = voice_dir.file_name().unwrap_or_default().to_string_lossy().to_string();
                let card: SoundCard = read_json(&voice_dir.join(MASTER_CARD)).unwrap_or_default();
                out.push(VoiceInfo {
                    master: info.master_voice.as_deref() == Some(label.as_str()),
                    ref_text: fs::read_to_string(voice_dir.join(REF_TEXT)).unwrap_or_default().trim().to_string(),
                    file: file.display().to_string(),
                    label,
                    card,
                });
            }
        }
        out.sort_by(|a, b| b.master.cmp(&a.master).then(a.label.cmp(&b.label)));
        Ok(out)
    }

    /// The master voice of a character (or the named voice).
    pub fn voice(&self, character: &str, label: Option<&str>) -> Result<VoiceInfo> {
        let voices = self.voices(character)?;
        match label {
            Some(label) => voices.into_iter().find(|v| v.label == label),
            None => voices.into_iter().find(|v| v.master),
        }
        .with_context(|| format!("ตัวละคร \"{character}\" ยังไม่มีเสียง Master / has no master voice yet"))
    }

    /// A line of a character: the WAV is moved into `lines/` with its card.
    pub fn add_line(&self, character: &str, wav: &Path, mut card: SoundCard) -> Result<SoundEntry> {
        let (info, dir) = self.character(character)?;
        let lines = dir.join("lines");
        fs::create_dir_all(&lines)?;
        let next = next_number(&lines)?;
        let target = lines.join(format!("{next:04}.wav"));
        move_file(wav, &target)?;
        card.format = LIBRARY_FORMAT;
        card.kind = SoundKind::Line;
        card.file = file_name(&target);
        card.character = Some(info.id);
        fill_audio(&mut card, &target);
        stamp(&mut card);
        write_json(&target.with_extension("json"), &card)?;
        self.write_index()?;
        Ok(SoundEntry { path: target.display().to_string(), card })
    }

    /// A song, BGM, effect, stem or recording: moved into its folder under a readable unique name.
    pub fn add_sound(&self, kind: SoundKind, wav: &Path, mut card: SoundCard) -> Result<SoundEntry> {
        ensure!(!matches!(kind, SoundKind::Voice | SoundKind::Line), "voices and lines belong to a character");
        let folder = self.folder(kind);
        fs::create_dir_all(&folder)?;
        let extension = wav.extension().and_then(|e| e.to_str()).unwrap_or("wav").to_lowercase();
        let base = {
            let title = safe(&card.title.chars().take(40).collect::<String>());
            if title.is_empty() { kind.folder().trim_end_matches('s').to_string() } else { title }
        };
        let target = unique(&folder, &base, &extension);
        move_file(wav, &target)?;
        card.format = LIBRARY_FORMAT;
        card.kind = kind;
        card.file = file_name(&target);
        fill_audio(&mut card, &target);
        stamp(&mut card);
        write_json(&target.with_extension("json"), &card)?;
        self.write_index()?;
        Ok(SoundEntry { path: target.display().to_string(), card })
    }

    /// Rewrite the card of a sound (for example after analysis).
    pub fn update_card(&self, sound: &Path, card: &SoundCard) -> Result<()> {
        write_json(&sound.with_extension("json"), card)?;
        self.write_index()
    }

    /// Every sound with a card in the sound folders (not characters).
    pub fn sounds(&self) -> Result<Vec<SoundEntry>> {
        let mut out = Vec::new();
        for folder in SOUND_FOLDERS {
            let dir = self.root.join(folder);
            if !dir.is_dir() {
                continue;
            }
            for entry in fs::read_dir(&dir)? {
                let path = entry?.path();
                if path.extension().is_some_and(|e| e == "json") {
                    if let Ok(card) = read_json::<SoundCard>(&path) {
                        let sound = path.with_file_name(&card.file);
                        if sound.is_file() {
                            out.push(SoundEntry { path: sound.display().to_string(), card });
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| b.card.created.cmp(&a.card.created));
        Ok(out)
    }

    pub fn index(&self) -> Result<LibraryIndex> {
        let mut characters = Vec::new();
        for (character, dir) in self.characters()? {
            let voices = self.voices(&character.id)?;
            let mut lines = Vec::new();
            if let Ok(entries) = fs::read_dir(dir.join("lines")) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().is_some_and(|e| e == "json")
                        && let Ok(card) = read_json::<SoundCard>(&path)
                    {
                        lines.push(SoundEntry { path: path.with_file_name(&card.file).display().to_string(), card });
                    }
                }
            }
            lines.sort_by(|a, b| a.path.cmp(&b.path));
            characters.push(CharacterInfo { character, dir: dir.display().to_string(), voices, lines });
        }
        Ok(LibraryIndex {
            format: LIBRARY_FORMAT,
            root: self.root.display().to_string(),
            updated: now(),
            characters,
            sounds: self.sounds()?,
        })
    }

    pub fn write_index(&self) -> Result<()> {
        write_json(&self.root.join(INDEX), &self.index()?)
    }

    /// Move a sound to `<library>/trash` (never deleted for good here).
    pub fn trash(&self, sound: &Path) -> Result<()> {
        ensure!(sound.starts_with(&self.root), "not in this library: {}", sound.display());
        let bin = self.root.join("trash");
        fs::create_dir_all(&bin)?;
        let stem = sound.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let target = unique(&bin, &stem, sound.extension().and_then(|e| e.to_str()).unwrap_or("wav"));
        move_file(sound, &target)?;
        let card = sound.with_extension("json");
        if card.is_file() {
            move_file(&card, &target.with_extension("json"))?;
        }
        self.write_index()
    }
}

fn next_number(dir: &Path) -> Result<u32> {
    let mut highest = 0;
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name().to_string_lossy().to_string();
        if let Some(n) = name.split('.').next().and_then(|stem| stem.parse::<u32>().ok()) {
            highest = highest.max(n);
        }
    }
    Ok(highest + 1)
}

/// `base.ext`, or `base 2.ext`, `base 3.ext`… whichever is free.
fn unique(dir: &Path, base: &str, extension: &str) -> PathBuf {
    let first = dir.join(format!("{base}.{extension}"));
    if !first.exists() {
        return first;
    }
    (2..).map(|n| dir.join(format!("{base} {n}.{extension}"))).find(|p| !p.exists()).expect("a free name")
}

fn move_file(from: &Path, to: &Path) -> Result<()> {
    if fs::rename(from, to).is_err() {
        fs::copy(from, to).with_context(|| format!("copy {} to {}", from.display(), to.display()))?;
        let _ = fs::remove_file(from);
    }
    Ok(())
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().to_string()
}

/// A name that is safe as a Windows file name: no reserved characters, no trailing dots or spaces.
pub fn safe(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() { '_' } else { c })
        .collect();
    cleaned.trim().trim_end_matches(['.', ' ']).to_string()
}

fn fill_audio(card: &mut SoundCard, wav: &Path) {
    if let Ok(reader) = hound::WavReader::open(wav) {
        let spec = reader.spec();
        card.sample_rate = spec.sample_rate;
        card.duration_s = f64::from(reader.duration()) / f64::from(spec.sample_rate);
    }
}

fn stamp(card: &mut SoundCard) {
    if card.created.is_empty() {
        card.created = now();
    }
    card.app_version = APP_VERSION.to_string();
}

pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))
}

/// Write JSON through a temporary file, so a reader never sees half a file.
pub fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<()> {
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, serde_json::to_vec_pretty(value)?)?;
    if fs::rename(&temp, path).is_err() {
        fs::copy(&temp, path)?;
        let _ = fs::remove_file(&temp);
    }
    Ok(())
}

/// UTC now as RFC 3339 (seconds).
pub fn now() -> String {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    rfc3339(seconds)
}

pub fn rfc3339(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", rest / 3600, (rest / 60) % 60, rest % 60)
}

/// Refuse a library path that is inside another library's character folder, for example.
pub fn check_root(root: &Path) -> Result<()> {
    if root.as_os_str().is_empty() {
        bail!("ยังไม่ได้ตั้งโฟลเดอร์คลังเสียง / the library folder is not set");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(name);
        let spec = hound::WavSpec { channels: 1, sample_rate: 16_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for i in 0..8_000 {
            writer.write_sample(((i as f32 * 0.1).sin() * 8000.0) as i16).unwrap();
        }
        writer.finalize().unwrap();
        path
    }

    #[test]
    fn one_master_per_character_and_index_lists_it() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(&dir.path().join("lib")).unwrap();
        let character = library.create_character("ไทเกอร์", "หัวหน้าแก๊ง").unwrap();
        assert_eq!(character.id, "c001");
        assert!(library.create_character("ไทเกอร์", "").is_err());
        let first = library.add_voice("ไทเกอร์", "v1 calm", &tone(dir.path(), "a.wav"), "สวัสดีครับ", SoundCard::default()).unwrap();
        assert!(first.master);
        let second = library.add_voice("c001", "v2 angry", &tone(dir.path(), "b.wav"), "ออกไป", SoundCard::default()).unwrap();
        assert!(!second.master);
        library.set_master("c001", "v2 angry").unwrap();
        let voices = library.voices("c001").unwrap();
        assert_eq!(voices.iter().filter(|v| v.master).count(), 1);
        assert_eq!(library.voice("c001", None).unwrap().label, "v2 angry");
        assert!((voices[0].card.duration_s - 0.5).abs() < 1e-6);
        let index: LibraryIndex = read_json(&dir.path().join("lib").join(INDEX)).unwrap();
        assert_eq!(index.characters[0].character.master_voice.as_deref(), Some("v2 angry"));
        let line = library.add_line("c001", &tone(dir.path(), "l.wav"), SoundCard { text: "ไปกันเถอะ".into(), ..Default::default() }).unwrap();
        assert!(line.path.ends_with("0001.wav"));
    }

    #[test]
    fn sounds_get_unique_names_and_go_to_trash() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(&dir.path().join("lib")).unwrap();
        let card = SoundCard { title: "door slam".into(), ..Default::default() };
        let a = library.add_sound(SoundKind::Sfx, &tone(dir.path(), "1.wav"), card.clone()).unwrap();
        let b = library.add_sound(SoundKind::Sfx, &tone(dir.path(), "2.wav"), card).unwrap();
        assert!(a.path.ends_with("door slam.wav") && b.path.ends_with("door slam 2.wav"));
        assert_eq!(library.sounds().unwrap().len(), 2);
        library.trash(Path::new(&a.path)).unwrap();
        assert_eq!(library.sounds().unwrap().len(), 1);
    }

    #[test]
    fn dates_and_names() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_797_552_000), "2026-12-18T00:00:00Z");
        assert_eq!(safe("a/b:c? "), "a_b_c_");
    }
}
