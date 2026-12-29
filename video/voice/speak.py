"""speak.py VOICE [KEYS]   the narration, one wav per line, with the Qwen speech model on this Mac; then read back by the recogniser"""
import json,sys,os,glob,time,numpy as np,scipy.io.wavfile as wf,scipy.signal as ss
from mlx_audio.tts.utils import load_model
v=sys.argv[1]; L=json.load(open("lines.json")); keys=sys.argv[2].split(",") if len(sys.argv)>2 else list(L)
H=os.path.expanduser("~/.cache/huggingface/hub/models--mlx-community--"); P=lambda n: glob.glob(H+n+"/snapshots/*")[0]
m=load_model(P("Qwen3-TTS-12Hz-1.7B-CustomVoice-8bit")); os.makedirs(v,exist_ok=True)
HOW="Speak like a friendly person telling a friend about a fun project: warm, relaxed, lightly amused, natural pauses, unhurried, never like an advert."
for k in keys:
    t=time.time(); a=np.concatenate([np.array(r.audio).reshape(-1) for r in m.generate(text=L[k],voice=v,instruct=HOW,lang_code="english",temperature=.8)]); sr=m.sample_rate
    e=np.convolve(np.abs(a),np.ones(480)/480,"same"); on=np.where(e>.006)[0]; a=a[max(0,on[0]-1200):on[-1]+4800]; a=a/np.sqrt(np.mean(a[np.abs(a)>.01]**2))*.11; a=np.clip(a,-.95,.95); a[-1200:]*=np.linspace(1,0,1200); wf.write(f"{v}/{k}.wav",sr,a.astype("f4")); print(k,f"{len(a)/sr:.1f}s",f"made in {time.time()-t:.0f}s",flush=True)
from mlx_audio.stt.utils import load_model as la
q=la(P("Qwen3-ASR-0.6B-8bit"))
for k in keys: sr,a=wf.read(f"{v}/{k}.wav"); print(k,"|",q.generate(ss.resample_poly(a,2,3).astype("f4"),max_tokens=160).text.strip())
