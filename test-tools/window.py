"""Open a page of the partner window from outside, for pictures: window.py 0|1|2|3|4|-1|on|off (on and off switch him; play, talk, settings, connect, model, close)."""
import socket,sys,time
s=socket.create_connection(("127.0.0.1",48920),3); s.sendall((f"partner {sys.argv[1]}\n" if sys.argv[1] in ("on","off") else f"window {sys.argv[1]}\n").encode()); time.sleep(.4); s.close()
