# The explanation video

1. `python3 export.py round.json` takes 20 seconds out of a recorded test round.
2. `swiftc -O -swift-version 5 main.swift Kitchen.swift Render.swift -o video`
3. `./video dump frames.json` writes camera and movements of every 3D frame.
4. `blender -b --factory-startup -P blender/kitchen.py -- replay 0 624 1 $PWD/raw/replay eevee 100 32`, then the same for `title` (183 frames). `-- project 0 0 1 $PWD/blender/overcooked-kitchen.blend` saves a file to open and play.
5. `python3 voice/speak.py ryan` (in `voice/`, with the Qwen3-TTS model) records the narration, whose length sets the timing.
6. `./grade.sh`, then `FRAMES=$PWD/graded ./video render how-it-works.mov`. `CLIP=file.mov` is the recording of the real game. Without `FRAMES` the kitchen is drawn by SceneKit.
