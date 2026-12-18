// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Which catalog models are on disk, installing the ones the app may download (with resume and a
//! SHA-256 check), and checking the ones the person put there by hand. A model on disk is found by
//! its path under the Models folder, so models INGODVDO already has are used in place, never twice.

use crate::{Engine, catalog};
use anyhow::{Context, Result, bail, ensure};
use ingodaudio_contracts::ModelEntry;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

/// The catalog with what is installed. Sizes are compared; hashes only by [`verify`].
pub fn list(engine: &Engine) -> Vec<ModelEntry> {
    let root = engine.models_root();
    let mut out = catalog::all();
    for model in &mut out {
        let mut installed = true;
        for file in &model.files {
            match fs::metadata(root.join(&file.path)) {
                Ok(meta) if meta.is_file() => {
                    if file.bytes > 0 && meta.len() != file.bytes {
                        model.mismatched.push(file.path.clone());
                    }
                }
                _ => installed = false,
            }
        }
        model.installed = installed;
    }
    out
}

pub fn installed(engine: &Engine, id: &str) -> bool {
    list(engine).iter().any(|m| m.id == id && m.installed)
}

/// Hash every file of a model; names the files that differ from the tested ones.
pub fn verify(engine: &Engine, id: &str) -> Result<Vec<String>> {
    let model = catalog::get(id).with_context(|| format!("unknown model {id}"))?;
    let mut differ = Vec::new();
    for file in &model.files {
        if file.sha256.is_empty() {
            continue;
        }
        let path = engine.models_root().join(&file.path);
        ensure!(path.is_file(), "ไม่พบไฟล์ / missing {}", path.display());
        if sha256(&path)? != file.sha256 {
            differ.push(file.path.clone());
        }
    }
    Ok(differ)
}

/// Where each file of a model comes from and where it goes: (link, target path). The link is the
/// file's direct link, or the model's page when the file has none (Drama-3, YuE2).
pub fn links(engine: &Engine, id: &str) -> Result<Vec<(String, PathBuf)>> {
    let model = catalog::get(id).with_context(|| format!("unknown model {id}"))?;
    Ok(model
        .files
        .iter()
        .map(|f| (if f.url.is_empty() { model.page.clone() } else { f.url.clone() }, engine.models_root().join(&f.path)))
        .collect())
}

/// Download a model whose license lets the app pass it on. Manual models are refused, with the links
/// to download them and the paths to put them in.
pub fn install(engine: &Engine, id: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<()> {
    let model = catalog::get(id).with_context(|| format!("unknown model {id}"))?;
    if model.manual {
        let lines: Vec<String> = links(engine, id)?.iter().map(|(link, path)| format!("  {link}\n    → {}", path.display())).collect();
        bail!(
            "แอปไม่โหลด {} ให้ (ไลเซนส์ไม่อนุญาตให้เราแจก) โหลดเองแล้ววางไฟล์ตามนี้ / the app does not download {} (its license does not let us hand it out); download it yourself and put the files here:\n{}",
            model.name,
            model.name,
            lines.join("\n")
        );
    }
    let total: u64 = model.files.iter().map(|f| f.bytes).sum();
    let mut done = 0;
    for file in &model.files {
        let path = engine.models_root().join(&file.path);
        if path.is_file() && fs::metadata(&path)?.len() == file.bytes {
            done += file.bytes;
            continue;
        }
        let before = done;
        download(&file.url, &path, file.bytes, &file.sha256, &mut |got, _| progress(before + got, total))?;
        done += file.bytes;
    }
    Ok(())
}

/// Download `url` to `target` through `target.part` (resumed when it is there), check the size and
/// the SHA-256 when known, then move it into place.
pub fn download(url: &str, target: &Path, bytes: u64, sha: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let part = target.with_extension(format!("{}.part", target.extension().and_then(|e| e.to_str()).unwrap_or("")));
    let have = fs::metadata(&part).map_or(0, |m| m.len());
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .timeout(None)
        .user_agent(concat!("INGODAUDIO/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let mut request = client.get(url);
    if have > 0 {
        request = request.header("Range", format!("bytes={have}-"));
    }
    let mut reply = request.send().with_context(|| format!("download {url}"))?;
    let status = reply.status();
    ensure!(status.is_success(), "HTTP {status} {url}");
    let resumed = status.as_u16() == 206;
    let mut out = fs::OpenOptions::new().create(true).append(resumed).write(true).truncate(!resumed).open(&part)?;
    let mut got = if resumed { have } else { 0 };
    let total = if bytes > 0 { bytes } else { reply.content_length().unwrap_or(0) + got };
    let mut buffer = vec![0_u8; 1 << 20];
    loop {
        let read = reply.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        out.write_all(&buffer[..read])?;
        got += read as u64;
        progress(got, total);
    }
    out.flush()?;
    drop(out);
    if bytes > 0 {
        ensure!(got == bytes, "{url}: got {got} bytes, expected {bytes}");
    }
    if !sha.is_empty() {
        let found = sha256(&part)?;
        if found != sha {
            let _ = fs::remove_file(&part);
            bail!("{url}: SHA-256 {found} is not {sha}");
        }
    }
    fs::rename(&part, target)?;
    Ok(())
}

pub fn sha256(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 20];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_finds_files_by_path_and_flags_wrong_sizes() {
        let dir = tempfile::tempdir().unwrap();
        let mut engine = Engine::load(Some(&dir.path().join("s.json"))).unwrap();
        engine.settings.models_root = dir.path().display().to_string();
        let vad = dir.path().join("Audio/Silero-VAD/silero_vad.onnx");
        fs::create_dir_all(vad.parent().unwrap()).unwrap();
        fs::write(&vad, b"short").unwrap();
        let list = list(&engine);
        let found = list.iter().find(|m| m.id == "silero-vad").unwrap();
        assert!(found.installed);
        assert_eq!(found.mismatched.len(), 1);
        assert!(!list.iter().find(|m| m.id == "voxcpm2").unwrap().installed);
        assert!(install(&engine, "yue2", &mut |_, _| {}).is_err());
    }

    #[test]
    fn sha_of_a_known_string() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        fs::write(&path, b"abc").unwrap();
        assert_eq!(sha256(&path).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
