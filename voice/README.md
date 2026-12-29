# Voice chat, all on this Mac (28 Dec 2026)
- Talk: `./chat.sh` (Ctrl+C ends and saves). Erase memory: `./chat.sh --forget`. Clone a voice: `./record-voice.sh`.
- Silero -> Qwen3-ASR 0.6B -> Qwen3.5-4B 4-bit -> Qwen3-TTS 1.7B Base 4-bit, voice from `samples/ref-default.wav` (synthetic) or `my-voice/`.
- Memory is plain text in `memory.json`: facts plus the last 12 messages.
- Wait after you stop, recorded speech, game running: 0.65-0.88 s (5 replies). Work starts 128 ms into a pause and is thrown away if you go on.
- 224 ms end-of-turn (near XiaoZhi's 200) was tried: it cut sentences apart and was not faster.
- While the game fills the GPU the voice is made at about 1x real time, so long replies may stutter.
- Not yet tested: real microphone with speakers (hearing itself, being interrupted). Not joined with the game agent yet.
- Edge voices (`samples/edge.py`): online, about 1.6 s to the first sound here.
