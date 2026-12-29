#!/bin/zsh
# Talk with XiaoZhi on this Mac. Online: your voice goes to xiaozhi.me. Microphone only: app control, camera and screenshots are off.
export XIAOZHI_DATA_DIR="$HOME/Games/py-xiaozhi-data"
export XIAOZHI_TALK=1   # microphone on at the start
# play through whatever the Mac is using now (headphones or speakers), listen with the MacBook's microphone
/usr/bin/env python3 - <<'PY'
import json, os
p = os.path.expanduser("~/Games/py-xiaozhi-data/config/config.json"); c = json.load(open(p)); a = c.setdefault("AUDIO_DEVICES", {})
for k in ("output_device_id", "output_device_name", "output_sample_rate", "output_channels", "input_device_id", "input_sample_rate", "input_channels"): a[k] = None
a["input_device_name"] = "MacBook Air Microphone"
json.dump(c, open(p, "w"), ensure_ascii=False, indent=2)
PY
cd "$HOME/Games/py-xiaozhi" && exec .venv/bin/python main.py --mode tui "$@"
