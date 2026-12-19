# Questions a learner can test

[Course map](annie-workshop.md) · [Nine guided jobs](annie-learning.md) · [Question book](../../assets/annie/learning/questions.json) · [Mounting order](../../assets/annie/learning/sheets/B4.svg) · [Editable solution](../../examples/annie/mount.limo) · [Rust trial](../../desktop/tests/annie_stage.rs)

Windows x64 release **97df2fb72982f3bef71e766677d98be60e51bb00**, SHA-256 `9367cdc68d9b7f1d1a0af31c2584dbd6bb37ca61cd4cf85ac84c64981f09db6d`. The registered Windows build lane used native computer control and the OCCT 8 SDK. The build’s modified flag includes pre-existing untracked concept art. The native trial used separate config and session folders, new designs and copied samples. Each original and its input copy stayed byte-identical. Eleven local questions preserved the current revision, lesson phase and first responses. All three test windows closed. No printer, shared application or account was used.

## Try a question

Turn on Annie, open a guided practice copy, then choose **Questions → Type a question**. [The editor](../qualification/annie/questions/typing.png) pauses the voice. Use Enter or **Ask locally**. **Back to task** resumes the original question. [The spoken turn](../qualification/annie/questions/answer-aloud.png) uses the same displayed title, explanation and next action. The test checked speech state, Stop and mute on Windows. It did not assess pronunciation or a child's response.

The app uses an authored vocabulary and reads the completed practice model. It can test one proposed size in mm. It drops back to a short question or a request for units when it cannot tell which change to test. It does not perform the proposed edit. The text box accepts local input with the same accessibility and automation support as other native fields. Native inspection reports a question mode in the lesson snapshot. The learner’s sentence is absent from that snapshot. A local accessibility client can read the text field itself while it is open.

| Challenge | Evidence from the native run |
| --- | --- |
| Miss the first height prediction, then ask why. | [Annie acknowledges the real height difference](../qualification/annie/questions/why-again.png) and asks what the picture can show. The wrong prediction stays on record. |
| Set the width to 29 mm on two similar designs. | Before the edit, Annie predicted [29 × 29](../qualification/annie/questions/lid-what-if.png) with Equal and [29 × 25](../qualification/annie/questions/shelf-what-if.png) with a separate depth. Both solids rebuilt as predicted at 10 mm thick. Changing the part retired each reply. |
| Get the requested strip by shrinking the hole. | At X = 6, Ø6 leaves 3 mm. [The tutor caught the violated Ø10 requirement](../qualification/annie/questions/wrong-mount.png). Restoring Ø10 left 1 mm. Moving to X = 7 left 2 mm and still needed work. |
| Find a second valid center. | [U = −21](../qualification/annie/questions/four-mm.png) leaves 4 mm and [U = −22](../qualification/annie/questions/fixed-pin.png) leaves 3 mm. The driver checked the actual cylinder and 60 × 40 × 6 mm stock. Both reached the new fixed-pin question. [The position fields](../qualification/annie/questions/ruler.png) measure from the middle on this face. |
| Ask whether the rim is strong enough. | [Annie asks what carries the load](../qualification/annie/questions/mount-load.png). Drawing dimensions alone cannot establish load capacity. |
| Ask about a 6.1 cm pin, then a 6.1 mm pin. | [The unit check](../qualification/annie/questions/ask-units.png) asked for mm. At revision 8 with a 6.15 mm opening the centered prediction was [0.025 mm per side](../qualification/annie/questions/pin-before.png). With 6.3 at revision 9 it became [0.1 mm per side](../qualification/annie/questions/pin-after.png). The actual print remains untested. |
| Blame pin A after swapping both pieces. | [The second clue](../qualification/annie/questions/partners.png) keeps one guide fixed for a fair comparison. It leaves the choice to the learner. |

## What changed after testing

- The printed order says **at least**. The initial CAD check required exactly 3 mm and could have turned down a good idea. The revised check accepts both designs above. The finished note reports the actual result. The [adult guide](../../assets/annie/learning/tutor/shape.md#b4) changes one word in the order and asks when the extra millimeter stops being acceptable.
- The first Enter test reused a control reference after changing its text. An added speech check then inspected the UI between finding the field and setting it. Both stale references were correctly rejected. The Rust driver now inspects speech first and gets a fresh control for each action. The final rerun used the same application executable. No document guard was weakened.
- The [Ubuntu recipe test](https://github.com/limo-cad/Limo-CAD/actions/runs/49064062365/job/150922138638) caught missing chapters. The scripts now have chapters and list operations the starter runs. The edits left for learners are separate. All six local recipe tests passed.
- The [RustSec reports](https://github.com/limo-cad/Limo-CAD/actions/runs/49064062378/job/150922138636) list RUSTSEC-2026-0649, 0650 and 0659 for serde_json 1.0.154 in each of four workspaces. The same desktop version was on main at a6c41e18. Dependency maintenance remains open. The [earlier packaging failure](annie-cart-windows.md#recovery-retest) was a missing runner utility.

Desktop library **1,276 passed**, zero failures, 24 ignored. Strict Clippy passed on the library, app and native trial. The separately invoked Windows trial passed in **175.78 s**, including all nine guided jobs, rejected Hole operations, the three editable [Creative experiments](annie-cart-windows.md), fit ladder and slider contact at 0.8 s. The [previous Grok trial](annie-windows.md) remains the only live inference evidence.

To repeat the separate desktop trial, use the registered Windows lane in the repository with OCCT configured. It opens private windows and leaves the reports, model copies and captures under `target/annie-learning/stage-*`.

```powershell
& "$HOME/.cargo/bin/agent-resources" run --id limo-anvil-windows --directory (Get-Location).Path -- cargo test --manifest-path desktop/Cargo.toml --release --locked --offline --target x86_64-pc-windows-msvc --features native-computer-control --test annie_stage -- --ignored --nocapture
```

These are developer checks. The [physical fit record](../../examples/annie/print/README.md), [parent-led rounds](annie-workshop.md#supervised-rounds), observation-driven changes and follow-up remain unscheduled. Record what each learner did and how much help they needed. A CAD pass cannot establish independent explanation or transfer.
