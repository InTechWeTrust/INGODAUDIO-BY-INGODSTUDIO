# INGODAUDIO 0.2.0 manual (English)

[คู่มือภาษาไทย](MANUAL.th.md)

INGODAUDIO is a local audio studio. Everything runs on your own machine; no file is uploaded. It does six jobs:

| Page | What it does | Models |
|---|---|---|
| 🎙 Transcribe & Subtitles | Speech to text, SRT / VTT / TXT subtitles, speaker names, beats / BPM / hits, split speech / music / effects | OpenThai Edge (Thai), Qwen3-ASR (other languages), Silero VAD, CAM++, Beat This!, Bandit v2 |
| 🗣 Character Voices | Design a voice from words, clone a voice from a file, pick each character's master voice, speak lines | VoxCPM2, Drama-3 Thai (manual download) |
| 🎵 Songs & BGM | Songs with lyrics, and background music without vocals | ACE-Step 1.5 XL SFT, YuE2 (manual download) |
| 💥 Sound Effects | Effects from a description, several takes | Stable Audio 3 Small-SFX / Medium |
| 📚 Library | Everything made, with cards, characters and master voices | – |
| ⚙ Settings & Models | Folders, CPU / GPU, model installs, terms | – |

Every page sends its jobs to the **Queue** on the right. One job runs at a time (one model in memory, never loaded twice), and
jobs that use the same model run one after another.

---

## 1. Install

1. Download `INGODAUDIO_0.1.0_x64-setup.exe` from the [Releases page](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/latest) and run it (per-user install, no admin rights, Thai or English; the `ingodaudio.exe` command comes in the same folder).
1. Install **FFmpeg** so that `ffmpeg` is on PATH (or enter the path of `ffmpeg.exe` in Settings).
2. Open INGODAUDIO → **⚙ Settings & Models**.
3. Set the **Models** folder (if you have INGODVDO, point to the same Models folder: files already there are used, never
   downloaded twice) and the **Library** folder.
4. Press **Install audio.cpp (58 MB)**. One build runs on the CPU and on NVIDIA / AMD / Intel GPUs (Vulkan).
5. Press **Install** on each model you need (section 8). Models marked **manual** (OpenThai, Stable Audio, Bandit v2, Drama-3, YuE2) you download yourself as section 7 says. Section 9 says which suit your machine.

![Settings](images/en-models.png)

Settings shows your machine and its tier (CPU only / 4–7 GB GPU / 8–11 GB / 12 GB and more). **Run on** chooses Auto / CPU / GPU.
Auto uses the GPU when the model fits in its memory, and the CPU for short jobs where the CPU is quicker (Small-SFX).

---

## 2. Transcribe & Subtitles

![Transcribe](images/en-transcribe.png)

1. Press **📂 Pick a file** (wav, mp3, m4a, flac, mp4, mov, mkv …).
2. Choose the **Language**: Thai uses OpenThai Edge (quick on a CPU); other or unknown languages use Qwen3-ASR (30 languages).
3. Tick **Find speakers and match characters** for speaker names. When library characters have a master voice, their names
   are used; unknown voices are S1, S2 …
4. Have the script? Open "Have the script?" and paste it: the subtitles keep the script's words and lines, timed from the sound.
5. Press **Transcribe**. Results go to `Library\subtitles\<file name>\`: `.srt`, `.vtt` (with `<v name>` speaker tags),
   `.txt` (with times and names) and `.analysis.json`.

Under the form, **Latest result for this file** shows the timeline (red = downbeat, blue = beat, yellow = hit, bottom row = speakers)
and the lines. The Thai picture in [MANUAL.th.md](MANUAL.th.md) shows a finished two-character dialogue.

Other buttons on this page:
- **Analyze beats and hits**: BPM, beats per bar, beats, downbeats, hits, speech and speakers, plus marker files for editors:
  `.markers.csv`, `.markers.edl` (DaVinci Resolve: Timeline → Import → Timeline Markers from EDL), `.markers.vdo.json` (INGODVDO).
- **Split speech / music / effects**: Bandit v2 writes `speech.wav`, `music.wav` and `sfx.wav` to `stems\`.

---

## 3. Character Voices

![Character Voices](images/en-voices.png)

**One master voice (⭐) per character.** Every line the character speaks copies it, and other apps (such as INGODVDO) read from the
library which voice is whose master.

1. Type a character name on the left and press **+** (ids c001, c002 …).
2. Give the character its first voice (the first voice becomes the master):
   - **Design a voice**: describe it in Thai or English, e.g. "elderly man, deep voice, speaks slowly, kind", plus a sample line (VoxCPM2).
   - **Clone from a file**: a 3–60 s recording, the words said in it, whose voice it is, and the consent tick.
     **Clone only your own voice or a voice whose owner agreed.** Never use it to impersonate or deceive. The consent is stored in the voice card.
3. A character may have several voices; press **Make master** on the one you want.
4. **Speak lines**: one line per sound file. Voice engine:
   - **Auto**: all lines Thai + Drama-3 Thai installed and its terms accepted → Drama-3 Thai; otherwise VoxCPM2.
   - **Drama-3 Thai**: Thai drama voice (manual download, section 7; NVIDIA GPU).
   - **VoxCPM2**: many languages, runs on a CPU (slower than real time).

Every Thai line is **heard back**: when more than 15% of the words are wrong it is made again (up to 3 tries), and its likeness to the
master is measured. Each line's tags show `text_match` (words) and `voice_match` (likeness to the master, CAM++).

---

## 4. Songs & BGM

- **Song with lyrics**: a style (English works best, e.g. `Thai pop ballad, female vocal, piano and strings, warm`) and lyrics.
  Section tags `[verse]` `[chorus]` `[bridge]` work; Thai lyrics go in as they are.
- **BGM**: the same model, no vocals.
- 5–300 seconds. Model: ACE-Step 1.5 XL SFT (wants a 12 GB GPU; runs on a CPU but very slowly), or YuE2 when you put its files in
  place and accepted its terms.
- Every track gets its BPM and beats right away; the timeline shows under the track in Recent and in the Library.

---

## 5. Sound Effects

Describe the sound in English, e.g. `a heavy wooden door slams shut, short reverb, no music`, set the length and the number of takes
(1–8). Each take has its own seed; keep the ones you like and delete the rest (🗑 moves them to the library's `trash\`, so they can be
brought back). **Small-SFX** is faster than real time even on a CPU; **Medium** sounds better and suits a GPU.

---

## 6. Library

![Library](images/en-library.png)

The folders (open them with any program):

```
Library\
  library-index.json          ← the whole library, for other apps
  characters\
    c001 Name\
      character.json
      voices\v1 calm\master.wav + master.json + ref.txt
      lines\0001.wav + 0001.json
  music\  bgm\  sfx\  stems\  recordings\
  subtitles\<file>\   analysis\<file>\
  trash\
```

Every sound has a **.json card** beside it: kind, title, character, whether it is the master, text, the model that made it, license,
seed, consent, length and analysis (beats, BPM, speakers). AI-made files are marked `ai: true`.

**Finding a character's master voice from another app:** read `library-index.json` → `characters[]` → the `voices[]` entry with
`master: true` → `file`.

---

## 7. Models you download yourself

The app runs them but **neither downloads nor hands out these models**, because their licenses carry their own conditions (revenue caps,
registration, no commercial use, or share-alike terms that bind whoever hands them out). Open the links in the app or in this table, download in your browser, and read and accept each
license yourself.

1. In Settings press a file name button (the direct file link) or **↗ Model page**, read the terms and get the files named below.
2. Press **📂 Folder** and put the files where the table says.
3. Press **Check again**: "ready" means it can be used ("other version" means the size differs from the tested file; it still runs).
4. Drama-3 and YuE2: tick **Accept the terms** in Settings and press Save.

| Model | Download page | Put it in (inside the Models folder) | Terms in short |
|---|---|---|---|
| OpenThai2.1 ASR Edge (0.14 GB, CPU) | [model page](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205) · the 5 files in [`onnx/`](https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205/tree/main/onnx) | `ASR\OpenThai2.1-ASR-Edge-20261205\onnx\` | OpenThai Community License 1.1: free below USD 10M revenue a year |
| Stable Audio 3 Small-SFX (1.68 GB, CPU fine) | [model page](https://huggingface.co/stabilityai/stable-audio-3-small-sfx) · [GGUF file](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Small-SFX-GGUF/stable-audio-3-small-sfx-q8_0.gguf) | `Audio\Stable-Audio-3-Small-SFX-GGUF\` | Stability AI Community License: free below USD 1M revenue a year, register with Stability for commercial use, + Gemma Terms · Powered by Stability AI |
| Stable Audio 3 Medium (3.58 GB, strong GPU) | [model page](https://huggingface.co/stabilityai/stable-audio-3-medium) · [GGUF file](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Stable-Audio-3-Medium-GGUF/stable-audio-3-medium-q8_0.gguf) | `Audio\Stable-Audio-3-Medium-GGUF\` | as above |
| Bandit v2 multi (149 MB) | [model page (GitHub)](https://github.com/kwatcharasupat/bandit-v2) · original weights on [Zenodo](https://zenodo.org/records/12701995) · [our ONNX conversion](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/download/models-1/bandit-v2-multi.onnx) | `Audio\bandit-v2-multi\bandit-v2-multi.onnx` | weights CC BY-SA 4.0 (share-alike: whoever passes it on must keep the same license), code Apache-2.0 · Watcharasupat et al. |
| Drama-3 Thai [Any GPU] (3.3 GB, NVIDIA 4 GB+) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | `TTS\drama-3-thai\drama3-thai-anygpu-4gb.gguf` | Fish Audio Community License 1.0: your own or consented voices, no impersonation, no training voice models on outputs, revenue below USD 500K a year · Built with Fish Audio |
| Drama-3 Thai [Max] (12.7 GB, NVIDIA 12 GB+) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | `TTS\drama-3-thai\drama3-thai-max-12gb.gguf` | as above |
| Drama-3 runtime (needed with Drama-3 Thai) | [huggingface.co/SanookAi/drama-3-thai](https://huggingface.co/SanookAi/drama-3-thai) | unzip so that `TTS\drama-3-thai\runtime\audiocpp_server.exe` exists (with its CUDA 12 DLLs) | Apache-2.0 · CUDA DLLs: NVIDIA EULA |
| Drama-3, Fish Audio original | [huggingface.co/fishaudio/drama-3](https://huggingface.co/fishaudio/drama-3) | `TTS\drama-3\drama-3.gguf` (convert to GGUF yourself) | Fish Audio Community License 1.0 |
| YuE2 3B (4.5 GB, 8 GB GPU+) | [huggingface.co/audio-cpp/Yue2-3B-GGUF](https://huggingface.co/audio-cpp/Yue2-3B-GGUF) | `Audio\YuE2-3B-GGUF\yue2-3b-q8_0.gguf`, `yue2-vae-f16.gguf` and the whole `sidecars\` folder | weights CC BY-NC 4.0 + individual creator permission: for individuals; companies need their own license |

---

## 8. Models the app installs (open licenses)

These models' licenses let anyone pass them on with credit and put no condition of their own on the app (MIT, Apache-2.0). Press **Install** in the app (it downloads from the sources in the table), or download them yourself and put them where the table says. The app checks every file's size and SHA-256.

| Model | Does | Size | License | Model page | File → put in (inside the Models folder) |
|---|---|---|---|---|---|
| Qwen3-ASR 1.7B Q8_0 | Speech to text, 30 languages | 2.47 GB | Apache-2.0 | [HF](https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/main/Qwen3-ASR-1.7B-GGUF) | [qwen3-asr-1.7b-q8_0.gguf](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/Qwen3-ASR-1.7B-GGUF/qwen3-asr-1.7b-q8_0.gguf) → `ASR\Qwen3-ASR-1.7B-GGUF\` |
| Silero VAD v5 | Finds speech | 2 MB | MIT | [GitHub](https://github.com/snakers4/silero-vad) | [silero_vad.onnx](https://github.com/snakers4/silero-vad/raw/master/src/silero_vad/data/silero_vad.onnx) → `Audio\Silero-VAD\` |
| CAM++ zh_en | Speakers, character matching, voice likeness | 28 MB | Apache-2.0 | [ModelScope](https://www.modelscope.cn/models/iic/speech_campplus_sv_zh_en_16k-common_advanced) | [ONNX (sherpa-onnx)](https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx) → `Audio\CAMPlusPlus\` |
| Beat This! final0 | Beats, downbeats, BPM | 83 MB | MIT | [GitHub](https://github.com/CPJKU/beat_this) | [beat_this_final0.onnx](https://github.com/InTechWeTrust/INGODAUDIO-BY-INGODSTUDIO/releases/download/models-1/beat_this_final0.onnx) (our ONNX export) → `Audio\Beat-This\` |
| VoxCPM2 Q8_0 | Voice design, cloning, lines | 2.96 GB | Apache-2.0 (no impersonation or fraud) | [HF](https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/main/VoxCPM2-GGUF) | [voxcpm2-q8_0.gguf](https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/main/VoxCPM2-GGUF/voxcpm2-q8_0.gguf) → `TTS\VoxCPM2\` |
| ACE-Step 1.5 XL SFT Q8 DiT | Songs + BGM | 10.7 GB | MIT | [HF (original)](https://huggingface.co/ACE-Music/acestep-v15-xl-sft) | [ace-step-1.5-xl-sft-q8dit.gguf](https://huggingface.co/CaptainArni/audio.cpp-gguf/resolve/main/ACE-Step1.5-GGUF/xl-sft-q8dit/ace-step-1.5-xl-sft-q8dit.gguf) → `Audio\ACE-Step-1.5-XL-SFT-GGUF\` |
| audio.cpp v0.9.8-mr3-acemusic | Runs the GGUF models (CPU + Vulkan) | 58 MB | Apache-2.0 (ShugoAI) | [GitHub](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.8-mr3-acemusic) | `audio-v0.9.8-mr3-acemusic-bin-windows-x64-vulkan-portable.zip` → `Runtime\audio.cpp\` |

---

## 9. Which models for which machine

| Machine | Works well | Slow / not advised |
|---|---|---|
| CPU only | Thai transcription, subtitles, beat analysis, speakers, stems, Small-SFX | VoxCPM2 (slower than real time), Qwen3-ASR (slow), XL music (very slow) |
| 4–7 GB GPU | + VoxCPM2, Qwen3-ASR, Drama-3 Thai Any GPU (NVIDIA) | XL music (falls back to the CPU) |
| 8–11 GB GPU | + Medium SFX, YuE2 | XL music, Drama-3 Max |
| 12 GB GPU and more | every model | – |

Measured on an RTX 5090 + Core Ultra 7 270K (18 Dec 2026):

| Job | Time |
|---|---|
| Thai transcription, 11 s with speakers (OpenThai Edge, CPU) | 1.2 s |
| Transcription, 11 s (Qwen3-ASR, GPU) | 5.8 s |
| Beat analysis of a 30 s track | 1.8 s |
| Voice design, VoxCPM2 (with model load) | 12.2 s |
| 2 lines, VoxCPM2 / Drama-3 Thai Any GPU (with load) | 5.9 / 47.2 s |
| Small-SFX 4 s × 2 takes (CPU) / Medium 8 s (GPU) | 8.6 / 4.9 s |
| 30 s BGM / 45 s song (ACE-Step XL SFT) | 35.5 / 36.2 s |
| Stems of an 8 s file (Bandit v2, CPU) | 7.8 s |

---

## 10. The `ingodaudio` command (for scripts and other apps)

Add `--json` to any command. Examples:

```powershell
ingodaudio info
ingodaudio doctor
ingodaudio transcribe "clip.mp4" --language th
ingodaudio analyze "song.wav"
ingodaudio character "Old Man"
ingodaudio design "Old Man" v1 --desc "elderly man, deep voice, speaks slowly" --text "Listen to me first, kid."
ingodaudio speak "Old Man" --line "Sit down first." --line "We'll go tomorrow."
ingodaudio music "calm acoustic guitar, warm" --bgm --seconds 60
ingodaudio sfx "door slams shut, no music" --seconds 3 --takes 3
ingodaudio separate "film.mp4"
ingodaudio library --json
```

`ingodaudio doctor` checks everything a job needs (FFmpeg, audio.cpp, the library, model files) without running a model.

---

## 10.1 GODO, the in-app agent

![](images/th-godo.png)

Press the round button at the bottom right and ask in plain words, e.g. “add a character Auntie Daeng, a som tam vendor, design her voice and have her say: here comes your som tam”. GODO adds the character, queues the jobs, waits for them and tells you where the files are.

- Model work (transcribe, design/clone voices, speak, music, effects, stems) and stopping a job **ask first**: press Allow / Decline, or tick **Autopilot**.
- GODO cannot change settings, download models or delete files.
- **Brain**: Settings & Models → GODO's brain. Default **GPT-6-Luna, high effort**, on your own ChatGPT account: press **Connect ChatGPT account**; the app opens OpenAI's page and shows a one-time code to enter after you sign in (no Codex CLI, the app never sees your password). Or pick an OpenAI-compatible model on this PC.
- From the command line: `ingodaudio brain login`, then `ingodaudio godo "a 3-second door slam"`.

Everything about GODO: [GODO.md](GODO.md)

---

## 11. Troubleshooting

| Symptom | Do this |
|---|---|
| "FFmpeg could not read …" | Install FFmpeg or enter the path of `ffmpeg.exe` in Settings |
| "audio.cpp: …" while making music / effects / voices | See the log in `%TEMP%\ingodaudio\` · set **Run on** to CPU · update the GPU driver |
| Drama-3 cannot be chosen | It needs the GGUF and the runtime, the terms ticked, and an NVIDIA GPU |
| Speakers are S1, S2 | The characters have no master voice yet, or the voices are not close enough to it |
| "other version" | The file size differs from the tested file; it still runs, results may differ. `ingodaudio verify <id>` checks SHA-256 |

---

## 12. License

The app: Business Source License 1.1 (see [LICENSE](../LICENSE)). Each model has its own license (see
[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)). The installer ships no model files; you download each model and accept its
license yourself.
