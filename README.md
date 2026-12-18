# INGODAUDIO by INGODSTUDIO

[English](README.en.md) · [คู่มือภาษาไทย](docs/MANUAL.th.md) · [Manual (English)](docs/MANUAL.en.md)

สตูดิโอเสียงที่รันในเครื่องตัวเองทั้งหมด (Rust + Tauri 2 + Yew ไม่ใช้ Python) ใช้ได้ตั้งแต่เครื่องที่มีแค่ CPU ถึงการ์ดจอแรงๆ

![INGODAUDIO](docs/images/th-transcribe.png)

- 🎙 **ถอดเสียง & ซับ**: ไทย (OpenThai Edge, เร็วบน CPU) และอีก 30 ภาษา (Qwen3-ASR) · SRT / VTT / TXT · ชื่อผู้พูด (CAM++) จับคู่กับตัวละครในคลัง
- 🥁 **จับจังหวะ**: beat, downbeat, BPM, จังหวะต่อห้อง (Beat This!), จุดกระแทก, ช่วงพูด (Silero VAD) · ส่ง marker ไป DaVinci Resolve (EDL) และ INGODVDO
- 🗣 **เสียงตัวละคร**: ออกแบบเสียงจากคำบรรยาย / โคลนจากไฟล์ (VoxCPM2) · เสียงไทยแบบละคร (Drama-3 Thai, ผู้ใช้โหลดเอง) · **ตัวละครละหนึ่งเสียง Master** ที่แอปอื่นอ่านได้ · ถอดกลับมาตรวจคำทุกบรรทัด
- 🎵 **เพลง & BGM**: ACE-Step 1.5 XL SFT (เพลงมีเนื้อร้องไทยได้ และ BGM) · YuE2 (ผู้ใช้โหลดเอง)
- 💥 **SFX**: Stable Audio 3 Small-SFX (เร็วกว่าเวลาจริงบน CPU) / Medium
- ✂️ **แยกเสียง**: พูด / ดนตรี / เอฟเฟกต์ ออกจากวิดีโอ (Bandit v2)
- 📚 **คลังเสียง**: ทุกไฟล์มีบัตร .json (โมเดล ไลเซนส์ seed การยินยอม ผลวิเคราะห์) และ `library-index.json` ให้แอปอื่นใช้

งานทั้งหมดเข้าคิวเดียว ทำทีละงาน โมเดลอยู่ในหน่วยความจำทีละตัว ไม่โหลดซ้ำ โฟลเดอร์ Models ใช้ร่วมกับ INGODVDO ได้

## ดาวน์โหลดแอป

Windows 10/11 x64: [INGODAUDIO_0.1.0_x64-setup.exe](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/latest) · คู่มือ: [ไทย](docs/MANUAL.th.md) · [English](docs/MANUAL.en.md)

## ดาวน์โหลดโมเดล

ตารางลิงก์ Hugging Face ทุกตัว พร้อมที่วางไฟล์: [คู่มือ ข้อ 7–8](docs/MANUAL.th.md#7-โมเดลที่ต้องโหลดเอง-drama-3-yue2)
หรือกด **ติดตั้ง** ในหน้า ⚙ ตั้งค่า & โมเดล · Drama-3 และ YuE2 แอปรองรับ แต่ **ผู้ใช้ต้องโหลดจากหน้าทางการและวางไฟล์เอง** ตามเงื่อนไขของเจ้าของโมเดล

## สร้างจากซอร์ส

ต้องมี Rust (stable, 2024 edition), target `wasm32-unknown-unknown`, `trunk`, `tauri-cli` 2, FFmpeg

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli
cargo test                                   # dry tests (ไม่ต้องมีโมเดล)
cargo build -p ingodaudio-cli --release      # คำสั่ง ingodaudio
cd src-tauri; cargo tauri build              # ตัวติดตั้ง Windows (NSIS) ใน target/release/bundle/nsis
```

เทสต์กับไฟล์จริงและผลที่วัดได้: [docs/TESTS.md](docs/TESTS.md) · แผนและเหตุผลที่เลือกโมเดล: [docs/PLAN.md](docs/PLAN.md), [docs/MODELS.md](docs/MODELS.md)

## ยังไม่มีในรุ่นนี้

ล้างเสียงรบกวน (DeepFilterNet3), แยกเสียงร้องออกจากเพลง, แปลซับ (GODO) · ไม่มีแปลงเสียง (voice conversion) และซับสดในรุ่น 1

## ไลเซนส์

ตัวแอป: [Business Source License 1.1](LICENSE) · โมเดลและไลบรารี: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
ห้ามใช้โคลนเสียงเพื่อแอบอ้างหรือหลอกลวง โคลนได้เฉพาะเสียงตัวเองหรือเสียงที่เจ้าของยินยอม
