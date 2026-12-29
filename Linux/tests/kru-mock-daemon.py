#!/usr/bin/env python3
# Made with Open Code (AI) for the world
# Mock daemon for the Key Remapper Ultra GUI socket protocol - lets the GUI
# tests (tests/test_sni.py) run without a real kru-daemon. The socket accept
# loop times out after 60 s, so ALWAYS start the mock in the SAME command as
# the test, e.g.:
#   python3 tests/kru-mock-daemon.py & python3 tests/test_sni.py
# The mock exits itself after 5 minutes at the latest; sending the EXIT
# command to the socket stops it immediately.
import os, socket, threading, time
SOCK = "/tmp/opencode/key-remapper-ultra.sock"
PID = "/tmp/opencode/kru-mock.pid"
STATUS = ["version 0.1.0-mock", "devices 2",
    "/dev/input/event3|Razer Tartarus V2|1532:022b|Gaming|3|False|320",
    "/dev/input/event5|Logitech G502|046d:c52b|Standard|2|True|640"]
DEVICES = ["/dev/input/event3|Razer Tartarus V2|1532:022b|keys|24",
    "/dev/input/event5|Logitech G502|046d:c52b|pointer|21"]
PROFILES = {"1532:022b": ["Gaming", "Media", "Typing"], "046d:c52b": ["Standard", "Sniper"]}
open(PID, "w").write(str(os.getpid()))
def serve():
    if os.path.exists(SOCK): os.unlink(SOCK)
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM); s.bind(SOCK); s.listen(4)
    s.settimeout(60)
    while True:
        try: conn, _ = s.accept()
        except socket.timeout: break
        data = conn.recv(65536).decode().strip()
        if data.startswith("STATUS"): out = STATUS
        elif data.startswith("DEVICES"): out = DEVICES
        elif data.startswith("PROFILES"):
            parts = data.split(); out = PROFILES.get(parts[1] if len(parts) > 1 else "", [])
        elif data.startswith("TEMPLATE"): out = ["Mock Profile"]
        elif data.startswith("LISTKEYS"): out = ["a","b","c","d","e","f","g","h","leftctrl","leftshift","leftalt","f1","btn_side","btn_extra","space"]
        elif data.startswith(("SWITCH", "ANTIBLOCK", "RELOAD")): out = ["OK"]
        elif data == "EXIT":
            conn.sendall(b"OK\n"); conn.close()
            try: os.unlink(SOCK)
            except OSError: pass
            os._exit(0)
        else: out = ["ERR unknown"]
        conn.sendall(("\n".join(out) + "\nOK\n").encode()); conn.close()
threading.Thread(target=serve, daemon=True).start()
time.sleep(300)
