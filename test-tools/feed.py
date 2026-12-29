import socket,json,sys,time
def run(sec=1.0):
    s=socket.create_connection(("127.0.0.1",48920),3); s.settimeout(3); f=s.makefile(); t=time.time(); out=[]
    while time.time()-t<sec:
        out.append((time.time(),json.loads(f.readline())))
    s.close(); return out
if __name__=="__main__":
    o=run(float(sys.argv[1]) if len(sys.argv)>1 else 1); d=o[-1][1]; print("msgs",len(o)); d.pop("entities",0); print(json.dumps(d,ensure_ascii=False))
