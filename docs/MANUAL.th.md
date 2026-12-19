# คู่มือ INGODAUDIO 0.2.0 (ภาษาไทย)

[English manual](MANUAL.en.md)

INGODAUDIO คือสตูดิโอเสียงที่รันในเครื่องตัวเองทั้งหมด ไม่ส่งไฟล์ขึ้นเน็ต ทำได้ 6 งาน:

| หน้า | ทำอะไร | โมเดล |
|---|---|---|
| 🎙 ถอดเสียง & ซับ | ถอดเสียงเป็นข้อความ ทำซับ SRT / VTT / TXT แยกผู้พูด จับ beat / BPM / จุดกระแทก แยกเสียงพูด-ดนตรี-เอฟเฟกต์ | OpenThai Edge (ไทย), Qwen3-ASR (ภาษาอื่น), Silero VAD, CAM++, Beat This!, Bandit v2 |
| 🗣 เสียงตัวละคร | ออกแบบเสียงจากคำบรรยาย โคลนเสียงจากไฟล์ ตั้งเสียง Master ของตัวละคร ให้ตัวละครพูดบท | VoxCPM2, Drama-3 Thai (โหลดเอง) |
| 🎵 เพลง & BGM | เพลงมีเนื้อร้อง และ BGM ไม่มีเสียงร้อง | ACE-Step 1.5 XL SFT, YuE2 (โหลดเอง) |
| 💥 เสียงเอฟเฟกต์ | SFX จากคำบรรยาย หลายเทค | Stable Audio 3 Small-SFX / Medium |
| 📚 คลังเสียง | ทุกไฟล์ที่ทำ พร้อมบัตรข้อมูล ตัวละคร และเสียง Master | – |
| ⚙ ตั้งค่า & โมเดล | โฟลเดอร์ CPU/GPU ติดตั้งโมเดล ยอมรับเงื่อนไข | – |

งานทุกหน้าส่งเข้า **คิวงาน** ทางขวา ทำทีละงาน (โมเดลอยู่ในหน่วยความจำทีละตัว ไม่โหลดซ้อน) งานที่ใช้โมเดลเดียวกันถูกจัดให้ทำต่อกัน

---

## 1. ติดตั้ง

1. โหลดตัวติดตั้ง `INGODAUDIO_0.1.0_x64-setup.exe` จาก [หน้า Releases](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/latest) แล้วเปิด (ติดตั้งให้ผู้ใช้คนเดียว ไม่ต้องสิทธิ์แอดมิน มีทั้งภาษาไทยและอังกฤษ ได้คำสั่ง `ingodaudio.exe` มาด้วยในโฟลเดอร์เดียวกัน)
1. ติดตั้ง **FFmpeg** แล้วให้เรียก `ffmpeg` ได้จาก PATH (หรือใส่ที่อยู่ไฟล์ในหน้าตั้งค่า)
2. เปิด INGODAUDIO → **⚙ ตั้งค่า & โมเดล**
3. ตั้งโฟลเดอร์ **Models** (ถ้ามี INGODVDO อยู่แล้ว ชี้ไปโฟลเดอร์ Models เดียวกันได้ ไฟล์ที่มีอยู่ใช้ได้เลย ไม่โหลดซ้ำ) และโฟลเดอร์ **คลังเสียง**
4. กด **ติดตั้ง audio.cpp (58 MB)** ชุดเดียวรันได้ทั้ง CPU และการ์ดจอ NVIDIA / AMD / Intel (Vulkan)
5. กด **ติดตั้ง** ทีละโมเดลที่ต้องใช้ (ข้อ 8) ส่วนโมเดลที่มีป้าย **โหลดเอง** (OpenThai, Stable Audio, Bandit v2, Drama-3, YuE2) โหลดเองตามข้อ 7 · ข้อ 9 บอกว่าเครื่องแบบไหนควรใช้ตัวไหน

![หน้าตั้งค่า](images/th-settings.png)

หน้าตั้งค่าบอกสเปกเครื่องและระดับ (CPU อย่างเดียว / การ์ด 4–7 GB / 8–11 GB / 12 GB ขึ้นไป) ช่อง **ใช้** เลือก อัตโนมัติ / CPU / GPU
อัตโนมัติจะใช้การ์ดจอเมื่อ VRAM พอ และใช้ CPU กับงานสั้นที่ CPU เร็วกว่า (เช่น SFX Small)

![ตารางโมเดล](images/th-models.png)

---

## 2. ถอดเสียง & ทำซับ

![ถอดเสียง](images/th-transcribe.png)

1. กด **📂 เลือกไฟล์** (wav, mp3, m4a, flac, mp4, mov, mkv …)
2. เลือก **ภาษา**: ไทย ใช้ OpenThai Edge (เร็วบน CPU) · ภาษาอื่นหรือไม่รู้ภาษา ใช้ Qwen3-ASR (30 ภาษา)
3. ติ๊ก **แยกผู้พูด + จับคู่ตัวละคร** ถ้าต้องการชื่อผู้พูด ถ้าตัวละครในคลังมีเสียง Master ระบบจะใส่ชื่อตัวละครให้เลย (ไม่ตรงใครจะเป็น S1, S2 …)
4. มีบทอยู่แล้ว? เปิด "มีบทอยู่แล้ว?" แล้ววางบท ซับจะใช้คำและบรรทัดตามบท แต่เวลาจับจากเสียงจริง
5. กด **ถอดเสียง** ผลลัพธ์อยู่ที่ `คลังเสียง\subtitles\<ชื่อไฟล์>\`:
   `.srt` `.vtt` (มีแท็กผู้พูด `<v ชื่อ>`) `.txt` (มีเวลาและชื่อ) และ `.analysis.json`

ใต้ฟอร์มขึ้น **ผลล่าสุดของไฟล์นี้**: แถบเวลา (แดง = ต้นห้อง, ฟ้า = beat, เหลือง = จุดกระแทก, แถบล่าง = ผู้พูด) และตารางบรรทัด

ปุ่มอื่นบนหน้านี้:
- **วิเคราะห์จังหวะ / beat / จุดกระแทก**: BPM, จังหวะต่อห้อง, beat, downbeat, จุดกระแทก, ช่วงพูด, ผู้พูด
  ได้ไฟล์ marker ไปใช้ตัดต่อ: `.markers.csv`, `.markers.edl` (DaVinci Resolve: Timeline → Import → Timeline Markers from EDL), `.markers.vdo.json` (INGODVDO)
- **แยกเสียงพูด / ดนตรี / เอฟเฟกต์**: Bandit v2 แยกเป็น `speech.wav` `music.wav` `sfx.wav` ไว้ใน `stems\`

---

## 3. เสียงตัวละคร

![เสียงตัวละคร](images/th-voices.png)

**ตัวละครละหนึ่งเสียง Master (⭐)** ทุกบรรทัดที่ตัวละครพูดจะใช้เสียงนี้ แอปอื่น (เช่น INGODVDO) อ่านจากคลังได้ว่าเสียงไหนเป็น Master ของใคร

1. พิมพ์ชื่อตัวละครทางซ้าย แล้วกด **+** (ได้รหัส c001, c002 …)
2. ให้ตัวละครมีเสียงแรก (เสียงแรกเป็น Master อัตโนมัติ):
   - **ออกแบบเสียงใหม่**: บรรยายเสียงเป็นไทยหรืออังกฤษ เช่น "ชายชรา เสียงทุ้ม พูดช้า ใจดี" + ประโยคตัวอย่าง (VoxCPM2)
   - **โคลนจากไฟล์**: ไฟล์เสียง 3–60 วินาที + คำที่พูดในไฟล์ + ระบุว่าเป็นเสียงของใคร + ติ๊กยืนยันสิทธิ์
     **โคลนได้เฉพาะเสียงตัวเองหรือเสียงที่เจ้าของยินยอม** ห้ามใช้แอบอ้างหรือหลอกลวง ข้อมูลยินยอมถูกบันทึกในบัตรเสียง
3. มีหลายเสียงต่อตัวละครได้ กด **ตั้งเป็น Master** ที่เสียงที่ต้องการ
4. **พูดบท**: พิมพ์บท หนึ่งบรรทัดต่อหนึ่งไฟล์ เลือกเครื่องเสียง:
   - **อัตโนมัติ**: บทไทยทั้งหมด + มี Drama-3 Thai และยอมรับเงื่อนไขแล้ว → Drama-3 Thai, นอกนั้น → VoxCPM2
   - **Drama-3 Thai**: เสียงไทยแบบละคร (ต้องโหลดเอง ดูข้อ 7, การ์ด NVIDIA)
   - **VoxCPM2**: หลายภาษา รันบน CPU ได้ (ช้ากว่าเวลาจริง)

บทภาษาไทยทุกบรรทัดถูก **ถอดกลับมาเทียบ** ถ้าคำผิดเกิน 15% จะลองสร้างใหม่ (สูงสุด 3 ครั้ง) และวัดความเหมือนเสียง Master
ผลอยู่ในป้ายของแต่ละบรรทัด: `text_match` (คำตรง) `voice_match` (เสียงเหมือน Master, CAM++)

---

## 4. เพลง & BGM

![เพลง](images/th-music.png)

- **เพลงมีเนื้อร้อง**: ใส่แนวเพลง (อังกฤษได้ผลดีสุด เช่น `Thai pop ballad, female vocal, piano and strings, warm`) และเนื้อร้อง
  ใช้แท็กท่อน `[verse]` `[chorus]` `[bridge]` ได้ เนื้อไทยใส่ได้ตรงๆ
- **BGM**: โมเดลเดียวกัน ไม่มีเสียงร้อง
- ความยาว 5–300 วินาที · โมเดล ACE-Step 1.5 XL SFT (ต้องการการ์ด 12 GB ขึ้นไป ไม่งั้นรันบน CPU ได้แต่ช้ามาก)
  หรือ YuE2 ถ้าวางไฟล์เองและยอมรับเงื่อนไขแล้ว
- ทุกเพลงจับ BPM และ beat ให้ทันที แถบเวลาขึ้นใต้เพลงใน "ล่าสุด" และในคลังเสียง

---

## 5. เสียงเอฟเฟกต์

![SFX](images/th-sfx.png)

บรรยายเสียงเป็นภาษาอังกฤษ เช่น `a heavy wooden door slams shut, short reverb, no music` ตั้งความยาว และจำนวนเทค (1–8)
แต่ละเทคได้ seed ต่างกัน เลือกเทคที่ชอบแล้วลบที่เหลือ (🗑 ย้ายไป `trash\` ของคลัง กู้คืนได้)
**Small-SFX** เร็วกว่าเวลาจริงแม้ใช้ CPU · **Medium** คุณภาพสูงกว่า เหมาะกับการ์ดจอ

---

## 6. คลังเสียง

![คลังเสียง](images/th-library.png)

โครงโฟลเดอร์ (เปิดด้วยโปรแกรมไหนก็ได้):

```
Library\
  library-index.json          ← สารบัญทั้งคลัง ให้แอปอื่นอ่าน
  characters\
    c001 ลุงแก่\
      character.json
      voices\v1 สุขุม\master.wav + master.json + ref.txt
      lines\0001.wav + 0001.json
  music\  bgm\  sfx\  stems\  recordings\
  subtitles\<ไฟล์>\   analysis\<ไฟล์>\
  trash\
```

ทุกไฟล์เสียงมี **บัตร .json** ข้างไฟล์: ชนิด ชื่อ ตัวละคร เสียง Master หรือไม่ ข้อความ โมเดลที่สร้าง ไลเซนส์ seed การยินยอม
ความยาว ผลวิเคราะห์ (beat, BPM, ผู้พูด) ไฟล์ที่ AI สร้างติดป้าย `ai: true`

**แอปอื่นหาเสียง Master ของตัวละคร:** อ่าน `library-index.json` → `characters[]` → `voices[]` ที่ `master: true` → `file`

---

## 7. โมเดลที่ต้องโหลดเอง

แอปรองรับการรัน แต่ **ไม่โหลดและไม่แจกโมเดลกลุ่มนี้** เพราะไลเซนส์มีเงื่อนไขของตัวเอง (จำกัดรายได้ ต้องลงทะเบียน ห้ามใช้เชิงพาณิชย์ หรือ share-alike ที่ผูกเงื่อนไขไปถึงผู้แจก) ผู้ใช้กดลิงก์ในแอปหรือในตารางนี้ โหลดผ่านเบราว์เซอร์เอง แล้วอ่านและยอมรับไลเซนส์เอง

![โมเดลโหลดเอง](images/th-manual-models.png)

1. ในหน้าตั้งค่า กดปุ่มชื่อไฟล์ (ลิงก์ไฟล์ตรง) หรือ **↗ หน้าโมเดล** อ่านเงื่อนไข แล้วโหลดไฟล์ตามตารางด้านล่าง
2. กด **📂 โฟลเดอร์** วางไฟล์ตามชื่อในตาราง
3. กด **ตรวจอีกครั้ง** ขึ้น "พร้อม" = ใช้ได้ (ขนาดไม่ตรงรุ่นที่ทดสอบจะขึ้น "ไฟล์ต่างรุ่น" แต่ยังลองใช้ได้)
4. Drama-3 และ YuE2: ติ๊ก **ยอมรับเงื่อนไข** ในหน้าตั้งค่า แล้วกดบันทึก

| โมเดล | หน้าดาวน์โหลด | วางที่ (ในโฟลเดอร์ Models) | เงื่อนไขย่อ |
|---|---|---|---|
| OpenThai2.1 ASR Edge (0.14 GB, CPU) | [หน้าโมเดล](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205) · ไฟล์ใน [`onnx/`](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205/tree/main/onnx) 5 ไฟล์ | `ASR\OpenThai2.1-ASR-Edge-20261205\onnx\` | OpenThai Community License 1.1: ฟรีถ้ารายได้ต่ำกว่า 10M USD/ปี |
| Stable Audio 3 Small-SFX (1.68 GB, CPU ได้) | [หน้าโมเดล](https://huggingface.co/stabilityai/stable-audio-3-small-sfx) · [ไฟล์ GGUF](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Small-SFX-GGUF/stable-audio-3-small-sfx-q8_0.gguf) | `Audio\Stable-Audio-3-Small-SFX-GGUF\` | Stability AI Community License: ฟรีถ้ารายได้ต่ำกว่า 1M USD/ปี ใช้เชิงพาณิชย์ต้องลงทะเบียนกับ Stability + Gemma Terms · Powered by Stability AI |
| Stable Audio 3 Medium (3.58 GB, การ์ดแรง) | [หน้าโมเดล](https://huggingface.co/stabilityai/stable-audio-3-medium) · [ไฟล์ GGUF](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Medium-GGUF/stable-audio-3-medium-q8_0.gguf) | `Audio\Stable-Audio-3-Medium-GGUF\` | เหมือนข้างบน |
| Bandit v2 multi (149 MB) | [หน้าโมเดล (GitHub)](https://github.com/kwatcharasupat/bandit-v2) · น้ำหนักต้นฉบับ [Zenodo](https://zenodo.org/records/12701995) · [ไฟล์ ONNX ที่เราแปลง](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/download/models-1/bandit-v2-multi.onnx) | `Audio\bandit-v2-multi\bandit-v2-multi.onnx` | น้ำหนัก CC BY-SA 4.0 (share-alike: ใครแจกต่อต้องใช้ไลเซนส์เดียวกัน) โค้ด Apache-2.0 · Watcharasupat et al. |
| Drama-3 Thai [Any GPU] (3.3 GB, การ์ด NVIDIA 4 GB+) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | `TTS\drama-3-thai\drama3-thai-anygpu-4gb.gguf` | Fish Audio Community License 1.0: เสียงตัวเองหรือได้รับยินยอม ห้ามแอบอ้าง ห้ามนำผลไปฝึกโมเดลเสียง รายได้ต่ำกว่า 500K USD/ปี · Built with Fish Audio |
| Drama-3 Thai [Max] (12.7 GB, การ์ด NVIDIA 12 GB+) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | `TTS\drama-3-thai\drama3-thai-max-12gb.gguf` | เหมือนข้างบน |
| Drama-3 runtime (ต้องมีคู่กับ Drama-3 Thai) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | แตก zip ให้ได้ `TTS\drama-3-thai\runtime\audiocpp_server.exe` (พร้อม DLL CUDA 12) | Apache-2.0 · DLL CUDA: NVIDIA EULA |
| Drama-3 ต้นฉบับ Fish Audio | [huggingface.co/fishaudio/drama-3](https://huggingface.co/fishaudio/drama-3) | `TTS\drama-3\drama-3.gguf` (ต้องแปลงเป็น GGUF เอง) | Fish Audio Community License 1.0 |
| YuE2 3B (4.5 GB, การ์ด 8 GB+) | [huggingface.co/audio-cpp/Yue2-3B-GGUF](https://huggingface.co/audio-cpp/Yue2-3B-GGUF) | `Audio\YuE2-3B-GGUF\yue2-3b-q8_0.gguf`, `yue2-vae-f16.gguf` และโฟลเดอร์ `sidecars\` ทั้งโฟลเดอร์ | weights CC BY-NC 4.0 + สิทธิ์ครีเอเตอร์บุคคล: ใช้ในฐานะบุคคล บริษัทต้องขอไลเซนส์เอง |

---

## 8. โมเดลที่แอปติดตั้งให้ (ไลเซนส์เปิด)

โมเดลกลุ่มนี้ไลเซนส์อนุญาตให้เผยแพร่ต่อได้ถ้าระบุที่มา และไม่พ่วงเงื่อนไขมาผูกแอป (MIT, Apache-2.0) กด **ติดตั้ง** ในแอปได้เลย แอปโหลดจากต้นทางในตาราง หรือโหลดเองแล้ววางตามที่อยู่ในตาราง แอปตรวจขนาดและ SHA-256 ทุกไฟล์

| โมเดล | ใช้ทำ | ขนาด | ไลเซนส์ | หน้าโมเดล | ไฟล์ → วางที่ (ในโฟลเดอร์ Models) |
|---|---|---|---|---|---|
| Qwen3-ASR 1.7B Q8_0 | ถอดเสียง 30 ภาษา | 2.47 GB | Apache-2.0 | [HF](https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/main/Qwen3-ASR-1.7B-GGUF) | [qwen3-asr-1.7b-q8_0.gguf](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Qwen3-ASR-1.7B-GGUF/qwen3-asr-1.7b-q8_0.gguf) → `ASR\Qwen3-ASR-1.7B-GGUF\` |
| Silero VAD v5 | หาช่วงที่มีคนพูด | 2 MB | MIT | [GitHub](https://github.com/snakers4/silero-vad) | [silero_vad.onnx](https://github.com/snakers4/silero-vad/raw/master/src/silero_vad/data/silero_vad.onnx) → `Audio\Silero-VAD\` |
| CAM++ zh_en | แยกผู้พูด / จับคู่ตัวละคร / วัดเสียงเหมือน | 28 MB | Apache-2.0 | [ModelScope](https://www.modelscope.cn/models/iic/speech_campplus_sv_zh_en_16k-common_advanced) | [ONNX (sherpa-onnx)](https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx) → `Audio\CAMPlusPlus\` |
| Beat This! final0 | beat / downbeat / BPM | 83 MB | MIT | [GitHub](https://github.com/CPJKU/beat_this) | [beat_this_final0.onnx](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/download/models-1/beat_this_final0.onnx) (แปลงเป็น ONNX โดยเรา) → `Audio\Beat-This\` |
| VoxCPM2 Q8_0 | ออกแบบ / โคลน / พูดบท | 2.96 GB | Apache-2.0 (ห้ามแอบอ้าง-หลอกลวง) | [HF](https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/main/VoxCPM2-GGUF) | [voxcpm2-q8_0.gguf](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/VoxCPM2-GGUF/voxcpm2-q8_0.gguf) → `TTS\VoxCPM2\` |
| ACE-Step 1.5 XL SFT Q8 DiT | เพลง + BGM | 10.7 GB | MIT | [HF (ต้นฉบับ)](https://huggingface.co/ACE-Music/acestep-v15-xl-sft) | [ace-step-1.5-xl-sft-q8dit.gguf](https://huggingface.co/CaptainArni/audio.cpp-gguf/resolve/main/ACE-Step1.5-GGUF/xl-sft-q8dit/ace-step-1.5-xl-sft-q8dit.gguf) → `Audio\ACE-Step-1.5-XL-SFT-GGUF\` |
| audio.cpp v0.9.8-mr3-acemusic | ตัวรัน GGUF (CPU + Vulkan) | 58 MB | Apache-2.0 (ShugoAI) | [GitHub](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.8-mr3-acemusic) | `audio-v0.9.8-mr3-acemusic-bin-windows-x64-vulkan-portable.zip` → `Runtime\audio.cpp\` |

---

## 9. เลือกโมเดลตามเครื่อง

| เครื่อง | ใช้ได้ดี | ช้า / ไม่แนะนำ |
|---|---|---|
| CPU อย่างเดียว | ถอดเสียงไทย, ซับ, วิเคราะห์ beat, แยกผู้พูด, แยก stem, SFX Small | VoxCPM2 (ช้ากว่าเวลาจริง), Qwen3-ASR (ช้า), เพลง XL (ช้ามาก) |
| การ์ด 4–7 GB | + VoxCPM2, Qwen3-ASR, Drama-3 Thai Any GPU (NVIDIA) | เพลง XL (ไปใช้ CPU) |
| การ์ด 8–11 GB | + SFX Medium, YuE2 | เพลง XL, Drama-3 Max |
| การ์ด 12 GB ขึ้นไป | ทุกโมเดล | – |

เวลาที่วัดจริงบน RTX 5090 + Core Ultra 7 270K (18 ธ.ค. 2026):

| งาน | เวลา |
|---|---|
| ถอดเสียงไทย 11 วินาที + แยกผู้พูด (OpenThai Edge, CPU) | 1.2 วินาที |
| ถอดเสียง 11 วินาที (Qwen3-ASR, GPU) | 5.8 วินาที |
| วิเคราะห์ beat เพลง 30 วินาที | 1.8 วินาที |
| ออกแบบเสียง VoxCPM2 (รวมโหลดโมเดล) | 12.2 วินาที |
| พูด 2 บรรทัด VoxCPM2 / Drama-3 Thai Any GPU (รวมโหลด) | 5.9 / 47.2 วินาที |
| SFX Small 4 วินาที × 2 เทค (CPU) / Medium 8 วินาที (GPU) | 8.6 / 4.9 วินาที |
| BGM 30 วินาที / เพลง 45 วินาที (ACE-Step XL SFT) | 35.5 / 36.2 วินาที |
| แยก stem ไฟล์ 8 วินาที (Bandit v2, CPU) | 7.8 วินาที |

---

## 10. คำสั่ง `ingodaudio` (ให้สคริปต์และแอปอื่นเรียก)

ทุกคำสั่งเติม `--json` ได้ ตัวอย่าง:

```powershell
ingodaudio info
ingodaudio doctor
ingodaudio transcribe "clip.mp4" --language th
ingodaudio analyze "song.wav"
ingodaudio character "ลุงแก่"
ingodaudio design "ลุงแก่" v1 --desc "ชายชรา เสียงทุ้ม พูดช้า" --text "เด็กเอ๋ย ฟังลุงก่อนนะ"
ingodaudio speak "ลุงแก่" --line "นั่งลงก่อน" --line "พรุ่งนี้ค่อยไป"
ingodaudio music "calm acoustic guitar, warm" --bgm --seconds 60
ingodaudio sfx "door slams shut, no music" --seconds 3 --takes 3
ingodaudio separate "film.mp4"
ingodaudio library --json
```

`ingodaudio doctor` ตรวจทุกอย่างที่งานต้องใช้ (FFmpeg, audio.cpp, คลัง, ไฟล์โมเดล) โดยไม่รันโมเดล

---

## 10.1 โกโด (GODO) ผู้ช่วยในแอป

![](images/th-godo.png)

กดปุ่มกลมมุมขวาล่าง แล้วพิมพ์สั่งเป็นภาษาคน เช่น “สร้างตัวละคร ป้าแดง แม่ค้าส้มตำ ออกแบบเสียง แล้วให้พูดว่า เอ้า ส้มตำมาแล้วจ้า” โกโดจะเพิ่มตัวละคร ส่งงานเข้าคิว รอจนเสร็จ แล้วบอกที่อยู่ไฟล์

- งานที่โหลดโมเดล (ถอดเสียง ออกแบบ/โคลนเสียง พูดบท เพลง SFX แยกเสียง) และการหยุดงาน โกโดจะ **ถามก่อน** กด อนุญาต / ไม่อนุญาต หรือติ๊ก **ทำต่อเองไม่ต้องถาม**
- โกโดแก้การตั้งค่า โหลดโมเดล หรือลบไฟล์ไม่ได้
- **สมอง**: ตั้งค่า & โมเดล → สมองของ GODO · ค่าเริ่มต้น **GPT-6-Luna คิดระดับ high** ในบัญชี ChatGPT ของคุณ กด **เชื่อมบัญชี ChatGPT** แอปเปิดหน้า OpenAI และขึ้นรหัสครั้งเดียว ล็อกอินในเบราว์เซอร์แล้วใส่รหัส (ไม่ต้องลง Codex CLI แอปไม่เห็นรหัสผ่าน) หรือเลือกโมเดลในเครื่องแบบ OpenAI-compatible
- จากคำสั่ง: `ingodaudio brain login` แล้ว `ingodaudio godo "ทำเสียงประตูปิดดังปัง 3 วินาที"`

รายละเอียดทั้งหมด: [GODO.md](GODO.md)

---

## 11. แก้ปัญหา

| อาการ | ทำอย่างนี้ |
|---|---|
| "FFmpeg อ่านไฟล์ไม่ได้" | ติดตั้ง FFmpeg หรือใส่ที่อยู่ `ffmpeg.exe` ในหน้าตั้งค่า |
| "audio.cpp …" ตอนสร้างเพลง / SFX / เสียง | ดู log ใน `%TEMP%\ingodaudio\` · ลองเปลี่ยน **ใช้** เป็น CPU · อัปเดตไดรเวอร์การ์ดจอ |
| Drama-3 ไม่ขึ้นให้เลือก | ต้องมีทั้งไฟล์ GGUF และ runtime + ติ๊กยอมรับเงื่อนไข + การ์ด NVIDIA |
| ชื่อผู้พูดเป็น S1, S2 | ตัวละครยังไม่มีเสียง Master หรือเสียงในไฟล์ไม่ใกล้ Master พอ |
| ไฟล์ต่างรุ่น | ไฟล์ขนาดไม่ตรงรุ่นที่ทดสอบ ยังใช้ได้ แต่ผลอาจต่าง กด `ingodaudio verify <id>` เพื่อตรวจ SHA-256 |

---

## 12. ไลเซนส์

ตัวแอป: Business Source License 1.1 (ดู [LICENSE](../LICENSE)) · โมเดลแต่ละตัวมีไลเซนส์ของตัวเอง (ดู [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
แอปไม่แจกไฟล์โมเดลในตัวติดตั้ง ผู้ใช้โหลดและยอมรับไลเซนส์ของแต่ละโมเดลเอง
