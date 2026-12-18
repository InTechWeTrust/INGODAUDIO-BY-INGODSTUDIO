# Third-party notices

INGODAUDIO's own code is under the Business Source License 1.1 (see `LICENSE`). The installer ships **no model weights**: each
person downloads each model and accepts its license with its owner. The app's Install button fetches only MIT and Apache-2.0
models from their sources. Models whose license carries its own conditions (OpenThai, Stable Audio, Bandit v2, Drama-3, YuE2) are
never downloaded or handed out by the app: the person downloads them from the source. The parts below keep their own licenses.

## Models

| Model | Owner | License | Notes |
|---|---|---|---|
| OpenThai2.1 ASR Edge | iApp Technology | OpenThai Community License 1.1 | Download it yourself. Free below USD 10M yearly revenue. "Based on OpenThai2.1 ASR Edge by iApp Technology." |
| Qwen3-ASR 1.7B | Alibaba Qwen team | Apache-2.0 | GGUF by the audio.cpp project |
| Silero VAD v5 | Silero Team | MIT | |
| CAM++ zh_en (3D-Speaker) | Alibaba DAMO / 3D-Speaker | Apache-2.0 | ONNX export by sherpa-onnx (k2-fsa) |
| Beat This! | Foscarin, Schlüter, Widmer (CPJKU) | MIT | ONNX export of `final0` by INGODSTUDIO, released as `models-1` |
| VoxCPM2 | OpenBMB | Apache-2.0 | The model card forbids impersonation and fraud |
| ACE-Step 1.5 XL SFT | ACE-Music / ACE Studio + StepFun | MIT | Q8 DiT GGUF by CaptainArni |
| Stable Audio 3 Small-SFX / Medium | Stability AI | Stability AI Community License + Gemma Terms of Use | Download it yourself. Free below USD 1M yearly revenue; register for commercial use. Powered by Stability AI |
| Bandit v2 | Karn N. Watcharasupat et al. | Weights CC BY-SA 4.0, code Apache-2.0 | Download it yourself. ONNX export by INGODSTUDIO, released as `models-1` under CC BY-SA 4.0 |
| Drama-3, Drama-3 Thai | Fish Audio / SanookAi | Fish Audio Community License 1.0 | Not downloaded by the app. Built with Fish Audio |
| YuE2 3B | Multimodal Art Projection (m-a-p) | Weights CC BY-NC 4.0 + individual creator permission | Not downloaded by the app. Companies need their own license |

## Programs and libraries

| Part | License |
|---|---|
| audio.cpp (ShugoAI, `v0.9.8-mr3-acemusic`, downloaded by the app) | Apache-2.0 |
| Drama-3 runtime (ShugoAI audio.cpp V4 build) | Apache-2.0; its CUDA DLLs: NVIDIA EULA |
| ONNX Runtime (via the `ort` crate) | MIT |
| FFmpeg (installed by the user) | LGPL-2.1+ / GPL depending on the build |
| Anuphan, Mali fonts (Cadson Demak) | SIL Open Font License 1.1 (texts in `ui/fonts/`) |
| Tauri, Yew, serde, reqwest, hound, realfft, zip, sha2, clap and the other Rust crates in `Cargo.lock` | MIT and/or Apache-2.0 |

## Brand

The INGODSTUDIO logo, the GODO mascot and the app icon belong to INGODSTUDIO. They are not covered by the source license; do not use them for other products.
