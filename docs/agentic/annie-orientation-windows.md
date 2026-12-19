# A tunnel on the print bed · Windows

[Try C3b in the course](annie-workshop.md#c3b--which-way-is-the-tunnel) · [Extra printable sheet](../../assets/annie/learning/sheets/C3b.svg) · [Teacher prompts](../../assets/annie/learning/tutor/fit.md#c3b) · [Flat, standing and demo designs](../../examples/annie/orientation/README.md)

## Repeat the decision

Turn Annie on. Choose **Help → Annie’s workshop → C3b → Open CAD job → Run in new design**. Save the first version. Ask “Did I turn the block?” after each change. The same question should produce different observations as you work. Use **Questions → Type a question → Ask locally** and return with **Back to task**. The app also offers **Next lesson** after completing C3.

| What I tried on the 6.3 mm block | What I checked |
|---|---|
| [Predict](../qualification/annie/orientation/pose-predict.png), then **Show me** | A new tab used an 8.3 mm hole. I returned to the same model, still waiting for a first prediction. |
| Straight up | Annie suggested making a tube with a hand. The original miss stayed recorded after the retry. |
| Change only the camera | Both centers still lay on a vertical line, 8 mm apart. No advancement. |
| [Ask what if X is 60°](../qualification/annie/orientation/pose-what-if.png) | With Y and Z rotations zero, the vertical difference would be 8 × cos(60°) = 4 mm. The question left my model and grade alone. |
| Spin 90° around Z | Annie acknowledged that I moved the block. The bore was still upright. |
| [Set Z to zero and X to 45°](../qualification/annie/orientation/pose-tilt.png) | She measured the tilt and asked me to bring the openings level. |
| [Set X to 90°](../qualification/annie/orientation/pose-roof.png) | The turn put both centers 10 mm above the bed. The block measured 30 × 8 × 20 mm, with two closed circular edges on the same 6.3 mm through wall. |
| [Tip it back in my head](../qualification/annie/orientation/pose-transfer.png) | I chose the first tunnel and got a two-finger hint for the perpendicular one. Completion kept both first misses. |
| Change only Hole1 to 6.6 mm after completion | [Annie withdrew the result](../qualification/annie/orientation/pose-repair.png). For a 6.4 mm pin she went from [0.1 mm interference](../qualification/annie/orientation/pose-pin-before.png) to [0.2 mm total clearance](../qualification/annie/orientation/pose-pin.png). Restoring the size and returning from another tilt both required a fresh transfer answer. |

The [Rust trial](../../desktop/tests/annie_stage.rs) checked the same lesson phase, revision, model and first answers before and after each local question. The trial used mute for these exchanges. The separate full course run checked speech state and muting. No audio quality or child engagement was inferred.

## What changed during review

1. At `2cc78f81` the [extra page](../qualification/annie/orientation/before-sheet.png) rendered to PDF but text clipped in the native preview. The original sketch crossed the moved block. The private driver also timed out on close with unsaved edits. I shortened the lines, set widths and hid the sketch in both scripts. Saving the demo and retest separately let the app close normally. I changed no unsaved-work protections.
2. At `19b1ab11` I checked [the page again](../qualification/annie/orientation/pose-sheet.png). Native font resolution at 1020 × 1320 put dark ink 48 pixels from the nearest edge, up from zero. The minimum over 19 pages was 38 pixels. The workshop test now reserves 20. A wrong bore was rejected, but [the first repair message](../qualification/annie/orientation/before-repair.png) discussed a copy. I changed the check to measure the altered opening and tell the learner which variable to restore.
3. At `3a23763b` the [history and geometry checks](../../desktop/src/session_bridge/native_interface/controller/annie_tutor/pose.rs) matched the changed bore to the actual rings before giving the new size. The same valid solid can answer a fit question even when it fails the experiment. Compare the [authored words](../../assets/annie/learning/course.json) and [question cards](../../assets/annie/learning/questions.json) with the [content challenges](annie-rehearsals.md#print-direction--what-would-a-correct-guess-miss).

## Is that a print test?

The paired designs and 3MF files were saved in the second Windows run. Fresh private copies reopened in the final one. I changed the rotation both ways in Design History, saved under new names, checked both bounds and circular edges, and compared the source bytes. The [mesh test](../../crates/export/tests/annie_workshop.rs) checks the exported triangles, directions, spans, bed contact and openings. Each file has 160 triangles enclosing 4551.885 mm³. The same change in orientation also changes bed area from 568.986 to 240 mm². Neither file records toolpaths. Actual print behavior remains unknown.

## Reproduction record

Application revision `3a23763bc01b33e54a15302aa99ca6c3fcc1ece3`, release for x86_64-pc-windows-msvc with native computer control. SHA-256 of limo-cad.exe before and after the run was `727f38502c2ca4f4357a1acd9e580a161b0f46f74f966dac01ec40082dbc29be`. Used the existing registered Windows lane, private preferences, sample copies and per-run session directories. Started with Annie disabled. No shared installation edits, real printer calls or new cloud requests. Prior account evidence remains with [its original revision](annie-windows.md).

All six Windows trials passed in 397.74 s. The driver covered twelve guided jobs, 29 typed questions, the separate history and orientation demonstrations, source preservation, the slider stop and the wheel orders. The desktop library passed 1,285 tests with 24 ignored. Strict desktop Clippy, the four workshop export tests and strict Clippy for that target passed. To repeat, follow the [isolated Windows instructions](annie-character.md#reproduce-on-windows) and run the ignored annie_stage trials serially.

I separately set Rotation X to 60° on a fresh copy of [Flat.limo](../../examples/annie/orientation/Flat.limo). The two circular centers from `solid_scene` were at Z = 8.660254 and 12.660254 mm. Their difference was exactly 4 mm to six decimals. The overall height was 21.320509 mm. Annie predicted the difference between centers, a different quantity from overall height.

The family assessment is [unscheduled](annie-workshop.md#supervised-rounds). Record each learner’s reasoning, what they could do without assistance and whether Annie helped. Then make a change based on those observations and repeat on a different problem. These checks provide no evidence of either child’s learning.
