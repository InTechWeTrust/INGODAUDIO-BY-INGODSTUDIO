// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! The model catalog: one model family per job (scaled only by size), where each file lives under
//! the shared Models folder, where it comes from, its size and SHA-256, and its license.
//!
//! The app downloads only models whose license lets anyone pass them on with credit and puts no
//! condition of its own on the app (MIT, Apache-2.0). Every other model is `manual`: the person opens the link (the model's page, or the
//! file's direct link), downloads the files and puts them in the folder shown; the app only finds and
//! checks them. Drama-3 and YuE2 have no file links at all: their files come only from the owners'
//! pages, after the person accepts the terms.

use ingodaudio_contracts::{ModelEntry, ModelFile, Task};

/// Where our ONNX conversions are published (Beat This! ONNX, Bandit v2 ONNX), for people to download.
pub const RELEASE: &str = "https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/download/models-1";
/// Models whose license limits who may use them or carries its own conditions to whoever hands
/// them out: OpenThai Community License, Stability AI Community License + Gemma Terms, CC BY-SA
/// (Bandit v2 weights, share-alike). Drama-3 and YuE2 are manual as well.
pub const RESTRICTED: [&str; 4] = ["openthai-edge", "sa3-small-sfx", "sa3-medium", "bandit-v2"];
pub const AUDIOCPP_TAG: &str = "v0.9.8-mr3-acemusic";

fn hf(repo: &str, path: &str) -> String {
    format!("https://huggingface.co/{repo}/resolve/main/{path}")
}

fn file(path: &str, url: String, bytes: u64, sha256: &str) -> ModelFile {
    ModelFile { path: path.into(), url, bytes, sha256: sha256.into() }
}

#[allow(clippy::too_many_arguments)]
fn entry(
    id: &str,
    name: &str,
    task: Task,
    role: (&str, &str),
    runner: &str,
    license: (&str, &str),
    page: &str,
    files: Vec<ModelFile>,
    cpu: bool,
    min_vram_gb: f32,
) -> ModelEntry {
    ModelEntry {
        id: id.into(),
        name: name.into(),
        task: Some(task),
        role_th: role.0.into(),
        role_en: role.1.into(),
        runner: runner.into(),
        license: license.0.into(),
        license_url: license.1.into(),
        page: page.into(),
        files,
        manual: false,
        terms: None,
        cpu,
        min_vram_gb,
        installed: false,
        mismatched: Vec::new(),
    }
}

pub fn all() -> Vec<ModelEntry> {
    let openthai = "iapp/OpenThai2.1-ASR-Edge-20261205";
    let gguf = "audio-cpp/audio.cpp-gguf";
    let base = "ASR/OpenThai2.1-ASR-Edge-20261205/onnx";
    let mut list = vec![
        entry(
            "openthai-edge",
            "OpenThai2.1 ASR Edge",
            Task::Transcribe,
            ("ถอดเสียงภาษาไทย (CPU ทุกเครื่อง)", "Thai speech to text (any CPU)"),
            "onnx",
            ("OpenThai Community License 1.1 (free below USD 10M revenue)", "https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205/blob/main/LICENSE"),
            "https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205",
            vec![
                file(&format!("{base}/encoder.onnx"), hf(openthai, "onnx/encoder.onnx"), 115_283_854, "8a0ea0e3d1b840b69cbc2feeabbf00e11a7c15ca9acc5928b88788cdaa7917e1"),
                file(&format!("{base}/decoder_joint.onnx"), hf(openthai, "onnx/decoder_joint.onnx"), 25_941_828, "e6639872668e2707c9af28f59abca759940e5b5d308972df3fa077d25456c9e2"),
                file(&format!("{base}/frontend.npz"), hf(openthai, "onnx/frontend.npz"), 84_342, "905b756e42cb3209653588a3f2a35e0f54e7382dfc37c81154526c905742020a"),
                file(&format!("{base}/meta.json"), hf(openthai, "onnx/meta.json"), 441, ""),
                file(&format!("{base}/tokenizer.model"), hf(openthai, "onnx/tokenizer.model"), 41_929, "c822212df292d1f21ed12733a45e5c6dc646e9cb566026f88f47ec7827b6f3a6"),
            ],
            true,
            0.0,
        ),
        entry(
            "qwen3-asr",
            "Qwen3-ASR 1.7B (Q8_0 GGUF)",
            Task::Transcribe,
            ("ถอดเสียงภาษาอื่น 30 ภาษา + บอกภาษา", "Speech to text in 30 languages, finds the language"),
            "audiocpp:qwen3_asr",
            ("Apache-2.0", "https://raw.githubusercontent.com/QwenLM/Qwen3-ASR/main/LICENSE"),
            "https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/main/Qwen3-ASR-1.7B-GGUF",
            vec![file("ASR/Qwen3-ASR-1.7B-GGUF/qwen3-asr-1.7b-q8_0.gguf", hf(gguf, "Qwen3-ASR-1.7B-GGUF/qwen3-asr-1.7b-q8_0.gguf"), 2_473_017_600, "3bc2462eca3a3a8f56abcd860d0943ffdc0546547dde55a9d08589607d6f3936")],
            true,
            4.0,
        ),
        entry(
            "silero-vad",
            "Silero VAD v5",
            Task::Analyze,
            ("หาช่วงที่มีคนพูด", "Finds where people speak"),
            "onnx",
            ("MIT", "https://github.com/snakers4/silero-vad/blob/master/LICENSE"),
            "https://github.com/snakers4/silero-vad",
            vec![file("Audio/Silero-VAD/silero_vad.onnx", "https://github.com/snakers4/silero-vad/raw/master/src/silero_vad/data/silero_vad.onnx".into(), 2_204_103, "f6f4407b41e05e277e7f5cfd9b9ae957b1dfe763c6076a934734c0b448e09b31")],
            true,
            0.0,
        ),
        entry(
            "campp",
            "CAM++ zh_en (3D-Speaker)",
            Task::Analyze,
            ("ใครพูด / เสียงนี้ของตัวละครไหน / เสียงโคลนยังเหมือน Master ไหม", "Who speaks, which character a voice is, whether a clone still matches its master"),
            "onnx",
            ("Apache-2.0", "https://github.com/modelscope/3D-Speaker/blob/main/LICENSE"),
            "https://www.modelscope.cn/models/iic/speech_campplus_sv_zh_en_16k-common_advanced",
            vec![file(
                "Audio/CAMPlusPlus/3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx",
                "https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx".into(),
                28_281_165,
                "53cab20ba8f2eb2f6e2d89ecc18e88ef3222169b61b4419cbc13666744a4574b",
            )],
            true,
            0.0,
        ),
        entry(
            "beat-this",
            "Beat This! final0 (ONNX)",
            Task::Analyze,
            ("จับ beat / downbeat / BPM / จังหวะต่อห้อง", "Beats, downbeats, BPM and beats per bar"),
            "onnx",
            ("MIT", "https://github.com/CPJKU/beat_this/blob/main/LICENSE"),
            "https://github.com/CPJKU/beat_this",
            vec![file("Audio/Beat-This/beat_this_final0.onnx", format!("{RELEASE}/beat_this_final0.onnx"), 82_930_082, "64b45aa138940689cfa5d788ab225b01511dd046b96de4e12d4a92b27a6ac21b")],
            true,
            0.0,
        ),
        entry(
            "voxcpm2",
            "VoxCPM2 (Q8_0 GGUF)",
            Task::Voice,
            ("ออกแบบเสียง โคลนเสียง พูดหลายภาษา (CPU ได้ แต่ช้ากว่าเวลาจริง)", "Voice design, cloning, many languages (runs on CPU, slower than real time)"),
            "audiocpp:voxcpm2",
            ("Apache-2.0 (no impersonation or fraud)", "https://github.com/OpenBMB/VoxCPM/blob/main/LICENSE"),
            "https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/main/VoxCPM2-GGUF",
            vec![file("TTS/VoxCPM2/voxcpm2-q8_0.gguf", hf(gguf, "VoxCPM2-GGUF/voxcpm2-q8_0.gguf"), 2_955_007_488, "8df1faf274e1bdeedef1fd9ddd6aba6632536f66f2e080991d2352af35ceef72")],
            true,
            4.0,
        ),
        entry(
            "ace-step-xl-sft",
            "ACE-Step 1.5 XL SFT (Q8_0 DiT GGUF)",
            Task::Music,
            ("เพลงมีเนื้อร้อง และ BGM", "Songs with lyrics, and background music"),
            "audiocpp:ace_step",
            ("MIT", "https://github.com/ACE-Music/ACE-Step-1.5/blob/main/LICENSE"),
            "https://huggingface.co/ACE-Music/acestep-v15-xl-sft",
            vec![file("Audio/ACE-Step-1.5-XL-SFT-GGUF/ace-step-1.5-xl-sft-q8dit.gguf", hf("CaptainArni/audio.cpp-gguf", "ACE-Step1.5-GGUF/xl-sft-q8dit/ace-step-1.5-xl-sft-q8dit.gguf"), 10_710_562_816, "e33cc4507844073d6f34c29e7ea5d1468e3eea9313dab00363cc9c4b001b1604")],
            false,
            12.0,
        ),
        entry(
            "sa3-small-sfx",
            "Stable Audio 3 Small-SFX (Q8_0 GGUF)",
            Task::Sfx,
            ("เสียงเอฟเฟกต์ เร็วกว่าเวลาจริงแม้บน CPU", "Sound effects, faster than real time even on a CPU"),
            "audiocpp:stable_audio",
            ("Stability AI Community License (free below USD 1M revenue) + Gemma Terms", "https://stability.ai/license"),
            "https://huggingface.co/stabilityai/stable-audio-3-small-sfx",
            vec![file("Audio/Stable-Audio-3-Small-SFX-GGUF/stable-audio-3-small-sfx-q8_0.gguf", hf(gguf, "Stable-Audio-3-Small-SFX-GGUF/stable-audio-3-small-sfx-q8_0.gguf"), 1_683_576_512, "bfe435d2c5841868a7025433929ee250e51e491be369a279f341221539c71841")],
            true,
            3.0,
        ),
        entry(
            "sa3-medium",
            "Stable Audio 3 Medium (Q8_0 GGUF)",
            Task::Sfx,
            ("เสียงเอฟเฟกต์และบรรยากาศ คุณภาพสูงกว่า (การ์ดแรง)", "Higher quality effects and ambience (strong GPU)"),
            "audiocpp:stable_audio",
            ("Stability AI Community License (free below USD 1M revenue) + Gemma Terms", "https://stability.ai/license"),
            "https://huggingface.co/stabilityai/stable-audio-3-medium",
            vec![file("Audio/Stable-Audio-3-Medium-GGUF/stable-audio-3-medium-q8_0.gguf", hf(gguf, "Stable-Audio-3-Medium-GGUF/stable-audio-3-medium-q8_0.gguf"), 3_582_601_408, "d239eba564bd049b6fc0b103ee51cf179dc1a836ac7904c0d50088c6d45018a3")],
            true,
            6.0,
        ),
        entry(
            "bandit-v2",
            "Bandit v2 multi (ONNX)",
            Task::Separate,
            ("แยกเสียงพูด / ดนตรี / เอฟเฟกต์ ออกจากวิดีโอ", "Splits speech, music and effects out of a video"),
            "onnx",
            ("Weights CC BY-SA 4.0 (Watcharasupat et al.), code Apache-2.0", "https://zenodo.org/records/12701995"),
            "https://github.com/kwatcharasupat/bandit-v2",
            vec![file("Audio/bandit-v2-multi/bandit-v2-multi.onnx", format!("{RELEASE}/bandit-v2-multi.onnx"), 149_188_142, "319b6293f007e27b43026953ef80d88bb000cf52bbc5ffc382683c97445171e4")],
            true,
            0.0,
        ),
    ];
    // The person downloads these from the model page (owner's rule, 18 Dec 2026).
    let mut drama_any = entry(
        "drama3-thai-anygpu",
        "Drama-3 Thai [Any GPU]",
        Task::Voice,
        ("เสียงพูดไทยแบบละคร (การ์ด NVIDIA 4 GB ขึ้นไป)", "Thai drama speech (NVIDIA GPU, 4 GB and up)"),
        "drama3",
        ("Fish Audio Community License 1.0 · Built with Fish Audio", "https://huggingface.co/SanookAi/drama-3-thai/blob/main/LICENSE"),
        "https://huggingface.co/SanookAi/drama-3-thai",
        vec![file("TTS/drama-3-thai/drama3-thai-anygpu-4gb.gguf", String::new(), 3_277_342_656, "39e1737ff88b94686d64cedb5acf3002c355a381f0c51b373c3fbd0ec9bede43")],
        false,
        4.0,
    );
    drama_any.manual = true;
    drama_any.terms = Some("drama3".into());
    let mut drama_max = drama_any.clone();
    drama_max.id = "drama3-thai-max".into();
    drama_max.name = "Drama-3 Thai [Max]".into();
    drama_max.role_th = "เสียงพูดไทยแบบละคร คุณภาพสูงสุด (การ์ด NVIDIA 12 GB ขึ้นไป)".into();
    drama_max.role_en = "Thai drama speech, best quality (NVIDIA GPU, 12 GB and up)".into();
    drama_max.files = vec![file("TTS/drama-3-thai/drama3-thai-max-12gb.gguf", String::new(), 12_741_560_096, "edd6bf39c4b7e1b29d21dcf5ae6c7565a1a0c0db773a701743b4352db3e4985f")];
    drama_max.min_vram_gb = 12.0;
    let mut drama_runtime = drama_any.clone();
    drama_runtime.id = "drama3-runtime".into();
    drama_runtime.name = "Drama-3 runtime (audio.cpp V4 Any-GPU, CUDA)".into();
    drama_runtime.role_th = "ตัวรัน Drama-3 (แตก zip จากหน้าเดียวกันลงโฟลเดอร์ runtime พร้อม DLL CUDA 12)".into();
    drama_runtime.role_en = "Runs Drama-3 (unzip it from the same page into the runtime folder, with the CUDA 12 DLLs)".into();
    drama_runtime.license = "Apache-2.0 (ShugoAI audio.cpp); CUDA DLLs: NVIDIA EULA".into();
    drama_runtime.license_url = "https://github.com/0xShug0/audio.cpp/blob/main/LICENSE".into();
    drama_runtime.files = vec![file("TTS/drama-3-thai/runtime/audiocpp_server.exe", String::new(), 0, "")];
    drama_runtime.terms = None;
    let mut drama_fish = drama_any.clone();
    drama_fish.id = "drama3-fish".into();
    drama_fish.name = "Drama-3 (Fish Audio original)".into();
    drama_fish.role_th = "Drama-3 ต้นฉบับของ Fish Audio: ต้องแปลงเป็น GGUF เอง แล้ววางไฟล์ .gguf ในโฟลเดอร์".into();
    drama_fish.role_en = "Fish Audio's original Drama-3: convert it to GGUF yourself and put the .gguf in the folder".into();
    drama_fish.license_url = "https://huggingface.co/fishaudio/drama-3/blob/main/LICENSE".into();
    drama_fish.page = "https://huggingface.co/fishaudio/drama-3".into();
    drama_fish.files = vec![file("TTS/drama-3/drama-3.gguf", String::new(), 0, "")];
    drama_fish.min_vram_gb = 12.0;
    let mut yue = entry(
        "yue2",
        "YuE2 3B (Q8_0 GGUF)",
        Task::Music,
        ("เพลงมีเนื้อร้อง (ตัวเลือกเสริม ใช้ในฐานะบุคคลเท่านั้น)", "Songs with lyrics (optional; individuals only)"),
        "audiocpp:yue2",
        ("Weights CC BY-NC 4.0 + individual creator permission (companies need a license)", "https://github.com/multimodal-art-projection/YuE/blob/main/MODEL_LICENSE"),
        "https://huggingface.co/audio-cpp/Yue2-3B-GGUF",
        vec![
            file("Audio/YuE2-3B-GGUF/yue2-3b-q8_0.gguf", String::new(), 4_264_195_616, "52be345b5155bf9ef0b2411e7df8d1d2b8e13b6d977a2f70c35612ec69b1f591"),
            file("Audio/YuE2-3B-GGUF/yue2-vae-f16.gguf", String::new(), 265_218_656, "d4f4a05d8f291ae820cd1e43609da3fa91b56465810091a2b08c3350b751719d"),
            file("Audio/YuE2-3B-GGUF/sidecars/yue2-model-config.json", String::new(), 0, ""),
            file("Audio/YuE2-3B-GGUF/sidecars/yue2-generation-config.json", String::new(), 0, ""),
            file("Audio/YuE2-3B-GGUF/sidecars/yue2-qwen.tiktoken", String::new(), 0, ""),
            file("Audio/YuE2-3B-GGUF/sidecars/yue2-vae-config.json", String::new(), 0, ""),
        ],
        false,
        8.0,
    );
    yue.manual = true;
    yue.terms = Some("yue2".into());
    // Licenses with their own conditions (revenue caps, registration): the person downloads these.
    for model in list.iter_mut().filter(|m| RESTRICTED.contains(&m.id.as_str())) {
        model.manual = true;
    }
    list.extend([drama_any, drama_max, drama_runtime, drama_fish, yue]);
    list
}

pub fn get(id: &str) -> Option<ModelEntry> {
    all().into_iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_only_open_licenses_are_downloaded_by_the_app() {
        let list = all();
        let mut ids: Vec<_> = list.iter().map(|m| m.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), list.len());
        for model in &list {
            assert!(model.page.starts_with("https://"), "{}", model.id);
            let open = ["MIT", "Apache-2.0"].iter().any(|l| model.license.starts_with(l));
            if model.manual {
                assert!(model.files.iter().all(|f| f.url.is_empty() || f.url.starts_with("https://")), "{}", model.id);
                if model.terms.is_some() {
                    assert!(model.files.iter().all(|f| f.url.is_empty()), "{} only from its owner's page", model.id);
                }
            } else {
                assert!(open, "{} is downloaded by the app but its license is {}", model.id, model.license);
                assert!(model.files.iter().all(|f| f.url.starts_with("https://")), "{}", model.id);
            }
        }
    }
}
