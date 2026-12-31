# Overcooked partner

A computer partner for **Overcooked! 2** on the Mac that plays chef 2 and talks with you while he does it.

```
the game ──(mod, ~30x/s)──> chef: rules ──> Qwen ──> hands ──> the game
                               ^  |
              your words, orders  |  what he is doing, news
                               |  v
             you <──────────> 小智 (voice, online)
```

- **game-mod/** C# mod (BepInEx). Sends the live kitchen as JSON lines on 127.0.0.1:48920 and takes stick and button input for a chef.
- **chef/** Rust. Rules list the moves that make sense, a small local Qwen model picks between close ones (`pick.py`), skills walk and press. `chef-agent remote` also listens on 127.0.0.1:48921 for the voice app.
- **voice-app/** Our changes to [py-xiaozhi](https://github.com/huangjunsen0406/py-xiaozhi) (MIT, commit 4dba539): `changes.patch` plus `new-files/`. Your sentences go straight to the chef; 小智 talks as if he were cooking, and starts conversations himself.
- **voice/** An earlier, fully local voice, and 小智's character texts in `role/`.
- **dashboard/** Live page of what goes between the parts: http://127.0.0.1:48930
- **scripts/** `together.sh [kitchen]` starts everything. `survey.sh`, `duo.sh`, `ab.sh` and `versus.sh` (old against new behaviour) are test rounds with two computer chefs.
- **test-tools/** Starting rounds, recording, reports. **video/** The explanation video, drawn and rendered in Swift.
- **NOTES.md** Working notes: findings, measurements, what is still open.

## Setting it up again

In use the parts live in one folder next to a modded copy of the game, with these names: `chef/` is `agent/`, `game-mod/` is `statelink/`, `dashboard/` is `dash/`, and the scripts lie at the top. Not in this repository: the game, BepInEx 5.4.23.6, the Python environment and the Qwen3.5-4B-MLX-4bit model, recordings, and any account settings.

```
cd agent && cargo test && cargo build --release
statelink/build.sh
```
