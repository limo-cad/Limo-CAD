# Which path would you measure? · Windows

[Course and parent keys](annie-workshop.md#c1--decide-what-cad-can-promise) · [Paper experiment](../../assets/annie/learning/tutor/fit.md#the-label-fell-off) · [Challenge the content](annie-rehearsals.md#can-i-pass-without-looking-at-the-ruler) · [Local questions](../../assets/annie/learning/questions.json) · [CAD checks](../../desktop/src/session_bridge/native_interface/controller/annie_tutor/ladder.rs)

Turn on Annie in Limo CAD. In **Help → Annie’s workshop** choose **C1**, **Open CAD job** and **Run in new design**. The [pin guide](../../examples/scripts/annie-print-fit.limo.jsonc) and [axle guide](../../examples/scripts/annie-wheel.limo.jsonc) have separate editable histories. The pin sizes come from the order. The practice document contains the guide.

## Test both ends

**Try this on a practice tab.** With the reading question open in C1 change Extrude1 to **9 mm**. Ask “Where did my hole go?” Return to the task. Choose **Show me** once to see the [opening underneath](../qualification/annie/rim-reading/lid-bottom.png). Predict what you will see before choosing it again. [The top is solid](../qualification/annie/rim-reading/lid-top.png). Neither view changed the model or advanced the job.

Set the thickness to **7 mm**. [Annie points to a different problem](../qualification/annie/rim-reading/thickness-7.png). Both ends are open and the plate is short. At **12 mm** the lid returns. The earlier measurement, reading choices and access to a wheel order stay withdrawn. Return to **8 mm** and measure again.

The new check follows the lower opening around the same cylindrical wall to an outside opening or to a disk inside the body. It requires the installed solid and the original cut direction and start in completed history. A label or nominal depth alone cannot trigger the specific reply. The check diagnoses this practice history only. It does not change how Hole rebuilds.

**Try to transfer the idea.** Inspect the [three guide copies](../../examples/annie/guide-ends/README.md) from C2 before revealing the key. I tried the two views at 10.5 and 7.25 mm, restored 8 mm, measured again and saved each design separately. On reopening copies of all three I checked the completed sketch, extrusion and hole, the 4.15 mm cylindrical radius, the top opening and a section half a millimeter below the top. At Y = 10, the thicker part had 30 mm of continuous material. The other two had a gap around X = 15. I changed each rejected copy to 8 mm and the matching one to 10.5 mm, repeated the checks, saved new files and verified the originals byte for byte.

**Review of the first repair.** On `5e7bed31` the 12 mm repair answered “Is my radius 3.15 mm?” with the plate thickness and the blocked end. The answer correctly refused credit and missed a perfectly good question about the circular entrance.

**Retest on `11f3cfd0`.** Annie now [confirmed 3.15 mm at the entrance](../qualification/annie/rim-reading/thickness-12.png) before asking whether widening the opening could remove the lid. With a [6.1 mm pin](../qualification/annie/rim-reading/lid-pin.png) she calculated 0.2 mm across and still identified the blocked end. At 7 mm the [swapped reading](../qualification/annie/rim-reading/open-swap.png) got the correct label and a thickness question. No response restored the invalid measurement or advanced the learner.

I also asked C2 about a missing hole, an old 3.15 mm reading, Length and a 9 mm axle at 10.5 and 7.25 mm thickness. The entrance stayed at radius 4.15 mm, circumference 26.075 mm and 0.7 mm too narrow for that axle. The end diagnosis changed. Both views preserved each model. After restoring 8 mm I measured the rim and completed the job. The live check is specific to these guides. Local questions use an [authored set of supported intents](../../assets/annie/learning/questions.json).

## Two pins

Start with [the F1 workbook puzzle and six editable assemblies](../../examples/annie/two-pins/README.md). I built fresh lid and pin bodies with native sketches and extrusions. An early trial snapped the first hole to X = 10 and the plate to 50 mm. I discarded it and disabled grid snap inside the practice sketches. The accepted designs have a 48 × 20 mm outline and first opening at (12, 10). A first driver also attached before the sample finished loading. The final checks waited for the model.

I used **ASSEMBLY → Inspect → Check current** on [B](../qualification/annie/rim-reading/along.png), [C](../qualification/annie/rim-reading/across.png) and [E](../qualification/annie/rim-reading/touching.png) with 0.4 and 0.1 mm thresholds. The tool button and its dropdown share the label ASSEMBLY. Choose the blocks icon. At [0.1 mm on B](../qualification/annie/rim-reading/narrow.png) the two warnings went away. The exact gaps remained 0.15 mm. The changed lesson asks which action changes the test and which changes the design.

The additional `annie_two_pins` trial reopened all six studies with the same executable. It checked the cylindrical walls and the two exact pair results in the installed solid, changed only Extrude1 to 2 mm, checked again and saved a different file. C still overlapped by 0.935 mm³, half its original volume. The transverse slot was still wrong. E had zero overlap and zero clearance at both depths. These tests use static placements. The slider exercise separately tests a swept motion.

## Try to fool the ruler

| I tried | What the application did |
| --- | --- |
| Entered 6.15 mm for the 6 mm pin | The hint distinguished a total allowance from the allowance at each side. [Show me](../qualification/annie/rim-reading/show-half.png) used a 3.075 mm radius on that opening. |
| Changed Hole1 to 6.3 mm | [Radius](../qualification/annie/rim-reading/C1-radius.png) ran to one wall. [Diameter](../qualification/annie/rim-reading/C1-diameter.png) added the opposite half. I closed the demonstration. The job still required **Measure rim**. The CAD model was unchanged. |
| Opened [Measure rim](../qualification/annie/rim-reading/C1-measured.png) and chose 3.15 mm for a whole pin | Annie [asked where my finger stopped](../qualification/annie/rim-reading/C1-retry.png). Asking why led to a two-finger experiment. [Why is Length so big?](../qualification/annie/rim-reading/circumference.png) compared a strip across a cup with ribbon around it. The 19.792 mm edge length agrees with π × 6.3 to three decimals. |
| Corrected the reading, blamed the pin after swapping both parts, then changed my mind | Annie identified both changed variables. Choosing **Can’t tell** unlocked the order. Changing the bore to 6.6 mm withdrew completion and the Creative offers. Returning it to 6.3 mm still required another measurement. The first miss stayed recorded. |
| Tried an 8.6 mm hole in C2, then changed it to 8.3 mm | The compass question required a radius. [My 8.3 mm reading](../qualification/annie/rim-reading/C2-readback.png) belonged to the other path. For a centered axle, [comparing two radii](../qualification/annie/rim-reading/halves.png) is also valid. Subtract 4 from 4.15 to find one side. The next order changed both the axle size and the wording of the allowance. |

## An opening on just one side

I changed **Extrude1** with the 6.3 mm reading question open. At 9 mm Annie [withdrew the question](../qualification/annie/rim-reading/stock-error.png), rejected a numerical readback and cleared the earlier measurement. Returning to 8 mm [required a new measurement](../qualification/annie/rim-reading/measure-again.png). My earlier 3.075 mm radius no longer matched. A first correct choice after the new reading was recorded.

The repair prompt on `2a4073c5` was too general. It mentioned a possible floor below an opening. This time the opening was [underneath](../qualification/annie/rim-reading/from-underneath.png) and the [top was closed](../qualification/annie/rim-reading/from-above.png). The first driver looked for a shorter Bottom label. I repeated the test with **Bottom view (−Z)**.

| Extrude1, mm | Circular edges at Z, mm | Open ends |
| --- | --- | --- |
| 8 | 0 and 8 | Both |
| 9 | 0 and 8.0001 | Bottom |
| 7 | 0 and 7 | Both, different stock |
| 12 | 0 and 8.0001 | Bottom |
| 8 again | 0 and 8 | Both |

The model still said Through All. I checked the full passage with **solid_scene**, then two **solid_section_review** XY sections at Y = 10 on the 9 mm plate. At Z = 7.5 the sampled gap ran from X = 11.85 to about 18.14. At Z = 8.5 the material was continuous across all 30 mm. This is a real geometry result for this edit sequence. A correct radius and two round edges alone cannot establish an open passage. Compare the [ladder built from the other face](annie-ladder-windows.md).

The native check requires a single 30 × 20 × 8 mm plate with a centered through-hole. It follows both inner rings to the same cylindrical wall and verifies the measured edge and radius on the installed revision. An open demonstration marks `measure.rim_trace`. Its closed report carries `from_show_me`. Answering and asking are separate. The session keeps the first prediction, first reading and first transfer result separately. A learner can still guess. Ask them to show endpoints before offering the choices.

## What changed during testing

- At `5fa70bae` the open A2 report included an empty trace field and no longer matched the closed report. Restored the ordinary report shape and kept the original equality test. A focused driver also timed out on exit with unsaved work after both reading checks. The complete runs saved separate copies and exited normally.
- A floating label hid a rim endpoint. Moved the number to Measure, hid the two practice sketches and aligned the segment with the isometric view. During inspection Annie stays small at the edge of the work area. A wrong reading gets a thinking pose. A local reply points toward the part.
- The visible Length row offered a third plausible answer. Added the ribbon question and a second way to reason with radii. Both are local. The [teaching notes](../../assets/annie/learning/tutor/fit.md#find-the-ends-before-the-numbers) accept an equivalent comparison that the binary question cannot score.

## The workbook print failure

The [Ubuntu check](https://github.com/limo-cad/Limo-CAD/actions/runs/49081474969/job/150977247590) on `b489131e` found ink at (1003, 201) on A1. Font substitution creates several text runs. The parent’s allocated width could be lost. With Fira Mono forced for the three authored families on Windows, 18 of 19 sheets reached the page edge. [Fit each complete line](../../desktop/src/native_print/workbook.rs) around its anchor only when it exceeds the allocation. The smallest observed margin became 38 pixels at 1020 × 1320. The assertion still requires 20. A two-run regression checks a 72-unit label next to a 100-unit gauge. User drawings and the bound PDF use their original paths.

The regression rendered all 19 sheets with normal and forced fallback fonts on Windows. The [hosted Ubuntu desktop retest](https://github.com/limo-cad/Limo-CAD/actions/runs/49085187316/job/150988881935) passed on `5e754219`. This was separate from the [Windows ARM64 packaging failure](https://github.com/limo-cad/Limo-CAD/actions/runs/49081475048/job/150984298016), where the runner lacked `unzip`.

## Reproduction

I ran the [Rust trials](../../desktop/tests/annie_stage.rs) against release x86_64-pc-windows-msvc with native computer control in the registered Windows lane, in private profiles with sample copies. Annie started disabled. The trials checked the input copies and original archives byte for byte. The [Windows setup instructions](annie-character.md#reproduce-on-windows) cover the private runner.

- `c78d0c0b594d1f89e0ab842b84642ec42c4aac85` passed all six trials in 428.67 s after the measurement corrections. SHA-256 `9f789af1f9b67a8016f003fc4f14d9450d5f371771a51e62ef9985beab5a99cf`.
- `2a4073c57ab4cb3aaf768fc07c6075436d1cbdb1` added the print correction. SHA-256 `93683bb2c419996a42142b7008a8b2bb51470f76a4b01d73861cbdc06e7f8ef7` before and after the run. All six trials passed in 427.09 s, including 12 guided activities, 36 typed questions, the motion study and separate wheel orders. Two additional private trials checked the stock changes and sections above. The original ruler and opening pictures are from this build.
- `5e7bed31031431c5d08cce67c68e6320c660c65d` added the specific repair and the comparison views. SHA-256 `e0ecebcbf2c02df98af04bd1c921027e4eb4f53820b8755568c68606c7fde198` before and after the run. Six Windows trials passed in 440.94 s with 39 typed questions. The two additional Rust trials exercised C2 and reopened the three guide copies. The three pictures under **Test both ends** are from this application.
- `11f3cfd0acecf30a592d68a0756e926ba3bdb63a` corrected answers on the two changed guides. SHA-256 `1a8f051050efbe51e286611dfdca7e11123c4a4864ebcf55337fd7f73d0196ee` before and after. Six trials passed in 453.90 s with 41 typed questions across 12 guided jobs. A further C2 trial checked eight replies. After adding the six F1 files, I compiled the new Rust trial separately and ran it against the identical executable in 23.18 s. Two additional private trials checked the panel at both thresholds. The new reply and Inspect screenshots are from this application.
- Strict desktop Clippy passed for all targets and features with warnings denied, including the additional test. The desktop library suite passed 1,289 tests with 24 ignored. A local pagination regression reconstructed the full two-part answer without speech. The earlier authenticated session was not repeated.

The [earlier account trial](annie-windows.md#authenticated-desktop-trial) used one approved copied sample. No new cloud requests, shared installation changes or physical prints. [Supervised rounds and follow-up](annie-workshop.md#supervised-rounds) remain unscheduled. These runs establish software behavior only.
