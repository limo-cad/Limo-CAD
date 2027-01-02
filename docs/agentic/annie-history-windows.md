# Where did the hole go?

Turn on **Annie** and choose **Help → Annie’s workshop → B5 · My hole disappeared! → Open CAD job → Run in new design**. Leave the history marker alone for a moment. How many steps are **listed**? How many have **played**? Make a prediction before moving it.

Use the [three-picture experiment](../../assets/annie/learning/tutor/shape.md#keep-the-picture-count-honest) if the distinction is hard to see. Covering the last picture, taking it away and refusing a replacement have different consequences. Try the same question with the plate turned edge-on. [Lesson plan and parent key](annie-workshop.md#b5--what-broke-first) · [practice script](../../examples/scripts/annie-history.limo.jsonc) · [Show me script](../../examples/scripts/annie-history-show.limo.jsonc).

## One question, three revisions

I typed **“Where did my hole go?”** in the same practice document. Each time, the local answer depended on what the marker and the solid showed. Asking left the design and the task in place.

| Design History | What to look for | What Annie asks next |
| --- | --- | --- |
| [2 of 3, revision 10](../qualification/annie/history/waiting-hole.png) | The tile is solid. Hole1 is still listed beyond the marker. | Predict which step will change the surface. |
| [1 of 3, revision 11](../qualification/annie/history/missing-plate.png) | One step too far back. Even the extrusion is waiting. Only the outline remains. | Move one step. What comes back first? |
| [3 of 3, revision 13](../qualification/annie/history/recovered-hole.png) | The original opening runs between both outside faces. The feature list and Hole parameters match the starting file. | If you step back once, which end of the opening will you still see? |

- When I moved ahead before predicting, Annie asked me to go back. I used **Previous feature**. **Still solid** prompted another look at the three steps. **Hole returns** unlocked practice.
- **Show me** made [another tab](../qualification/annie/history/history-demonstration.png). Playback went from 3 to 2 and back to 3. **Previous document** returned to the very same paused session and model, still awaiting a prediction. Compare the editable [4 mm demonstration](../../examples/annie/history-show.limo) with the [6 mm result](../../examples/annie/history-recovered.limo). Both saved files have three completed steps.
- Returning to 3 of 3 was necessary. The learner also had to check the rim. [Measure](../qualification/annie/history/recovered-rim.png) showed radius 3.000, diameter 6.000 and center (15, 10, 8) mm on the top of the 30 × 20 × 8 mm tile. Annie stepped back while the report was open.
- [Undo Hole](../qualification/annie/history/refused-edit.png) is a wrong answer to a **hypothetical** refused number. Annie asked which good step Undo could take away. **Cancel edit** finished the lesson. In B3 the same build also rejected two real Hole commands with missing face references. See the [earlier Windows trial](annie-questions-windows.md).

## Reproduce the Windows run

Windows x64 release application from [1b6ccffd](https://github.com/limo-cad/Limo-CAD/commit/1b6ccffd1c8cea730e08c036ee2f431cd6c945b2), executable SHA-256 `99f6b7c731dbb5da9915a7f2b6188f70079770aa02c77fed097f0c8dacf595b4`. The [Rust tests](../../desktop/tests/annie_stage.rs) use private configurations, session directories and copied parts. The driver checks the source bytes on exit. Run the ignored tests individually with native computer control enabled and the Windows OCCT SDK available.

| Test | Observation |
| --- | --- |
| `annie_performance` | 216.54 s. Eleven lessons, 15 typed local questions, three Creative designs, [short and deep guide](annie-ladder-windows.md) reopens and the slider study. Gaps reached 0.5, 0.25 and 0 mm at 0.70, 0.75 and 0.80 s. |
| `annie_history_demonstration` | 28.66 s. Direct entry through Help, separate Show me, return to the untouched practice tab, mistakes, recovery, measurement and changed case. |
| Windows desktop library | 1,279 passed, 24 ignored. The two interactive tests above ran separately. Desktop Clippy passed for all targets and features with warnings denied and dependencies excluded. |

The first focused driver tried to save as soon as the hole appeared. That raced the animation and saved a paused file. The revised Rust test waits for the **return** from 2 to 3. It was compiled against the release dependencies and ran against the same executable. The paused capture is excluded. The final screenshot shows playback complete at 23 of 23. Both published archives were checked again on disk.

No new cloud request, print or family trial took place. [Prior account evidence](annie-windows.md) belongs to its own build. [Parent-led trials and retesting](annie-workshop.md#supervised-rounds) remain open and unscheduled.
