# INGODAUDIO · v0.1.0

![INGOD Studio](docs/images/banner.png)

> **ภาษาไทยอยู่ด้านบน ฉบับภาษาอังกฤษอยู่ด้านล่าง → [English version below](#english)**

<a id="thai"></a>

## ภาษาไทย

**สตูดิโอเสียงที่รันในเครื่องตัวเองทั้งหมด** (Rust + Tauri 2 + Yew ไม่ใช้ Python) ใช้ได้ตั้งแต่เครื่องที่มีแค่ CPU ถึงการ์ดจอแรงๆ

- 🎙 **ถอดเสียง & ซับ**: ไทย (OpenThai Edge, เร็วบน CPU) และอีก 30 ภาษา (Qwen3-ASR) · SRT / VTT / TXT · ชื่อผู้พูด (CAM++) จับคู่กับตัวละครในคลัง
- 🥁 **จับจังหวะ**: beat, downbeat, BPM, จังหวะต่อห้อง (Beat This!), จุดกระแทก, ช่วงพูด (Silero VAD) · ส่ง marker ไป DaVinci Resolve (EDL) และ INGODVDO
- 🗣 **เสียงตัวละคร**: ออกแบบเสียงจากคำบรรยาย / โคลนจากไฟล์ (VoxCPM2) · เสียงไทยแบบละคร (Drama-3 Thai, ผู้ใช้โหลดเอง) · **ตัวละครละหนึ่งเสียง Master** ที่แอปอื่นอ่านได้ · ถอดกลับมาตรวจคำทุกบรรทัด
- 🎵 **เพลง & BGM**: ACE-Step 1.5 XL SFT (เพลงมีเนื้อร้องไทยได้ และ BGM) · YuE2 (ผู้ใช้โหลดเอง)
- 💥 **SFX**: Stable Audio 3 Small-SFX (เร็วกว่าเวลาจริงบน CPU) / Medium
- ✂️ **แยกเสียง**: พูด / ดนตรี / เอฟเฟกต์ ออกจากวิดีโอ (Bandit v2)
- 📚 **คลังเสียง**: ทุกไฟล์มีบัตร .json (โมเดล ไลเซนส์ seed การยินยอม ผลวิเคราะห์) และ `library-index.json` ให้แอปอื่นใช้

งานทั้งหมดเข้าคิวเดียว ทำทีละงาน โมเดลอยู่ในหน่วยความจำทีละตัว ไม่โหลดซ้ำ โฟลเดอร์ Models ใช้ร่วมกับ INGODVDO ได้

### ⬇ ดาวน์โหลด

#### [**INGODAUDIO_x64-setup.exe · รุ่นล่าสุด**](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/latest/download/INGODAUDIO_x64-setup.exe) · Windows 10/11 64-bit · ~17 MB

#### 📘 คู่มือ: [ภาษาไทย](docs/MANUAL.th.md) · [English](docs/MANUAL.en.md)

| | |
| --- | --- |
| ตัวติดตั้ง | ราว 17 MB ตัวโปรแกรมเปล่า **ไม่มีโมเดล แอปไม่แจกโมเดล** (ดูหัวข้อโมเดลด้านล่าง) ติดตั้งให้ผู้ใช้คนเดียว ไม่ต้องสิทธิ์แอดมิน มีคำสั่ง `ingodaudio.exe` มาด้วย |
| ก่อนใช้ | ติดตั้ง FFmpeg แล้วกด **ติดตั้ง audio.cpp (58 MB)** และโมเดลที่ต้องใช้ในหน้า ⚙ ตั้งค่า & โมเดล |
| SmartScreen | ตัวติดตั้งยังไม่ได้เซ็นรับรอง ถ้า Windows เตือนให้กด More info → Run anyway |
| ทุกรุ่น | [Releases](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases) (มี SHA-256 ในหน้า release) |

### ภาพหน้าจอ

| ถอดเสียง & ซับ | เสียงตัวละคร |
| --- | --- |
| ![](docs/images/th-transcribe.png) | ![](docs/images/th-voices.png) |
| **เพลง & BGM** | **คลังเสียง** |
| ![](docs/images/th-music.png) | ![](docs/images/th-library.png) |

### 🧠 โมเดล: แอปไม่แจกโมเดล ผู้ใช้โหลดเอง

> **ตัวติดตั้งไม่มีโมเดลใดๆ อยู่ข้างใน** และ INGODSTUDIO ไม่ได้แจกจ่ายโมเดลของผู้อื่น โมเดลทุกตัวเป็นของเจ้าของเดิมและอยู่ใต้ไลเซนส์ของเจ้าของนั้น
> ผู้ใช้เป็นคนเลือกโหลดเอง และต้องอ่านและยอมรับไลเซนส์ของแต่ละโมเดลเองก่อนใช้

| กลุ่ม | โมเดล | วิธีได้มา |
| --- | --- | --- |
| โหลดเองเท่านั้น | **YuE2 3B** (CC BY-NC 4.0 + ขออนุญาตผู้สร้าง), **Drama-3 / Drama-3 Thai** (Fish Audio Community License) | แอป **ไม่โหลดให้** กดปุ่ม *หน้าดาวน์โหลด* ในแอป ไปโหลดจากหน้าทางการ แล้ววางไฟล์ในโฟลเดอร์เองตาม[คู่มือ ข้อ 7](docs/MANUAL.th.md#7-โมเดลที่ต้องโหลดเอง-drama-3-yue2) และต้องติ๊กยอมรับเงื่อนไขในหน้าตั้งค่า |
| กดโหลดเองในแอป | OpenThai2.1 ASR Edge, Qwen3-ASR, VoxCPM2, ACE-Step 1.5 XL SFT, Stable Audio 3 Small-SFX / Medium, CAM++, Silero VAD | ไม่โหลดอะไรเองอัตโนมัติ ผู้ใช้กด **ติดตั้ง** ทีละตัว แอปดึงไฟล์ตรงจากหน้าสาธารณะต้นทาง: หน้าของเจ้าของโมเดล (OpenThai, CAM++, Silero) หรือหน้าไฟล์ GGUF ของ audio.cpp บน Hugging Face (Qwen3-ASR, VoxCPM2, ACE-Step, Stable Audio) หรือโหลดเองตามลิงก์ใน[คู่มือ ข้อ 8](docs/MANUAL.th.md) |
| ไฟล์แปลงรูปแบบ | Beat This! (MIT), Bandit v2 (น้ำหนัก CC BY-SA 4.0) | ต้นฉบับไม่มีไฟล์ ONNX เราจึงแปลงและวางไว้ที่ [release `models-1`](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/tag/models-1) ตามไลเซนส์เดิมที่อนุญาตให้เผยแพร่ต่อ พร้อมระบุที่มา |

ไลเซนส์และเงื่อนไขทุกโมเดล: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) · ห้ามใช้โคลนเสียงเพื่อแอบอ้างหรือหลอกลวง

### สร้างจากซอร์ส

ต้องมี Rust (stable, 2024 edition), target `wasm32-unknown-unknown`, `trunk`, `tauri-cli` 2, FFmpeg

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli
cargo test                                   # dry tests (ไม่ต้องมีโมเดล)
cargo build -p ingodaudio-cli --release      # คำสั่ง ingodaudio
cd src-tauri; cargo tauri build              # ตัวติดตั้ง Windows (NSIS) ใน target/release/bundle/nsis
```

เทสต์กับไฟล์จริงและผลที่วัดได้: [docs/TESTS.md](docs/TESTS.md) · แผนและเหตุผลที่เลือกโมเดล: [docs/PLAN.md](docs/PLAN.md), [docs/MODELS.md](docs/MODELS.md)

### ยังไม่มีในรุ่นนี้

ล้างเสียงรบกวน (DeepFilterNet3), แยกเสียงร้องออกจากเพลง, แปลซับ (GODO) · ไม่มีแปลงเสียง (voice conversion) และซับสดในรุ่น 1

### ไลเซนส์

ตัวแอป: [Business Source License 1.1](LICENSE) · โมเดลและไลบรารี: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
ห้ามใช้โคลนเสียงเพื่อแอบอ้างหรือหลอกลวง โคลนได้เฉพาะเสียงตัวเองหรือเสียงที่เจ้าของยินยอม

### ขอบคุณ

ขอบคุณผู้สร้าง OpenThai2.1 ASR Edge (iApp Technology), Qwen3-ASR (Qwen), CAM++ (3D-Speaker), Silero VAD, Beat This! (CPJKU), VoxCPM2 (OpenBMB), Drama-3 (Fish Audio), Drama-3 Thai (SanookAi), ACE-Step (ACE Studio + StepFun), YuE2 (m-a-p), Stable Audio 3 (Stability AI), Bandit v2 (Karn N. Watcharasupat และคณะ), audio.cpp (ShugoAI), ONNX Runtime, Tauri, Yew และฟอนต์ Anuphan รายชื่อและไลเซนส์ครบใน [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

---

<a id="english"></a>

## English

[↑ ภาษาไทย](#thai)

**A local audio studio**: everything runs on your own machine (Rust + Tauri 2 + Yew, no Python), from CPU-only PCs to strong GPUs.

- 🎙 **Transcribe & subtitles**: Thai (OpenThai Edge, quick on a CPU) and 30 more languages (Qwen3-ASR) · SRT / VTT / TXT · speaker names (CAM++) matched to library characters
- 🥁 **Rhythm**: beats, downbeats, BPM, meter (Beat This!), hits, speech (Silero VAD) · markers for DaVinci Resolve (EDL) and INGODVDO
- 🗣 **Character voices**: design a voice from words / clone from a file (VoxCPM2) · Thai drama voice (Drama-3 Thai, you download it) · **one master voice per character** that other apps can read · every line heard back and checked
- 🎵 **Songs & BGM**: ACE-Step 1.5 XL SFT (songs with Thai lyrics, and BGM) · YuE2 (you download it)
- 💥 **Sound effects**: Stable Audio 3 Small-SFX (faster than real time on a CPU) / Medium
- ✂️ **Stems**: speech / music / effects out of a video (Bandit v2)
- 📚 **Library**: every file has a .json card (model, license, seed, consent, analysis) and `library-index.json` lists it all for other apps

All jobs share one queue and run one at a time, one model in memory, never loaded twice. The Models folder can be shared with INGODVDO.

### ⬇ Download

#### [**INGODAUDIO_x64-setup.exe · latest**](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/latest/download/INGODAUDIO_x64-setup.exe) · Windows 10/11 64-bit · ~17 MB

#### 📘 Manual: [English](docs/MANUAL.en.md) · [ภาษาไทย](docs/MANUAL.th.md)

| | |
| --- | --- |
| Installer | About 17 MB, the program only: **no models; the app does not distribute models** (see Models below). Per-user install, no admin rights; includes the `ingodaudio.exe` command |
| Before use | Install FFmpeg, then press **Install audio.cpp (58 MB)** and the models you need in ⚙ Settings & Models |
| SmartScreen | The installer is not code-signed yet. If Windows warns, press More info → Run anyway |
| All versions | [Releases](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases) (SHA-256 on each release page) |

### Screenshots

| Transcribe & subtitles | Character voices |
| --- | --- |
| ![](docs/images/en-transcribe.png) | ![](docs/images/en-voices.png) |
| **Library** | **Settings & models** |
| ![](docs/images/en-library.png) | ![](docs/images/en-models.png) |

### 🧠 Models: the app does not distribute models, you download them

> **The installer contains no models**, and INGODSTUDIO does not distribute other people's models. Every model belongs to its owner
> and stays under its owner's license. You choose what to download, and you read and accept each model's license before you use it.

| Group | Models | How you get them |
| --- | --- | --- |
| Download by hand only | **YuE2 3B** (CC BY-NC 4.0 + the creators' permission), **Drama-3 / Drama-3 Thai** (Fish Audio Community License) | The app **never downloads these**. Its *Download page* button opens the official page; you download the files and put them in the folder yourself ([manual, section 7](docs/MANUAL.en.md#7-models-you-download-yourself-drama-3-yue2)), and tick the license box in Settings |
| You press Install in the app | OpenThai2.1 ASR Edge, Qwen3-ASR, VoxCPM2, ACE-Step 1.5 XL SFT, Stable Audio 3 Small-SFX / Medium, CAM++, Silero VAD | Nothing downloads on its own. You press **Install** on each one and the app fetches it straight from its public source: the model owner's page (OpenThai, CAM++, Silero) or the audio.cpp GGUF pages on Hugging Face (Qwen3-ASR, VoxCPM2, ACE-Step, Stable Audio), or you download it yourself from the links in the [manual, section 8](docs/MANUAL.en.md) |
| Format conversions | Beat This! (MIT), Bandit v2 (weights CC BY-SA 4.0) | The originals have no ONNX file, so we converted them and host them in [release `models-1`](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/tag/models-1), as their licenses allow, with credit |

Every model's license and terms: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) · Never use voice cloning to impersonate or deceive.

### Build from source

Needs Rust (stable, 2024 edition), the `wasm32-unknown-unknown` target, `trunk`, `tauri-cli` 2 and FFmpeg.

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli
cargo test                                   # dry tests (no models needed)
cargo build -p ingodaudio-cli --release      # the ingodaudio command
cd src-tauri; cargo tauri build   # Windows installer (NSIS)
```

Real-file tests and measured times: [docs/TESTS.md](docs/TESTS.md) · plan and model choices: [docs/PLAN.md](docs/PLAN.md), [docs/MODELS.md](docs/MODELS.md) (in Thai)

### Not in this version

Noise removal (DeepFilterNet3), vocal / instrumental split of songs, subtitle translation (GODO) · no voice conversion and no live captions in v1.

### License

The app: [Business Source License 1.1](LICENSE) · models and libraries: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Never use voice cloning to impersonate or deceive; clone only your own voice or a voice whose owner agreed.

### Thanks

Thanks to the makers of OpenThai2.1 ASR Edge (iApp Technology), Qwen3-ASR (Qwen), CAM++ (3D-Speaker), Silero VAD, Beat This! (CPJKU), VoxCPM2 (OpenBMB), Drama-3 (Fish Audio), Drama-3 Thai (SanookAi), ACE-Step (ACE Studio + StepFun), YuE2 (m-a-p), Stable Audio 3 (Stability AI), Bandit v2 (Karn N. Watcharasupat et al.), audio.cpp (ShugoAI), ONNX Runtime, Tauri, Yew and the Anuphan font. Full list and licenses: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
