#!/usr/bin/env python3
"""Live dashboard of the chef and XiaoZhi: http://127.0.0.1:48930  Reads two local logs and asks the chef for the score. Nothing leaves this Mac."""
import http.server,json,os,socket,sys,time
D=os.path.dirname(os.path.abspath(__file__)); PORT=48930; FILES=("chef","voice")
def chef():
    try:
        s=socket.create_connection(("127.0.0.1",48921),.4); s.settimeout(.6); s.sendall(b'{"cmd":"status"}\n'); d=json.loads(s.makefile().readline()); s.close()
        return {k:d.get(k) for k in("in_round","seconds_played","score","chef_is","duty","first","left_to_the_player","kitchen","chef_holds","player_holds","paused")}
    except (OSError,ValueError): return None
class H(http.server.BaseHTTPRequestHandler):
    protocol_version="HTTP/1.0"
    def log_message(self,*a): pass
    def do_GET(self):
        if self.headers.get("Host","") not in (f"127.0.0.1:{PORT}",f"localhost:{PORT}"): return self.send_error(403)
        if self.path in("/","/index.html"):
            b=open(D+"/index.html","rb").read(); self.send_response(200); self.send_header("Content-Type","text/html; charset=utf-8"); self.send_header("Content-Length",str(len(b))); self.end_headers(); self.wfile.write(b)
        elif self.path=="/events": self.stream()
        else: self.send_error(404)
    def stream(self):
        self.send_response(200); self.send_header("Content-Type","text/event-stream"); self.send_header("Cache-Control","no-store"); self.end_headers()
        at={f:0 for f in FILES}; rest={f:b"" for f in FILES}; ino={}; asked=0; first=True
        def put(kind,v): self.wfile.write(f"event: {kind}\ndata: {json.dumps(v,ensure_ascii=False)}\n\n".encode()); self.wfile.flush()
        try:
            while True:
                rows=[]
                for f in FILES:
                    p=f"{D}/{f}.jsonl"
                    try: st=os.stat(p)
                    except OSError: continue
                    if st.st_size<at[f] or ino.get(f,st.st_ino)!=st.st_ino:
                        at[f]=0; rest[f]=b""
                        if f=="chef": put("fresh",{}) # a new session
                    ino[f]=st.st_ino
                    if st.st_size>at[f]:
                        with open(p,"rb") as h: h.seek(at[f]); b=rest[f]+h.read(); at[f]=h.tell()
                        *lines,rest[f]=b.split(b"\n")
                        for l in lines:
                            try: r=json.loads(l); r["log"]=f; rows.append(r)
                            except ValueError: pass
                if rows or first: rows.sort(key=lambda r:r["t"]); put("rows",rows[-3000:]); first=False
                if time.time()-asked>1: asked=time.time(); put("state",chef())
                time.sleep(.12)
        except (BrokenPipeError,ConnectionResetError): pass
if __name__=="__main__":
    class S(http.server.ThreadingHTTPServer): daemon_threads=True; allow_reuse_address=True
    try: s=S(("127.0.0.1",PORT),H)
    except OSError: sys.exit(f"already running: http://127.0.0.1:{PORT}")
    print(f"dashboard: http://127.0.0.1:{PORT}",flush=True); s.serve_forever()
