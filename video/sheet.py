"""sheet.py NAME T...  still frames side by side, two across"""
import subprocess,sys
n,ts=sys.argv[1],sys.argv[2:]
for p in [subprocess.Popen(["nice","./video","still",t,f"stills/s_{t}.png"]) for t in ts]: p.wait()
f="".join(f"[{i}]scale=960:-1[a{i}];" for i in range(len(ts)))+"".join(f"[a{i}]" for i in range(len(ts)))+f"xstack=inputs={len(ts)}:layout="+"|".join(f"{i%2*960}_{i//2*540}" for i in range(len(ts)))+":fill=black"
subprocess.run(["ffmpeg","-v","error",*sum((["-i",f"stills/s_{t}.png"] for t in ts),[]),"-filter_complex",f,"-y",f"stills/{n}.png"],check=True)
