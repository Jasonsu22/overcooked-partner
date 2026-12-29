"""Microphone -> speech detection -> Qwen3-ASR, all on this Mac. One JSON line per result on stdout.

{"utt": 3, "kind": "early", "text": "...", "since_speech_ms": 310, "asr_ms": 110}
kind: partial (still talking, only good for "stop"), early (short pause), final (long pause).
Audio stays in memory. `--wav a.wav b.wav` plays files through the same path in real time, for tests.
"""
import collections, glob, json, os, queue, subprocess, sys, threading, time
import numpy as np
os.environ["HF_HUB_OFFLINE"] = "1"
HERE = os.path.dirname(os.path.abspath(__file__)); HUB = os.path.expanduser("~/.cache/huggingface/hub/")
RATE, N = 16000, 512                       # 32 ms frames
START, KEEP = 0.5, 0.35                    # speech probability to open and to stay open
EARLY, FINAL, PARTIAL = 7, 20, 14          # frames: 224 ms and 640 ms of silence, 448 ms between partials
real_out = os.fdopen(os.dup(1), "w", buffering=1); os.dup2(2, 1)   # library prints must not break the protocol
def emit(**k): real_out.write(json.dumps(k, ensure_ascii=False) + "\n"); real_out.flush()
def snap(name): return glob.glob(HUB + name + "/snapshots/*")[0]

class Vad:
    def __init__(self):
        import onnxruntime as ort
        o = ort.SessionOptions(); o.intra_op_num_threads = o.inter_op_num_threads = 1
        self.s = ort.InferenceSession(snap("models--onnx-community--silero-vad") + "/onnx/model.onnx", o, providers=["CPUExecutionProvider"])
        self.state, self.ctx, self.sr = np.zeros((2, 1, 128), "f4"), np.zeros(64, "f4"), np.array(RATE, "i8")
    def __call__(self, x):
        p, self.state = self.s.run(None, {"input": np.concatenate([self.ctx, x])[None], "state": self.state, "sr": self.sr})
        self.ctx = x[-64:]; return float(p[0, 0])

mic = None
def follow_parent():   # never keep the microphone open after the agent is gone
    parent = os.getppid()
    while os.getppid() == parent: time.sleep(0.5)
    if mic: mic.kill()
    os._exit(0)

def frames(paths):
    global mic
    if paths:
        import wave
        for f in paths:
            w = wave.open(f); a = np.frombuffer(w.readframes(w.getnframes()), "<i2"); a = np.concatenate([np.zeros(RATE // 2, "i2"), a, np.zeros(RATE * 5 // 4, "i2")])
            t = time.time()
            for i in range(0, len(a) - N, N):
                time.sleep(max(0, t + (i + N) / RATE - time.time())); yield a[i:i + N]
        return
    while True:
        p = mic = subprocess.Popen([HERE + "/mic"], stdout=subprocess.PIPE)
        while len(b := p.stdout.read(N * 2)) == N * 2: yield np.frombuffer(b, "<i2")
        if (code := p.wait()) != 3: sys.exit(f"microphone stopped ({code})")   # 3: headphones changed, start again

def main():
    threading.Thread(target=follow_parent, daemon=True).start()
    from mlx_audio.stt.utils import load_model
    asr = load_model(snap("models--mlx-community--Qwen3-ASR-0.6B-8bit")); asr.generate(np.zeros(RATE, "f4"), max_tokens=4); vad = Vad()
    q = queue.Queue()
    def feed():
        try:
            for f in frames(sys.argv[2:] if sys.argv[1:2] == ["--wav"] else None): q.put((time.time(), f))
        finally: q.put(None)
    threading.Thread(target=feed, daemon=True).start(); emit(kind="ready")
    pre = collections.deque(maxlen=10); buf = []; quiet = voiced = since = utt = 0; talking = False; last_voice = 0.0
    def hear(kind):
        a = np.concatenate(buf); t = time.time(); r = asr.generate(a, max_tokens=60).text.strip(); now = time.time()
        if r: emit(utt=utt, kind=kind, text=r, since_speech_ms=round((now - last_voice) * 1000), asr_ms=round((now - t) * 1000))
    while (item := q.get()) is not None:
        at, raw = item; x = raw.astype("f4") / 32768; p = vad(x)
        if not talking:
            pre.append(x); voiced = voiced + 1 if p > START else 0
            if voiced >= 2: talking, buf, quiet, since, last_voice = True, list(pre), 0, 0, at; utt += 1
            continue
        buf.append(x); since += 1
        if p > KEEP: quiet, last_voice = 0, at
        else: quiet += 1
        if quiet == EARLY: hear("early"); since = 0
        elif quiet >= FINAL or len(buf) * N > 12 * RATE:
            hear("final"); talking = False; voiced = 0; pre.clear()
        elif quiet == 0 and since >= PARTIAL and q.qsize() < 3: hear("partial"); since = 0
main()
