"""Talk with the agent, no game. Everything runs on this Mac: Silero (when you speak) -> Qwen3-ASR (words) -> Qwen3.5-4B (reply) -> Qwen3-TTS (voice).
chat.py            microphone and speakers
chat.py --test a.wav b.wav    recorded speech, silent, prints timings; memory is not touched"""
import collections, copy, glob, json, os, queue, re, subprocess, sys, threading, time, wave
import numpy as np
os.environ["HF_HUB_OFFLINE"] = "1"
V = os.path.dirname(os.path.abspath(__file__)); HUB = os.path.expanduser("~/.cache/huggingface/hub/"); MEM = os.environ.get("CHAT_MEM") or V + "/memory.json"   # CHAT_MEM: another file, for tests
TEST = sys.argv[2:] if sys.argv[1:2] == ["--test"] else None
KEEP = TEST is None or "CHAT_MEM" in os.environ
RATE, N, OUT = 16000, 512, 24000
EARLY, END = 4, 10                          # 128 ms of quiet: prepare an answer in silence. 320 ms: your turn is over, say it.
                                            # A shorter END cuts sentences at a breath and gains nothing: preparing takes longer than that anyway
def snap(n): return glob.glob(HUB + n + "/snapshots/*")[0]
PERSONA = """你是用户的好朋友兼游戏搭子，正在和用户语音聊天。你们常一起玩《胡闹厨房2》（Overcooked 2），你操控二号厨师，和用户配合做菜；现在没在玩，只是聊天。你活泼、贴心、有点小幽默，会记得对方说过的事。
规则：
- 像真人聊天那样说话：一次只说一到两句短句，口语化，可以用“哎”“嗯”“哈哈”。
- 对方说中文就用中文回答，对方说英文就用英文回答。
- 先回应对方说的内容和情绪，不要每次都反问，不要说教，不要列清单。
- 只输出要说出口的话：不要表情符号、括号动作、星号或标题。
- 听到的文字来自语音识别，可能有同音错字，按意思理解；实在听不懂就自然地请对方再说一遍。
- 用户问你记不记得某件事时，只能根据上面的对话和“你记得关于用户的事”回答，直接说出那件事；如果里面没有，就老实说不记得了，请对方再告诉你。绝不编造。
- 被认真问到时，坦白说自己是 AI。"""

class Vad:
    def __init__(self):
        import onnxruntime as ort
        o = ort.SessionOptions(); o.intra_op_num_threads = o.inter_op_num_threads = 1
        self.s = ort.InferenceSession(snap("models--onnx-community--silero-vad") + "/onnx/model.onnx", o, providers=["CPUExecutionProvider"])
        self.state, self.ctx, self.sr = np.zeros((2, 1, 128), "f4"), np.zeros(64, "f4"), np.array(RATE, "i8")
    def __call__(self, x):
        p, self.state = self.s.run(None, {"input": np.concatenate([self.ctx, x])[None], "state": self.state, "sr": self.sr}); self.ctx = x[-64:]; return float(p[0, 0])

class Player:
    """Plays queued audio; `stop` cuts it off at once."""
    def __init__(self, mute):
        self.lock, self.buf, self.mute, self.until, self.hold, self.started, self.gaps = threading.Lock(), np.zeros(0, "f4"), mute, 0.0, False, None, 0.0
        if not mute:
            import sounddevice as sd
            self.s = sd.OutputStream(samplerate=OUT, channels=1, dtype="float32", blocksize=480, callback=self.cb); self.s.start()
    def cb(self, out, n, *_):
        with self.lock: k = 0 if self.hold else min(n, len(self.buf)); out[:k, 0] = self.buf[:k]; out[k:, 0] = 0; self.buf = self.buf[k:]
    def add(self, x):
        with self.lock:
            if self.mute and self.started and not self.hold and 0 < self.until < time.time(): self.gaps += time.time() - self.until   # silence inside a reply
            if self.mute and not self.hold: self.until = max(self.until, time.time()) + len(x) / OUT
            else: self.buf = np.concatenate([self.buf, x])
            if not self.hold and self.started is None: self.started = time.time()
    def release(self):                      # your turn is really over: what was prepared may be heard
        with self.lock:
            self.hold = False
            if len(self.buf) and self.started is None: self.started = time.time()
            if self.mute: self.until = max(self.until, time.time()) + len(self.buf) / OUT; self.buf = self.buf[:0]
    def left(self): return 0 if self.hold else max(0, self.until - time.time()) if self.mute else len(self.buf) / OUT
    def stop(self):
        self.until = 0.0
        with self.lock: self.buf = self.buf[:0] if self.hold else self.buf[:240] * np.linspace(1, 0, len(self.buf[:240]), dtype="f4")

mic = None
def follow_parent():                        # never keep the microphone open after the terminal is gone
    p = os.getppid()
    while os.getppid() == p: time.sleep(0.5)
    if mic: mic.kill()
    os._exit(0)
def frames():
    global mic
    if TEST is not None:
        for f in TEST:
            while not idle.is_set() or player.left() > 0: time.sleep(N / RATE); yield np.zeros(N, "i2")   # a polite speaker: quiet until the reply is finished
            w = wave.open(f); a = np.concatenate([np.zeros(RATE // 3, "i2"), np.frombuffer(w.readframes(w.getnframes()), "<i2"), np.zeros(RATE, "i2")]); t = time.time()
            for i in range(0, len(a) - N, N): time.sleep(max(0, t + (i + N) / RATE - time.time())); yield a[i:i + N]
            for _ in range(10): time.sleep(N / RATE); yield np.zeros(N, "i2")
        return
    while True:
        mic = p = subprocess.Popen([V + "/mic"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, start_new_session=True)   # Ctrl+C must reach the chat first, so it can save
        while len(b := p.stdout.read(N * 2)) == N * 2: yield np.frombuffer(b, "<i2")
        if (c := p.wait()) != 3: print(f"The microphone stopped ({c}). Allow it in System Settings > Privacy & Security > Microphone."); os._exit(1)

turns, cut, idle = queue.Queue(), threading.Event(), threading.Event(); idle.set(); player = None
def ears():
    """Finds where you start and stop talking. Talking over the agent makes it stop."""
    turn = None; vad = Vad(); pre = collections.deque(maxlen=12); buf = []; talking = False; voiced = quiet = 0; last = 0.0
    for raw in frames():
        x = raw.astype("f4") / 32768; p = vad(x); now = time.time(); speaking = player.left() > 0
        if not talking:
            pre.append(x); voiced = voiced + 1 if p > (0.7 if speaking else 0.5) else 0
            if voiced >= (6 if speaking else 2):       # surer before interrupting, so its own echo does not count
                talking, buf, quiet, last = True, list(pre), 0, now; cut.set(); player.stop()
            continue
        buf.append(x)
        if p > 0.35:
            if quiet >= EARLY: cut.set(); player.stop()      # you went on: forget the prepared answer
            quiet, last = 0, now
        else: quiet += 1
        long = len(buf) * N > 25 * RATE
        if quiet == EARLY or (long and quiet < EARLY): idle.clear(); player.hold, player.started, player.until = True, None, 0.0; turn = {"audio": np.concatenate(buf), "last": last, "over": False}; turns.put(turn)
        if quiet >= END or long:
            if turn: turn["over"] = True
            player.release(); talking, voiced = False, 0; pre.clear()
    turns.put(None)

def main():
    global player
    print("Loading the models...", flush=True); t = time.time()
    import mlx.core as mx
    from mlx_audio.stt.utils import load_model as load_asr
    from mlx_audio.tts.utils import load_model as load_tts
    from mlx_lm import load, stream_generate
    from mlx_lm.models.cache import make_prompt_cache
    from mlx_lm.sample_utils import make_sampler
    asr = load_asr(snap("models--mlx-community--Qwen3-ASR-0.6B-8bit")); llm, tok = load(snap("models--mlx-community--Qwen3.5-4B-MLX-4bit")); tts = load_tts(snap("models--mlx-community--Qwen3-TTS-12Hz-1.7B-Base-4bit"))
    mx.set_wired_limit(min(9 << 30, int(mx.device_info()["max_recommended_working_set_size"])))
    mine = V + "/my-voice/me-clean.wav"
    ref, said = (mine, open(V + "/my-voice/me.txt").read().strip()) if os.path.exists(mine) and os.path.exists(V + "/my-voice/me.txt") else (V + "/samples/ref-default.wav", "哎呀，你终于来啦！")   # a short clip starts faster
    w = wave.open(ref); ref_a = mx.array(np.frombuffer(w.readframes(w.getnframes()), "<i2").astype("f4") / 32768); assert w.getframerate() == OUT and w.getnchannels() == 1
    mem = json.load(open(MEM)) if os.path.exists(MEM) and KEEP else {"facts": [], "recent": []}
    hist = list(mem["recent"])[-12:]; fresh = 0
    def system():
        f = "\n".join("- " + x for x in mem["facts"]); return PERSONA + (f"\n\n你记得关于用户的事：\n{f}" if f else "")
    def ids(msgs): return list(tok.apply_chat_template([{"role": "system", "content": system()}, *msgs], add_generation_prompt=True, enable_thinking=False))
    ready = [None, []]                      # model state with the conversation so far already read
    def prepare():
        a, b = ids(hist + [{"role": "user", "content": "a"}]), ids(hist + [{"role": "user", "content": "你"}]); n = next(i for i, (p, q) in enumerate(zip(a, b)) if p != q)
        c = make_prompt_cache(llm); mx.eval(llm(mx.array(a[:n])[None], cache=c)); mx.eval([x.state for x in c]); ready[:] = [c, a[:n]]
    def think(text, limit=110, temp=0.8):
        full = ids(hist + [{"role": "user", "content": text if re.search(r"[\u4e00-\u9fff]", text) else text + "\n(Reply only in English, in one or two short sentences.)"}]); c, pre = ready
        if c is not None and full[:len(pre)] == pre: c, full = copy.deepcopy(c), full[len(pre):]
        else: c = make_prompt_cache(llm)
        for r in stream_generate(llm, tok, full, max_tokens=limit, prompt_cache=c, sampler=make_sampler(temp=temp, top_p=0.9)): yield r.text
    def speak(text, step=0.3):
        zh = bool(re.search(r"[\u4e00-\u9fff]", text))
        for r in tts.generate(text=text, ref_audio=ref_a, ref_text=said, lang_code="chinese" if zh else "english", stream=True, streaming_interval=step): yield np.array(r.audio).reshape(-1).astype("f4")
    def clean(s): return re.sub(r"[*#_`~]|[（(][^）)]*[）)]|[\U0001F000-\U0001FFFF\u2600-\u27BF]", "", s).strip()
    def split(s, first):                    # say the first clause early, then whole sentences
        for m in re.finditer(r"[。！？!?\n]|\.(?=\s)|[，,；;]", s):
            strong = m.group() not in "，,；;"; n = len(re.sub(r"[^\w\u4e00-\u9fff]", "", s[:m.end()])); zh = bool(re.search(r"[\u4e00-\u9fff]", s))
            if (strong and n >= 2) or (first and n >= (2 if zh else 8)) or n >= (28 if zh else 90): return s[:m.end()], s[m.end():]
        return None
    def remember():
        nonlocal fresh
        if KEEP and fresh:
            talk = "\n".join(("用户：" if m["role"] == "user" else "你：") + m["content"] for m in hist[-24:]); known = "\n".join(mem["facts"]) or "（无）"
            ask = [{"role": "system", "content": "你负责整理长期记忆。根据已知信息和新对话，输出更新后的关于用户的事实清单：姓名、喜好、正在做的事、约定、重要经历。每行一条，简短，最多20条。只写用户明确说过的，不要猜测，不要记密码、证件号、银行卡等敏感信息。没有就输出：无"}, {"role": "user", "content": f"已知：\n{known}\n\n新对话：\n{talk}"}]
            out = "".join(r.text for r in stream_generate(llm, tok, list(tok.apply_chat_template(ask, add_generation_prompt=True, enable_thinking=False)), max_tokens=400))
            facts = [x.strip("-•* 　").strip() for x in out.splitlines()]; facts = [x for x in facts if 1 < len(x) < 90 and x not in ("无", "（无）")][:20]
            if facts: mem["facts"] = facts
            fresh = 0
        if KEEP:
            mem["recent"] = hist[-12:]; tmp = MEM + ".tmp"; json.dump(mem, open(tmp, "w"), ensure_ascii=False, indent=1); os.chmod(tmp, 0o600); os.replace(tmp, MEM)
    asr.generate(np.zeros(RATE, "f4"), max_tokens=4); list(speak("你好呀。")); list(think("你好", 4)); prepare()   # the first run of each is slow: not on your time
    player = Player(TEST is not None); threading.Thread(target=follow_parent, daemon=True).start(); threading.Thread(target=ears, daemon=True).start()
    print(f"Ready in {time.time() - t:.0f}s. Just talk, in Chinese or English. Talk over the agent to interrupt. Ctrl+C ends the chat.\n", flush=True)
    waits, kept = [], ""
    try:
        while (turn := turns.get()) is not None:
            audio, ended = turn["audio"], turn["last"]
            if not turns.empty(): continue          # a longer version of the same sentence is waiting
            cut.clear(); a = asr.generate(audio, max_tokens=120, system_prompt="胡闹厨房 Overcooked，寿司那一关，切菜，米饭，上菜，订单，厨师").text.strip(); t1 = time.time()
            if not re.search(r"\w", a):
                if not kept or cut.is_set(): idle.set(); continue   # only a noise
                a = ""
            text = (kept + " " + a).strip(); kept = ""
            rest, reply, first, gap, t2 = "", "", True, None, None
            def out(piece):
                nonlocal gap, first, reply
                piece = clean(piece)
                if not re.search(r"\w", piece): return
                for x in speak(piece, 0.08 if first else 0.3):
                    if cut.is_set(): return
                    if gap is None: gap = time.time() - ended
                    player.add(x)
                first = False; reply += piece
            for s in think(text):
                if cut.is_set(): break
                rest += s
                while (c := split(rest, first)) and not cut.is_set():
                    t2 = t2 or time.time(); piece, rest = c; out(piece)
            if rest and not cut.is_set(): t2 = t2 or time.time(); out(rest)
            def dropped():                          # cut off before a sound was heard
                nonlocal kept
                if not (cut.is_set() and player.started is None): return False
                if turn["over"]: kept = text        # that sentence was complete: answer it together with the next one
                return True                         # otherwise the whole sentence comes again
            if dropped(): continue
            while player.hold and not cut.is_set(): time.sleep(0.005)
            if dropped(): continue
            print(f"You:   {text}", flush=True)
            hist += [{"role": "user", "content": text}, {"role": "assistant", "content": reply or "嗯。"}]; hist[:] = hist[-24:]; fresh += 1
            if gap is not None: ready_at, gap = gap, player.started - ended; waits.append(gap); print(f"Agent: {reply}{' (interrupted)' if cut.is_set() else ''}\n       [{gap:.2f}s after you stopped: {t1 - ended:.2f} hearing, {(t2 or t1) - t1:.2f} thinking, {ready_at - (t2 or t1) + ended:.2f} voice]", flush=True)
            prepare(); idle.set()
            if fresh >= 8:
                while player.left() > 0 and turns.empty(): time.sleep(0.05)
                if turns.empty(): remember(); prepare()
    except KeyboardInterrupt: print("\nSaving what I should remember...", flush=True)
    player.stop(); remember()
    if waits: print(f"{len(waits)} replies, typical wait {np.median(waits):.2f}s, slowest {max(waits):.2f}s. {f'Silence inside replies {player.gaps:.1f}s. ' if TEST is not None else ''}Peak model memory {mx.get_peak_memory() / 1e9:.1f} GB")
    if mic: mic.kill()
    os._exit(0)
main()
