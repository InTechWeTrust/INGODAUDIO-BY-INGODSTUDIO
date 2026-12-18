# INGODAUDIO by INGODSTUDIO

[ภาษาไทย](README.md) · [Manual (English)](docs/MANUAL.en.md) · [คู่มือภาษาไทย](docs/MANUAL.th.md)

A local audio studio: everything runs on your own machine (Rust + Tauri 2 + Yew, no Python), from CPU-only PCs to strong GPUs.

![INGODAUDIO](docs/images/en-voices.png)

- 🎙 **Transcribe & subtitles**: Thai (OpenThai Edge, quick on a CPU) and 30 more languages (Qwen3-ASR) · SRT / VTT / TXT · speaker names (CAM++) matched to library characters
- 🥁 **Rhythm**: beats, downbeats, BPM, meter (Beat This!), hits, speech (Silero VAD) · markers for DaVinci Resolve (EDL) and INGODVDO
- 🗣 **Character voices**: design a voice from words / clone from a file (VoxCPM2) · Thai drama voice (Drama-3 Thai, you download it) · **one master voice per character** that other apps can read · every line heard back and checked
- 🎵 **Songs & BGM**: ACE-Step 1.5 XL SFT (songs with Thai lyrics, and BGM) · YuE2 (you download it)
- 💥 **Sound effects**: Stable Audio 3 Small-SFX (faster than real time on a CPU) / Medium
- ✂️ **Stems**: speech / music / effects out of a video (Bandit v2)
- 📚 **Library**: every file has a .json card (model, license, seed, consent, analysis) and `library-index.json` lists it all for other apps

All jobs share one queue and run one at a time, one model in memory, never loaded twice. The Models folder can be shared with INGODVDO.

## Download

Windows 10/11 x64: [INGODAUDIO_0.1.0_x64-setup.exe](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/latest) · Manual: [English](docs/MANUAL.en.md) · [ไทย](docs/MANUAL.th.md)

## Models

Every Hugging Face link and where each file goes: [manual, sections 7–8](docs/MANUAL.en.md#7-models-you-download-yourself-drama-3-yue2),
or press **Install** in ⚙ Settings & Models. Drama-3 and YuE2 are supported, but **you download them from their official pages and
put the files in place yourself**, as their owners' terms require.

## Build from source

Needs Rust (stable, 2024 edition), the `wasm32-unknown-unknown` target, `trunk`, `tauri-cli` 2 and FFmpeg.

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli
cargo test                                   # dry tests (no models needed)
cargo build -p ingodaudio-cli --release      # the ingodaudio command
cd src-tauri; cargo tauri build   # Windows installer (NSIS)
```

Real-file tests and measured times: [docs/TESTS.md](docs/TESTS.md) · plan and model choices: [docs/PLAN.md](docs/PLAN.md), [docs/MODELS.md](docs/MODELS.md) (Thai)

## Not in this version

Noise removal (DeepFilterNet3), vocal / instrumental split of songs, subtitle translation (GODO) · no voice conversion and no live captions in v1.

## License

The app: [Business Source License 1.1](LICENSE) · models and libraries: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Never use voice cloning to impersonate or deceive; clone only your own voice or a voice whose owner agreed.
