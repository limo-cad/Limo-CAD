# Two pins, one misleading number

**Try it.** Turn on Annie. In **Help → Annie’s workshop → F1** choose **Open CAD job → Run in new design**. Try “Yes” before testing both pins. Ask “Why is it red?” twice, with a different clearance setting each time. Then try to halve the overlap by changing the wrong part. Can you convince Annie?

[Lesson plan](annie-workshop.md#f1--the-lid-with-two-pins) · [Guided script](../../examples/scripts/annie-two-pins.limo.jsonc) · [Partner conversation](../../assets/annie/learning/tutor/fit.md#f1) · [Fresh comparison](../../examples/annie/two-pins/README.md#which-change-did-we-order)

## Windows observations

Windows x64 release with native computer control, application revision `4a2859b00dd9fb26cdd45754127be3571be3d944`, SHA-256 `9d2a97aa2f73dba7f223f63c992ccbb64583d5e2dd2d1c2cc84e4811ca253cce`. The later additions are test code, sample archives, lesson notes and screenshots. Private application processes used their own settings, sessions and sample copies. The shared install stayed in place. All questions below ran locally with narration muted.

| Action | What I saw |
|---|---|
| Open the printed puzzle with Annie off | [Save lids](../qualification/annie/pins/saved-lids.png) through the native Windows folder dialog produced six editable assemblies and Start here.txt. All seven files matched the sources byte for byte. The Rust export test also refused to overwrite a learner edit. J and K are additional repository challenges. |
| Predict from width alone | [Annie pauses with a hand at her chin](../qualification/annie/pins/separate.png) and offers a two-finger test. **Show me** presents Top and opens Inspect. No inspection credit yet. |
| Check the 4 mm lid | [Both rows](../qualification/annie/pins/first-result.png) warn at 0.4 mm. The left pin has 0.150 mm of room. The right pin overlaps by 1.870 mm³. Choosing Clearance as the word for shared space brought up the two-books hint. |
| Edit only the limit to 0.1 mm | The question withdrew on the same CAD revision. Before rechecking Annie gave a general explanation. [After rechecking](../qualification/annie/pins/accepted.png) the left gap met the limit. The right clash remained. The model stayed unchanged. |
| Change the right pin to 2 mm instead | [The overlap is 0.935 mm³](../qualification/annie/pins/false-half.png). Annie asked for both pins to be 4 mm and indicated Extrude1. I restored Extrude3, checked again and continued. Thinning the lid before the first check also withheld credit. |
| Change the lid alone to 2 mm | [The same 0.935 mm³](../qualification/annie/pins/less-overlap.png) now comes from the requested change. Annie asks about a pin that misses in a new direction. A wrong answer elicited a tracing hint. [The result](../qualification/annie/pins/caught.png) contrasts the two directions. Changing the lid again withdrew completion. Returning to 2 mm required a fresh inspection and decision. |

### Where a forecast stops working

I asked about a **3 mm lid** after inspecting the original and a [**6 mm lid**](../qualification/annie/pins/predict-six.png) after inspecting the thinner version. Annie uses the measured overlap per millimeter for these straight walls. The common height stops at the ends of the 4 mm pins. I then edited the actual part and independently called `assembly_interference_check` through MCP.

| Lid | Annie’s estimate, mm³ | Exact CAD result rounded to six decimals, mm³ |
|---|---:|---:|
| 3 mm | 1.4024 | 1.402440 |
| 6 mm | 1.8699 | 1.869920 |

At the unverified 3 mm edit a new question asked for a fresh reading. The forecast did not count as an inspection. This calculation is specific to the checked extrusions in this pose. Neither a static report nor a screen color certifies a printed fit.

## What changed after the first run

The earlier worksheet on `11f3cfd0` had no CAD launch or lid export. The first integrated build `d41fd373` [hid the second warning](../qualification/annie/pins/original-layout.png) in the 1360 × 860 window. The revised inspector fits both short results on separate lines and keeps the two-line format for long labels. I also removed the misleading single-body Inspect shortcut from this lesson. The learner now decides which way a slot should run on a different box.

Two separate test issues affected the evidence. The first trial used the screenshot name reserved for **Why?** while still on the completion card. The corrected trial opens the explanation and verifies both states. The private folder test first expected a different control ID and then mistook navigation for acceptance. It succeeded after verifying the destination inside its own dialog before confirming. No application change was required for either test issue.

The false success with the shorter pin became [two unmarked samples](../../examples/annie/two-pins/README.md#which-change-did-we-order). Both reopened with exactly the same readings to six decimals. Restoring the changed step in each returned all three heights to 4 mm and the overlap to 1.869920 mm³. The tests compare the practice source and the original archive after the edit.

## Reproduce

Use the [Windows Rust tests](../../desktop/tests/annie_stage.rs) in the registered Windows lane with the OCCT SDK on PATH. Run the ignored tests serially. `annie_inspect_lid` takes the wrong prediction, reading and transfer choices, changes the threshold, checks forecasts and reopens the task after completion. `annie_two_pins` reopens A–F. `annie_compare_lid_edits` reopens J and K. The separate chooser and short-pin exercises above used local Rust drivers.

All eight serial Windows trials on the application commit passed in 524.63 seconds, including 49 local question checks across the course. I then compiled the added ninth Rust test with warnings denied and ran it against the unchanged executable. It reopened J and K, verified their dimensions and restored both in 11.21 seconds. The same installation of Rust ran the desktop library suite with 1,291 passing and 24 ignored, and strict all-target, all-feature Clippy passed. The existing Cargo warning about an unused bevy_image patch remains.

The [earlier Grok trial](annie-windows.md#authenticated-desktop-trial) belongs to its recorded build. No new inference or account test. Physical fit, separate supervised rounds, changes based on those observations and follow-up remain [unscheduled](annie-workshop.md#supervised-rounds).
