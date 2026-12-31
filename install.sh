#!/bin/zsh
# Puts the AI partner into a COPY of your Overcooked! 2. Your Steam game itself is never changed. Safe to run again: it updates what is there.
#
#   ./install.sh                     find the game, make the copy, install everything
#   ./install.sh --check             only say what is there and what is missing; changes nothing
#   --game "/path/Overcooked2.app"   where the game is, if it is not in the usual Steam folder
#   --to FOLDER                      where the copy goes (normally ~/Games/Overcooked2-Mod)
#   --no-voice                       without 小智's voice
#   --bepinex FILE.zip, --voice-source FOLDER   use files you already have instead of downloading
#
# It downloads two things: BepInEx (checked against a fixed checksum) and py-xiaozhi (a fixed version). Ends with 0 when everything is in place.
set -u; R=${0:A:h}; TO="$HOME/Games/Overcooked2-Mod"; GAME=""; VOICE=1; CHECK=0; ZIP=""; SRC="https://github.com/huangjunsen0406/py-xiaozhi.git"
BEP=5.4.23.6; SUM=2e711e21f6570da964fce4654b1976500dbe043f61778bce0008500078564638; PY=4dba539fb19ad5bab21180f932be6a0114a6aacd
while [ $# -gt 0 ]; do case $1 in --check) CHECK=1;; --no-voice) VOICE=0;; --game) GAME=$2; shift;; --to) TO=$2; shift;; --bepinex) ZIP=${2:A}; shift;; --voice-source) SRC=${2:A}; shift;; -h|--help) sed -n 2,13p $0 | cut -c3-; exit 0;; *) echo "unknown: $1 (see --help)"; exit 2;; esac; shift; done
TO=${TO:A}; bad=0; ok() { print -r -- "ok       $1" }; miss() { print -r -- "MISSING  $1"; bad=1 }; step() { print -r -- "...      $1" }; die() { print -r -- "STOPPED  $1"; exit 1 }

# ---- what this computer has
[ "$(uname -sm)" = "Darwin arm64" ] && ok "a Mac with Apple silicon" || miss "a Mac with Apple silicon (this is $(uname -sm))"
if [ -z "$GAME" ]; then for d in "$HOME/Library/Application Support/Steam/steamapps/common/Overcooked! 2/Overcooked2.app" /Volumes/*/SteamLibrary/steamapps/common/Overcooked!\ 2/Overcooked2.app(N); do [ -d "$d" ] && { GAME=$d; break }; done; fi
[ -d "$GAME/Contents" ] && ok "the game: $GAME" || miss "Overcooked! 2. Install it in Steam, or name it with --game"
arch -x86_64 /usr/bin/true 2>/dev/null && ok "Rosetta" || miss "Rosetta. Install it with:  softwareupdate --install-rosetta"
READY=0; [ -f "$R/prebuilt/chef-agent" -a -f "$R/prebuilt/StateLink.dll" -a -d "$R/prebuilt/Overcooked Partner.app" ] && READY=1
if [ $READY = 1 ]; then ok "ready-built parts, no compilers needed"; else
  xcrun -f swiftc >/dev/null 2>&1 && ok "Swift" || miss "Apple's command line tools. Install them with:  xcode-select --install"
  command -v cargo >/dev/null && ok "Rust" || miss "Rust, from https://rustup.rs"
  ls /usr/local/share/dotnet/sdk/*/Roslyn/bincore/csc.dll >/dev/null 2>&1 && ok ".NET SDK" || miss "the .NET SDK, from https://dotnet.microsoft.com/download"
fi
[ $VOICE = 0 ] || { command -v git >/dev/null && ok "git" || miss "git (comes with:  xcode-select --install)"; command -v uv >/dev/null && ok "uv" || miss "uv, which sets up Python for the voice, from https://docs.astral.sh/uv/  (or use --no-voice)"; }
if [ $CHECK = 1 ]; then
  for f in Overcooked2.app BepInEx/core/BepInEx.dll BepInEx/plugins/StateLink.dll agent/target/release/chef-agent "Overcooked Partner.app" kitchens.txt characters; do [ -e "$TO/$f" ] && ok "installed: $f" || miss "not installed yet: $f"; done
  [ $VOICE = 0 ] || { [ -x "$TO/voice-app/.venv/bin/python" -o -x "$HOME/Games/py-xiaozhi/.venv/bin/python" ] && ok "installed: the voice" || miss "not installed yet: the voice"; }
  curl -s -m 2 http://127.0.0.1:11434/api/tags >/dev/null && ok "Ollama is running (optional)" || print "note     Ollama is not running (optional, for a decision model)"; exit $bad
fi
[ $bad = 0 ] || die "please install what is missing above, then run this again"
pgrep -f "^$TO/Overcooked2.app/Contents/MacOS" >/dev/null && die "the game in $TO is running. Close it first."

# ---- the copy and the mod loader
mkdir -p "$TO" || die "cannot write to $TO"
if [ ! -d "$TO/Overcooked2.app" ]; then
  need=$(du -sm "$GAME" | cut -f1); free=$(df -m "$TO" | awk 'END{print $4}'); [ "$(stat -f %d "$GAME")" = "$(stat -f %d "$TO")" -o $free -gt $((need + 1500)) ] || die "the copy needs $((need / 1024 + 2)) GB, but only $((free / 1024)) GB are free there"
  step "copying the game ($((need / 1024)) GB)"; cp -cR "$GAME" "$TO/.copy.app" 2>/dev/null || { rm -rf "$TO/.copy.app"; cp -R "$GAME" "$TO/.copy.app"; } || die "the copy failed"; mv "$TO/.copy.app" "$TO/Overcooked2.app"
fi; ok "the copy of the game"
if [ ! -f "$TO/BepInEx/core/BepInEx.dll" ]; then
  if [ -z "$ZIP" ]; then step "downloading BepInEx $BEP"; ZIP=$(mktemp -d)/bepinex.zip; curl -fsSL -o "$ZIP" "https://github.com/BepInEx/BepInEx/releases/download/v$BEP/BepInEx_macos_universal_$BEP.zip" || die "the download failed"; fi
  [ "$(shasum -a 256 "$ZIP" | cut -c1-64)" = $SUM ] || die "this is not the expected BepInEx file (wrong checksum), nothing was unpacked"
  unzip -qo "$ZIP" -d "$TO" || die "could not unpack BepInEx"
fi
sed -i '' -e 's/^executable_name=.*/executable_name="Overcooked2.app"/' -e 's/^archpreference=.*/archpreference="x86_64"/' "$TO/run_bepinex.sh"; chmod +x "$TO/run_bepinex.sh"; print 728880 > "$TO/steam_appid.txt"; mkdir -p "$TO/BepInEx/plugins"; ok "BepInEx $BEP"

# your own progress comes along the first time; from then on the copy keeps its own, and Steam's stays as it is
if [ ! -d "$TO/saves" ]; then mkdir -p "$TO/saves"; for d in "$HOME/Library/Application Support/unity.Team17.Overcooked2"/[0-9]*(N/om[1]); do cp "$d"/*.save "$TO/saves/" 2>/dev/null && ok "a copy of your saved progress"; done; fi

# ---- our parts
put() { mkdir -p "$TO/$2"; cp -R "$R/$1/." "$TO/$2/" }
put chef agent; put game-mod statelink; put dashboard dash; put partner-app partner-app; put characters characters; put test-tools test-tools; cp "$R"/scripts/*.sh "$R/kitchens.txt" "$TO/"; mkdir -p "$TO/voice"; put voice voice
if [ $READY = 1 ]; then
  mkdir -p "$TO/agent/target/release"; cp "$R/prebuilt/chef-agent" "$TO/agent/target/release/"; cp "$R/prebuilt/StateLink.dll" "$TO/BepInEx/plugins/"; rm -rf "$TO/Overcooked Partner.app"; cp -R "$R/prebuilt/Overcooked Partner.app" "$TO/"
else
  step "building the chef, the mod and the helper app"; (cd "$TO/agent" && cargo build --release 2>&1 | grep -E "^error" -A5; [ -x target/release/chef-agent ]) || die "the chef did not build"
  "$TO/statelink/build.sh" >"$TO/build.log" 2>&1 || die "the mod did not build, see $TO/build.log"; "$TO/partner-app/build.sh" >>"$TO/build.log" 2>&1 || die "the helper app did not build, see $TO/build.log"
fi; ok "mod, chef and helper app"

# ---- the voice
if [ $VOICE = 1 ]; then
  V="$TO/voice-app"
  if [ ! -d "$V/.git" ]; then step "getting py-xiaozhi"; git clone -q "$SRC" "$V" || die "could not get py-xiaozhi"; fi
  (cd "$V" && git checkout -q -f $PY && git apply "$R/voice-app/changes.patch" && cp -R "$R/voice-app/new-files/." .) || die "could not put our changes into py-xiaozhi"
  step "setting up Python for the voice (a few minutes the first time)"; (cd "$V" && uv sync -q --no-dev --python 3.12) || die "the voice's Python packages did not install"
  ok "the voice"
fi
cat > "$TO/Start Overcooked with AI.command" <<'S'
#!/bin/zsh
exec "${0:A:h}/start.sh"
S
chmod +x "$TO/Start Overcooked with AI.command" "$TO"/*.sh "$TO"/test-tools/*.sh 2>/dev/null
print; print -r -- "Done. Start it with a double click on:  $TO/Start Overcooked with AI.command"; print "In the game press \` or the orange button at the top right. The first time, the window shows how to connect 小智."
