# INGODAUDIO · v0.2.0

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
- 🤖 **โกโด (GODO)** ผู้ช่วยในแอป ตัวเดียวกับ INGODVDO: สั่งเป็นภาษาคน เช่น “สร้างตัวละคร ป้าแดง ออกแบบเสียง แล้วให้พูดสองประโยค” โกโดทำให้ทีละขั้นและถามก่อนทุกงานที่โหลดโมเดล · สมองค่าเริ่มต้น **GPT-6-Luna (high)** ในบัญชี ChatGPT ของคุณเอง หรือโมเดลในเครื่อง · [คู่มือ GODO](docs/GODO.md)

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
| **โกโด (GODO)** | |
| ![](docs/images/th-godo.png) | |

### 🧠 โมเดล: แอปไม่แจกโมเดล

> **ตัวติดตั้งไม่มีโมเดลใดๆ อยู่ข้างใน** โมเดลทุกตัวเป็นของเจ้าของเดิมและอยู่ใต้ไลเซนส์ของเจ้าของนั้น ผู้ใช้ต้องอ่านและยอมรับไลเซนส์เองก่อนใช้
> แอปติดตั้งให้เฉพาะโมเดลที่ไลเซนส์ให้เผยแพร่ต่อได้แค่ระบุที่มา และไม่พ่วงเงื่อนไขมาผูกแอป (MIT, Apache-2.0)
> **โมเดลที่ไลเซนส์มีเงื่อนไขของตัวเอง ผู้ใช้โหลดเองจากต้นทาง** แอปไม่โหลดและไม่แจก เรามีแค่ลิงก์ให้กดด้านล่าง

#### ⬇ โหลดเองจากต้นทาง (แอปไม่โหลดให้)

| โมเดล | ใช้ทำ | ลิงก์โหลด | ไลเซนส์ (ย่อ) |
| --- | --- | --- | --- |
| OpenThai2.1 ASR Edge | ถอดเสียงไทย (CPU) | [หน้าโมเดล](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205) · [ไฟล์ `onnx/` 5 ไฟล์](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205/tree/main/onnx) | OpenThai Community 1.1: ฟรีถ้ารายได้ต่ำกว่า 10M USD/ปี |
| Stable Audio 3 Small-SFX | SFX (CPU ได้) | [หน้าโมเดล](https://huggingface.co/stabilityai/stable-audio-3-small-sfx) · [ไฟล์ GGUF](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Small-SFX-GGUF/stable-audio-3-small-sfx-q8_0.gguf) | Stability AI Community: ฟรีถ้ารายได้ต่ำกว่า 1M USD/ปี ใช้เชิงพาณิชย์ต้องลงทะเบียน + Gemma Terms |
| Stable Audio 3 Medium | SFX / บรรยากาศ คุณภาพสูง | [หน้าโมเดล](https://huggingface.co/stabilityai/stable-audio-3-medium) · [ไฟล์ GGUF](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Medium-GGUF/stable-audio-3-medium-q8_0.gguf) | เหมือนข้างบน |
| Bandit v2 multi | แยกพูด / ดนตรี / เอฟเฟกต์ | [หน้าโมเดล](https://github.com/kwatcharasupat/bandit-v2) · [ไฟล์ ONNX ที่เราแปลง](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/download/models-1/bandit-v2-multi.onnx) | น้ำหนัก CC BY-SA 4.0 (share-alike) |
| Drama-3 Thai [Any GPU] / [Max] + runtime | เสียงไทยแบบละคร (การ์ด NVIDIA) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | Fish Audio Community License 1.0 · ต้องติ๊กยอมรับในแอป |
| Drama-3 ต้นฉบับ | เสียงพูด (แปลง GGUF เอง) | [huggingface.co/fishaudio/drama-3](https://huggingface.co/fishaudio/drama-3) | Fish Audio Community License 1.0 |
| YuE2 3B | เพลงมีเนื้อร้อง (ตัวเลือกเสริม) | [huggingface.co/audio-cpp/Yue2-3B-GGUF](https://huggingface.co/audio-cpp/Yue2-3B-GGUF) | CC BY-NC 4.0 + สิทธิ์ครีเอเตอร์บุคคล บริษัทต้องขอไลเซนส์เอง · ต้องติ๊กยอมรับในแอป |

โหลดแล้ววางไฟล์ตามที่อยู่ใน[คู่มือ ข้อ 7](docs/MANUAL.th.md#7-โมเดลที่ต้องโหลดเอง) แล้วกด **ตรวจอีกครั้ง** ในแอป (หรือ `ingodaudio links <id>` บอกลิงก์และที่วางทุกไฟล์)

#### ✅ แอปติดตั้งให้ได้ (MIT / Apache-2.0)

Qwen3-ASR, Silero VAD, CAM++, Beat This!, VoxCPM2, ACE-Step 1.5 XL SFT · กด **ติดตั้ง** ในหน้า ⚙ ตั้งค่า & โมเดล แอปโหลดจากต้นทาง (หรือโหลดเองตามลิงก์ใน[คู่มือ ข้อ 8](docs/MANUAL.th.md#8-โมเดลที่แอปติดตั้งให้-ไลเซนส์เปิด))

ไลเซนส์ทุกโมเดล: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) · ห้ามใช้โคลนเสียงเพื่อแอบอ้างหรือหลอกลวง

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

ล้างเสียงรบกวน (DeepFilterNet3), แยกเสียงร้องออกจากเพลง, บันทึกซับที่แปลเป็นไฟล์ (ตอนนี้ให้โกโดอ่านซับแล้วแปลในแชตได้) · ไม่มีแปลงเสียง (voice conversion) และซับสดในรุ่น 1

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
- 🤖 **GODO**, the in-app agent (the same as INGODVDO's): ask in plain words, e.g. “add a character, design a voice and have her say two lines”; GODO works step by step and asks before any model work · default brain **GPT-6-Luna (high)** on your own ChatGPT account, or a model on this PC · [GODO guide](docs/GODO.md)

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
| **GODO** | |
| ![](docs/images/th-godo.png) | |

### 🧠 Models: the app does not distribute models

> **The installer contains no models.** Every model belongs to its owner and stays under its owner's license; read and accept each one yourself.
> The app installs only models whose license lets anyone pass them on with credit and puts no condition on the app (MIT, Apache-2.0).
> **Models whose license carries its own conditions you download yourself from the source.** The app neither downloads nor hands them out; we only give the links below.

#### ⬇ Download yourself from the source (the app does not download these)

| Model | Does | Links | License (short) |
| --- | --- | --- | --- |
| OpenThai2.1 ASR Edge | Thai speech to text (CPU) | [model page](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205) · [the 5 `onnx/` files](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205/tree/main/onnx) | OpenThai Community 1.1: free below USD 10M revenue a year |
| Stable Audio 3 Small-SFX | Sound effects (CPU fine) | [model page](https://huggingface.co/stabilityai/stable-audio-3-small-sfx) · [GGUF file](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Small-SFX-GGUF/stable-audio-3-small-sfx-q8_0.gguf) | Stability AI Community: free below USD 1M revenue a year, register for commercial use, + Gemma Terms |
| Stable Audio 3 Medium | Higher quality effects and ambience | [model page](https://huggingface.co/stabilityai/stable-audio-3-medium) · [GGUF file](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Medium-GGUF/stable-audio-3-medium-q8_0.gguf) | as above |
| Bandit v2 multi | Splits speech / music / effects | [model page](https://github.com/kwatcharasupat/bandit-v2) · [our ONNX conversion](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/download/models-1/bandit-v2-multi.onnx) | weights CC BY-SA 4.0 (share-alike) |
| Drama-3 Thai [Any GPU] / [Max] + runtime | Thai drama speech (NVIDIA GPU) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | Fish Audio Community License 1.0 · tick Accept in the app |
| Drama-3 original | Speech (convert to GGUF yourself) | [huggingface.co/fishaudio/drama-3](https://huggingface.co/fishaudio/drama-3) | Fish Audio Community License 1.0 |
| YuE2 3B | Songs with lyrics (optional) | [huggingface.co/audio-cpp/Yue2-3B-GGUF](https://huggingface.co/audio-cpp/Yue2-3B-GGUF) | CC BY-NC 4.0 + individual creator permission; companies need their own license · tick Accept in the app |

Put the files where the [manual, section 7](docs/MANUAL.en.md#7-models-you-download-yourself) says, then press **Check again** in the app (or run `ingodaudio links <id>` for every link and target path).

#### ✅ The app can install these (MIT / Apache-2.0)

Qwen3-ASR, Silero VAD, CAM++, Beat This!, VoxCPM2, ACE-Step 1.5 XL SFT · press **Install** in ⚙ Settings & Models and the app downloads them from their sources (or get them yourself from the links in the [manual, section 8](docs/MANUAL.en.md#8-models-the-app-installs-open-licenses)).

Every model's license: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) · Never use voice cloning to impersonate or deceive.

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

Noise removal (DeepFilterNet3), vocal / instrumental split of songs, saving translated subtitles as files (GODO can read subtitles and translate them in the chat) · no voice conversion and no live captions in v1.

### License

The app: [Business Source License 1.1](LICENSE) · models and libraries: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Never use voice cloning to impersonate or deceive; clone only your own voice or a voice whose owner agreed.

### Thanks

Thanks to the makers of OpenThai2.1 ASR Edge (iApp Technology), Qwen3-ASR (Qwen), CAM++ (3D-Speaker), Silero VAD, Beat This! (CPJKU), VoxCPM2 (OpenBMB), Drama-3 (Fish Audio), Drama-3 Thai (SanookAi), ACE-Step (ACE Studio + StepFun), YuE2 (m-a-p), Stable Audio 3 (Stability AI), Bandit v2 (Karn N. Watcharasupat et al.), audio.cpp (ShugoAI), ONNX Runtime, Tauri, Yew and the Anuphan font. Full list and licenses: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
