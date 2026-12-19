# GODO (โกโด)

<img src="images/godo.png" alt="GODO" width="160">

GODO is the agent inside INGODAUDIO, the same agent as INGODVDO's. You tell it what you want in plain words; it works the
app step by step with the same jobs and library calls as the window and the `ingodaudio` command, shows every step, and
asks before anything that loads a model or stops work.

โกโดคือผู้ช่วยในแอป ตัวเดียวกับใน INGODVDO สั่งเป็นภาษาคนได้เลย โกโดจะทำงานทีละขั้นด้วยงานชุดเดียวกับหน้าต่างและคำสั่ง
`ingodaudio` แสดงทุกขั้น และถามก่อนทุกครั้งที่จะโหลดโมเดลทำงานหรือหยุดงาน

## Using it / วิธีใช้

1. Press the round GODO button in the bottom-right corner. / กดปุ่มกลมมุมขวาล่าง
2. Type a request and press Enter (Shift+Enter for a new line). / พิมพ์แล้วกด Enter (Shift+Enter ขึ้นบรรทัดใหม่)
3. Open any step line to see what the app returned. / กดบรรทัดขั้นตอนเพื่อดูผล
4. When GODO asks before a step, choose **Allow** or **Decline**. / กด **อนุญาต** หรือ **ไม่อนุญาต**
5. **Stop** ends the turn after the current step. **Autopilot** runs model work without asking. / **หยุด** และ **ทำต่อเองไม่ต้องถาม**
6. ⚙ holds standing instructions GODO follows in every chat (e.g. “speak Thai lines with Drama-3”). / ⚙ คำสั่งประจำ

Chats are saved in `%APPDATA%\INGODAUDIO\godo\*.json`. The list button shows earlier chats, ＋ starts a new one.
/ แชตเก็บใน `%APPDATA%\INGODAUDIO\godo`

Examples / ตัวอย่าง:

- สร้างตัวละคร ลุงแก่ เสียงชายไทยวัย 60 เสียงแหบ ใจดี แล้วให้พูดว่า “สวัสดีหลานๆ วันนี้ฝนตกนะ”
- ถอดเสียง `D:\clips\ep1.mp4` เป็นซับไทย แล้วสรุปว่าใครพูดอะไร
- Make a 3-second wooden door slam, three takes to choose from
- ทำ BGM ลูกทุ่งสนุกๆ 60 วินาที ไม่มีเสียงร้อง

## What GODO may do / ขอบเขต

| Kind | Steps | Asks first |
| --- | --- | --- |
| Look | `info`, `models`, `links`, `library`, `jobs`, `wait_job`, `read_text` (SRT, VTT, TXT, JSON, EDL the app wrote) | no |
| Library data | `character_add`, `set_master` | no |
| Model work (queued, one at a time) | `transcribe`, `analyze`, `design_voice`, `clone_voice`, `speak`, `music`, `sfx`, `separate` | **yes** |
| Stop work | `cancel_job` | **yes** |

GODO cannot change settings, install or download models, delete files or read the app's settings. A job whose model is
not in the Models folder fails at once with the reason; for a model you download yourself GODO shows its links. The full
list is in [`crates/godo/src/tools.rs`](../crates/godo/src/tools.rs). One request may take up to 16 brain rounds (64 on
autopilot); then GODO pauses and you can say “continue”. Long chats are folded into a short summary.

/ โกโดแก้การตั้งค่า โหลดโมเดล หรือลบไฟล์ไม่ได้ ถ้าโมเดลยังไม่อยู่ในโฟลเดอร์ จะแจ้งเหตุผลและลิงก์ให้โหลดเอง

## Brain / สมอง

Default: **GPT-6-Luna, high effort**, on your own ChatGPT account. Set it in **Settings & Models → GODO's brain**:

- **ChatGPT account**: press **Connect ChatGPT account**. The app opens OpenAI's sign-in page and shows a one-time code; sign
  in to ChatGPT in the browser and enter the code (OAuth device sign-in, the way INGODVDO and Hermes Agent do it). No
  Codex CLI is needed and your password never reaches the app. The sign-in is kept in `%APPDATA%\INGODAUDIO\codex`, apart
  from the Codex CLI's and INGODVDO's. Then pick any model the account has and its reasoning effort. GODO's chat text goes
  to OpenAI; your sound files do not.
- **A model on this PC**: any OpenAI-compatible endpoint on `127.0.0.1` (llama-swap, LM Studio, llama.cpp server). Nothing
  leaves the PC.

/ ค่าเริ่มต้น GPT-6-Luna คิดระดับ high ในบัญชี ChatGPT ของคุณเอง: ตั้งค่า & โมเดล → สมองของ GODO → เชื่อมบัญชี ChatGPT
แอปเปิดหน้า OpenAI และขึ้นรหัสครั้งเดียว ล็อกอินในเบราว์เซอร์แล้วใส่รหัส ไม่ต้องลง Codex CLI แอปไม่เห็นรหัสผ่าน
หรือเลือกโมเดลในเครื่องนี้ (OpenAI-compatible บน 127.0.0.1) ไม่มีอะไรออกนอกเครื่อง

## From the command line / จากคำสั่ง

```powershell
ingodaudio brain login                      # link + one-time code
ingodaudio brain status
ingodaudio brain models                     # what the account may use
ingodaudio brain use gpt-6-luna --effort high
ingodaudio brain local --url http://127.0.0.1:1234/v1 --model qwen4-35b-a3b@basalt
ingodaudio godo "ทำเสียงประตูไม้ปิดดังปัง 3 วินาที"
ingodaudio godo --chat <id> --approve       # or --decline
ingodaudio godo "make BGM for a rainy night, 60 s" --autopilot
```

`--json` returns the whole turn: `outcome` (`replied`, `approval` with the waiting `steps`, `paused`, `stopped` or
`brain_trouble`) and the `session`. Jobs started by `ingodaudio godo` run inside that command, which waits for them
(`wait_job`) before it ends.
