#!/bin/zsh
# Record a short clip for voice cloning, then hear the clone. Everything stays on this Mac.
D=${0:A:h}; W="$D/my-voice/me.wav"
TEXT=${1:-"哎，你可算来啦！我跟你说，今天这关真的超难的，不过没关系，有我在呢。来来来，咱们一起，这次肯定能赢！"}
echo "\nRead this aloud, the way you want the agent to sound:\n\n  $TEXT\n"
read "?Press Return, then start reading. Recording lasts 14 seconds. "
ffmpeg -loglevel error -y -f avfoundation -i ":default" -t 14 -ar 24000 -ac 1 "$W" || { echo "Could not record. Allow the microphone for this app in System Settings > Privacy & Security > Microphone."; exit 1 }
# cut the silence at both ends and even out the volume
ffmpeg -loglevel error -y -i "$W" -af "highpass=f=70,silenceremove=start_periods=1:start_threshold=-42dB,areverse,silenceremove=start_periods=1:start_threshold=-42dB,areverse,loudnorm=I=-20:TP=-2,aresample=24000" "$D/my-voice/me-clean.wav"
echo "Your recording:"; afplay "$D/my-voice/me-clean.wav"
read "a?Did you read exactly those words, and does it sound clear? [y/n] "; [[ $a == y* ]] || { echo "Run this again to re-record."; exit 0 }
print -r -- "$TEXT" > "$D/my-voice/me.txt"
echo "Cloning..."; "$D/.venv/bin/python" -I "$D/samples/clone.py" "$D/my-voice/me-clean.wav" "$TEXT" 2>/dev/null | grep mine_
for n in game comfort chat english; do afplay "$D/samples/clone/mine_$n.wav"; done
echo "Saved in $D/samples/clone (files starting with mine_)."
