# Will the door close?

A Windows check of the [lesson](../../assets/annie/learning/tutor/shape.md#try-it-without-a-lesson-running), [local answers](../../assets/annie/learning/bench.json) and [measurement rules](../../desktop/src/session_bridge/native_interface/controller/annie_intent.rs). Try the two unmarked blocks on working copies before reading the results. No sign-in is needed.

## What changed a decision

The old app (`61aaa9b9`) answered “What if I change the width to 29 mm?” with a request for one size and a pin example on **both** solid selections. The question already contained a size. On `0564273d` I tried a choice, an incorrect edit and two proposed widths on actual copies. The dimensions were right but the gesture for asking looked too much like the one for a checked result. I changed the reach of the mitt, the gaze and how large Annie appears during this invitation. I added the door question because knowing what will move still leaves the design decision open.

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
