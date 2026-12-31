#!/bin/zsh
# Compile against the game's own .NET 2.0-era assemblies and install into this game copy.
set -e; D=${0:A:h}; R=${D:h}; L="$R/Overcooked2.app/Contents/Resources/Data/Managed"
CSC=$(ls -d /usr/local/share/dotnet/sdk/*/Roslyn/bincore/csc.dll | tail -1); refs=(); for f in "$L"/*.dll; do refs+=("-r:$f"); done
dotnet "$CSC" -nologo -noconfig -nostdlib -target:library -optimize -nowarn:1701,1702 $refs "-r:$R/BepInEx/core/BepInEx.dll" "-r:$R/BepInEx/core/0Harmony.dll" "-out:$R/BepInEx/plugins/StateLink.dll" "$D/StateLink.cs" "$D/PartnerUI.cs"
ls -la "$R/BepInEx/plugins"
