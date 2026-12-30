# Will the door close?

A Windows check of the [lesson](../../assets/annie/learning/tutor/shape.md#try-it-without-a-lesson-running), [local answers](../../assets/annie/learning/bench.json) and [measurement rules](../../desktop/src/session_bridge/native_interface/controller/annie_intent.rs). Try the two unmarked blocks on working copies before reading the results. No sign-in is needed.

## Try the release in Windows

Application source `4dbe82f35c110c4318a23ae03b512bf08ca9e199`, release `x86_64-pc-windows-msvc` with `native-computer-control`. The executable SHA-256 was `675b740a69bdd695a876665b9ad3260c75fe2fbae087541e2c35615b1b6791d5`. The captures below are from this executable. The eight PNGs were compressed again and compared pixel for pixel with the private originals.

1. With Annie **off**, open [Help → Annie’s workshop → B2b](../qualification/annie/intent/shelf-sheet.png). I checked the three buttons, moved one sheet forward, confirmed the shelf export control went away and returned. With Annie on I launched the new job, set the front to 27 and [completed the follow-up](../qualification/annie/intent/shelf-from-help.png) in a separate tab. The starting design stayed unchanged.
2. For the separate, local test, open copies of Sample 1 and Sample 2 from **Save shelves**. I exercised the [same source files](../../examples/annie/cupboard/README.md) on private copies with no lesson running. [Make a prediction](../qualification/annie/intent/guess-width.png). I started and stopped **Read aloud**. Close the answer while working. Annie gives no unsolicited spoken result. Pick Body1 and ask again after finishing the sketch.
3. [Changed the side](../qualification/annie/intent/wrong-side.png) shows a repair prompt. [Guessed both](../qualification/annie/intent/after-width.png) recalls an expectation and compares it with the new shape. [Verified the linked block](../qualification/annie/intent/width-checked.png) follows a 28 mm near miss and an actual 29 mm edit. The earlier raised mitt partly hid behind the horn. Its revised reach stays visible.
4. Type **Cupboard depth 26 mm**. Compare [1 mm left](../qualification/annie/intent/room-left.png) with [1 mm past the door](../qualification/annie/intent/past-door.png). An adult can offer a second job where a different design wins.

**Delivery checks.** The two shelf trials passed together in 74.87 s. The other fifteen native trials passed in 614.77 s. Across the two groups the driver recorded 46 clean private process exits, 49 guided question checks and 80 ordinary answer assertions. The final two regression tests were added to the driver after the application build. The three related intent tests ran together on the same executable, including the original width case. They passed in 62.99 s. I did not use the system folder picker or send a print job. I checked the native controls and the underlying save operation separately. The kit test exported all twelve files, checked the bytes, decoded eight projects and refused to overwrite a learner edit. The five 3MF checks included the actual shelf and frame meshes. The [Letter cutout](../../assets/annie/learning/output/pdf/turn-the-shelf.pdf) is a supplement to the 26-page book. I checked the 216 × 200 point shelf against the 248 × 208 point space and rendered the PDF. A separate render with only the bundled font exposed missing punctuation. The corrected sheet kept at least 29 points clear around the ink in both checks.

**Local checks.** 1,300 library tests passed with 24 ignored, strict desktop Clippy passed, and all six recipe checks plus the thirteen-lesson map test passed. The Cargo warning about an unused vendor patch and PowerShell’s wrapping of stderr were present on successful runs. I used process exit codes and test summaries.

## A square with a hidden link

Two more Windows experiments used the same executable. I set the front to 27 and the pull to 12. The side was correct. Annie asked me to restore the 10 mm pull. Only the next revision passed. I then set the second dimension to `=d1` on a fresh copy, leaving the 25 × 25 footprint intact. Annie retired the original prediction and declined a new independent-width forecast. With no Equal relation, a 27 mm front still made **both** sides 27. The [saved third sample](../../examples/annie/cupboard/Sample3.limo) was reopened separately and tested at 31. The rebuilt solid was 31 × 31 × 10 mm. On another copy I replaced the second formula with a literal 25, tracked a 28 mm width and got a verified 28 × 25 × 10 mm block. The forecast returned when the evidence supported it. Annie can decline this case. She does not evaluate arbitrary expressions to explain their effects.

## What changed a decision

The previous app (`61aaa9b9`) answered “What if I change the width to 29 mm?” with a request for one size and a pin example on **both** solid selections. The question already contained a size. On `0564273d` I tried a choice, an incorrect edit and two proposed widths on actual copies. The dimensions were right but the gesture for asking looked too much like the one for a checked result. I changed the reach of the mitt, the gaze and how large Annie appears during this invitation. I added the door question because knowing what will move still leaves the design decision open.

| Test on a copy | Evidence and interpretation |
|---|---|
| Pick **Both change** on the independent block. Check before editing. | Annie suggests looking for another ruler. Checking immediately leaves the test open. No model change or credit. |
| Change the side to 27. | The front is 25. The side is 27. Restore that side to 25 before setting the front to 27. The number alone cannot pass. |
| Set the front to 27. Compare two 26 mm depth limits. | Independent side 25 leaves 1 mm. Equal gives 27 and projects 1 mm past. Repeating with the measured side as the limit gives zero room. |
| Ask about a 29 mm width. Repeat the door question before editing. | The predictions are 29 × 25 × 10 and 29 × 29 × 10. The door answers stay with the two existing solids. |
| Track 29. Try 28 and then 29. | The first edit gets a repair prompt. The second verifies all three spans. The wider shelf still fails the customer’s 27 mm order. |
| Turn Annie off and back on. Try the tile and the fitting coupon. | No prediction is retained on restart of the companion. The tile’s corner is anchored but the lengths can change. The holed body gets no plain-block forecast. |

**Limits.** The learner chooses a whole body in the Browser. The comparison needs one visible occurrence, a current scene and a finished XY sketch with one ordinary straight pull. Annie verifies the constraint endpoints, directions, driving values, literal parameter bindings and six exterior planes. Formula links and reused drivers are excluded. A face pick or an old measurement cannot settle the comparison. Only the chosen test survives closing the answer while working on that document. A fresh question is required after editing. The dimensions are local. The door limit comes from the question. A separate two-body inspection checks a real closed position. Neither can predict hinge motion or physical fit.

## Windows regression before adding the sheet

Windows release `x86_64-pc-windows-msvc`, feature `native-computer-control`, source `fc0c678dadc26e3bbb8d90509f65440b4ad3834b`, SHA-256 `2ecded765f7d34cfde8d2696f61d411397d5f7a54c2e68f2bfa7d9f38077ca09`. 1,298 library tests passed, 24 ignored. Strict desktop Clippy passed. All 16 native tests ran serially in 702.69 seconds, including 49 guided question checks and 80 ordinary answer assertions. Each trial opened a private profile with Annie disabled and compared the original file and the starting copy byte for byte before exit.

- Two rejected Hole requests used different missing faces at the same revision. The guidance followed the event. B5 replayed 3 → 2 → 3. The earlier intermittent 8/15 script stop also failed to recur in eight fresh starts on `61aaa9b9`. Its cause remains unknown.
- In the cupboard assemblies a 27 × 25 shelf cleared by 1 mm. Swapping its spans produced 250 mm³ of overlap. The 29 × 25 near miss cleared by 1 mm too. The slider study reached a 0.5 mm gap at 0.70 s, 0.25 at 0.75 s and contact at 0.80 s.
- Creative built a full tread and a narrower tread with hub at the same 18 mm outside and 6.3 mm bore, plus alternatives to change the envelope or axle. The trial returned to the saved coupon and checked it after each proposal. Separate tests reopened and edited the wheel, print orientation and cupboard files.

The [Rust trial](../../desktop/tests/annie_stage.rs) uses the private app’s MCP transport and native controls. This is engineering evidence. Supervised practice with the two children, real print records, revisions from observations and retesting remain open and unscheduled. The [earlier live account evidence](annie-windows.md#authenticated-desktop-trial) is separate. No further model was sent to a provider.
