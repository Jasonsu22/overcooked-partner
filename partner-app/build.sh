#!/bin/zsh
# Build "Overcooked Partner.app" next to the game. Signed for this Mac only.
set -e; D=${0:A:h}; A="${D:h}/Overcooked Partner.app"; rm -rf "$A.new"; mkdir -p "$A.new/Contents/MacOS"
cat > "$A.new/Contents/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>local.overcooked.partner</string><key>CFBundleName</key><string>Overcooked Partner</string><key>CFBundleExecutable</key><string>partner</string>
<key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>1.0</string><key>CFBundleVersion</key><string>1</string><key>LSUIElement</key><true/><key>LSMinimumSystemVersion</key><string>13.0</string>
<key>NSMicrophoneUsageDescription</key><string>Your cooking partner listens while you play Overcooked, so that you can talk to him.</string>
<key>NSAudioCaptureUsageDescription</key><string>So that he does not mistake his own voice or the game's music from the speakers for you. Nothing is recorded.</string>
</dict></plist>
P
swiftc -O -swift-version 5 "$D/main.swift" -o "$A.new/Contents/MacOS/partner"; codesign -s - --force "$A.new" 2>/dev/null; rm -rf "$A"; mv "$A.new" "$A"; echo "built $A"
