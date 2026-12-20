# Controls

| Input | Action |
| --- | --- |
| Space | Pause or resume |
| Period | Pause and advance one tick |
| V | Cycle visualization overlays |
| H | Open or close analytics |
| D | Toggle diagnostics |
| S / L | Save or load slot 1 |
| Arrow keys | Pan the viewport |
| Mouse wheel | Zoom |
| Click a node | Inspect an organism |
| Tab / Enter | Focus and activate controls |
| Plus / minus | Adjust interface scale |

Use Quarantine and Reopen on the selected organism to isolate or restore the surrounding five-by-five soil region. Support transfers available reserves from soil. To connect or disconnect two organisms, select the first, press the relevant control, select the second, and press the same control again. Interventions apply on the next tick. The bottom controls also change speed, motion, sound and autosave.

The save slot control cycles three slots. Autosave intervals cycle through 1,200, 2,400 and 4,800 ticks. Saves live in `~/.mycelium-treaty/saves` by default. Set `MYCELIUM_SAVE_DIR` to override the directory.

To remap action shortcuts, create `keybindings.txt` in the save directory. Each line uses an action name and a key, for example `pause=P`. Supported actions are `pause`, `step`, `overlay`, `save`, `load`, `analytics`, and `diagnostics`. Keys are A–Z, Space or Period. Tab, arrows and interface scaling remain fixed.

Rewind and replay controls move through the recorded simulation in 100-tick increments. A new intervention after rewinding starts a new trajectory. The timeline shows progress through the current year and recent event markers.
