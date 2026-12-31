"""Start a two-player round in the modded game:  startround.py [--level s_sushi_1_4] [--fresh]
The mod does the menus from inside the game, so it works in the background. --fresh waits for a running round to end first."""
import json,os,random,socket,subprocess,sys,time
from feed import run
GAME=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def scene():
    try: return run(0.15)[-1][1]
    except Exception: return {"scene":None}
want=sys.argv[sys.argv.index("--level")+1] if "--level" in sys.argv else None
now=scene()
if want and "--fresh" not in sys.argv and now.get("elapsed") is not None and now["scene"]!=want: # another kitchen was asked for: a round cannot be left from here, so open the game anew
    print("Leaving",now["scene"],"for",want,flush=True); subprocess.run([GAME+"/test-tools/game.sh","stop"])
    t=time.time()
    while scene()["scene"] is not None and time.time()-t<15: time.sleep(0.5)
if scene()["scene"] is None:
    if subprocess.run(["pgrep","-f","^"+GAME+"/Overcooked2.app/Contents/MacOS"],capture_output=True).returncode:
        subprocess.Popen([GAME+"/start.sh"],stdout=open(GAME+"/launch.log","w"),stderr=subprocess.STDOUT,start_new_session=True)
    t=time.time()
    while scene()["scene"] in (None,"Ident") and time.time()-t<100: time.sleep(0.5)
d=scene()
if d["scene"] is None: sys.exit("the game did not start: "+open(GAME+"/launch.log").read()[-200:])
if d.get("elapsed") is not None:
    if "--fresh" not in sys.argv: print("a round is already running:",d["scene"]); sys.exit(0)
    t=time.time()
    while scene().get("elapsed") is not None and time.time()-t<300: time.sleep(1)
if not want: want=random.choice(["s_sushi_1_1","s_sushi_1_2","s_sushi_1_3","s_sushi_1_4","s_balloon_1_5","s_chinatown_1_1","s_mine_2_4","s_mine_2_5","s_chinatown_1_7","s_chinatown_1_4","s_lunar_1_4"])
t=time.time(); asked=0
while time.time()-t<90:
    d=scene()
    if d.get("elapsed",0)>0.1 or (d["chefs"] if "chefs" in d else []) and d["scene"]==want: print("Round started:",d["scene"]); sys.exit(0)
    if d["scene"] in ("StartScreen","Lobbies") and time.time()-asked>15:
        with socket.create_connection(("127.0.0.1",48920),3) as c: c.sendall(f"level {want}\n".encode()); time.sleep(0.3)
        asked=time.time()
    time.sleep(0.3)
sys.exit(f"the round did not start (screen: {scene()['scene']}); see BepInEx/LogOutput.log")
