# One pin, three openings on Windows

**Try it** Turn on Annie. Choose **Help → Annie’s workshop → C3 · One print. Three contenders. → Open CAD job → Run in new design**. Or finish C2 and choose **Next lesson**. Use [the sheet](../../assets/annie/learning/sheets/C3.svg) and [the hidden tickets](../../assets/annie/learning/sheets/P2.svg) with a partner. Keep the same 6 mm pin. Pick a rule for sideways play before asking for a report.

## The design that changed the lesson

The earlier [deep guide](https://github.com/limo-cad/Limo-CAD/blob/7a94e3b2f240585b7d284fdaf9f90594d93c637b/examples/annie/deep-pin-fit-ladder.limo) failed on Windows. Its history was complete. Each cut said Through All. All three nominal diameters and centers matched. Yet each cylinder ran only from Z = 0 to 4.0001 inside the 8 mm stock. The top had no opening. This invalidates the old deep example as a passing comparison.

A direct Hole keeps its creation plane. Growing Extrude1 buried the original top plane. A cut directed downwards cannot remove new material above its start. The [recipe](../../examples/scripts/annie-ladder.limo.jsonc) and Creative plate builder now start on the stationary underside. Existing user designs and hole replay semantics are unchanged. Check old copies before using them. [Did we make a tunnel or a cup?](../../assets/annie/learning/tutor/fit.md#did-we-make-a-tunnel-or-a-cup) turns the mistake into a teaching example.

| Evidence from the private Windows run | Result |
| --- | --- |
| [4 mm copy](../../examples/annie/pin-fit-ladder.limo) and [8 mm copy](../../examples/annie/deep-pin-fit-ladder.limo) | Both reopen with three cylindrical walls at X = 8, 24, 40 and Y = 9. Six complete circles at the two ends. Diameters 6, 6.3 and 6.6 mm. |
| Wrong prediction and wrong depth | CAD view prompts a cup demonstration. Slicer advances. Extrude distance 6 needs another edit. At 8, Measure becomes the task. |
| [A different pin](../qualification/annie/ladder/pin-swap.png) | A local 6.1 mm question gives −0.1, 0.2 and 0.5 mm across. The first pair overlaps. No edit, advancement or cloud request. |
| [Right](../qualification/annie/ladder/too-roomy.png), left, [middle](../qualification/annie/ladder/rim-Middle.png) | Native edge radii 3.30, 3.00 and 3.15 mm. Annie reports 0.6 and 0 mm of spare width on the two misses. Only the middle reaches the shop decision. |
| [Accept it](../qualification/annie/ladder/no-report.png) | Three free slides still leave play unknown. [Check play](../qualification/annie/ladder/bench-test.png) completes the job. Both initial misses remain recorded. |
| [Change 8 → 7 → 8](../qualification/annie/ladder/new-measurement.png) | The old measurement no longer counts. A new edge report and a new decision are required. |

The geometric check joins each wall to full circular inner wires on the two exterior faces of this specific one-body design. Missing shell data, the wrong body, a capped bore and a suppressed hole all fail closed. It uses the current installed document and committed feature history. The final measurement must match the current revision, a specific top edge and its radius. An ordinary camera move cannot supply a measurement.

## Retest

Windows x64 source `4de97b833495417f890e9511ae4e0abb623b5877`, executable SHA-256 `bf976b5b0f77f541ccab6302df3fd432045e0ed64dcf708a4c82b296d37f45e9`. The [Rust trial](../../desktop/tests/annie_stage.rs) launched private application processes with their own sessions, preferences and sample copies. It checked the source bytes on exit. Direct entry through the C3 workshop sheet passed in 29.00 s. All ten lessons in sequence, twelve typed questions, the three Creative proposals, both archived guides and the slider motion study passed in 199.94 s. The motion gap reached 0.5, 0.25 and 0 mm at 0.70, 0.75 and 0.80 s. No shared installation or external account was used.

An intermediate run reached the last correct decision and then timed out on exit with an unsaved retest edit. The [test revision](https://github.com/limo-cad/Limo-CAD/commit/f2075c97d35c9ea69271887d0e68b1bcbc3cae42) saves that tab separately and verifies that the short copy has the same bytes afterward. The same application then exited normally. The direct run used just the C3 part of this driver. The full run used the updated Rust driver linked against the existing release dependencies.

The first trial exposed two different issues. The test compared 3.9999999999999996 to 4 exactly. It now uses a 0.000001 mm tolerance. The application originally ignored the measurement while Measure hid Annie’s panel. The command now checks visibility before opening the tool. The report checks its revision, geometry and edge independently.

### Could the file change the fit?

The [Rust mesh check](../../crates/export/tests/annie_workshop.rs) now measures the two ends separately. The [five bundled meshes](../../examples/annie/print/README.md) passed. The same check on the new Windows exports passed. The ladder and two wheel files differ bytewise after changing the construction face. Both sets meet the same size, edge pairing, opening count, base height and inscribed diameter checks. The original print meshes were retained.

| Nominal opening | Centered circle at each end | Difference from a circular Ø6 pin |
| --- | --- | --- |
| 6.0 mm | 5.9772 mm | −0.0228 mm |
| 6.3 mm | 6.2760 mm | +0.2760 mm |
| 6.6 mm | 6.5749 mm | +0.5749 mm |

These numbers come from straight chords in the exported files. A polygonal pin can also depend on rotation. In the [paper test](../../assets/annie/learning/tutor/fit.md#did-the-printer-shrink-it), ask which differences exist before a printer even starts.

### Checks and limits

1,278 Windows library tests passed with 24 ignored. The native trial above ran separately. All six recipe tests passed. The [earlier Ubuntu lint failure](https://github.com/limo-cad/Limo-CAD/actions/runs/49067809062/job/150936532880) was in the worksheet test. It now checks complete RGBA groups with `as_chunks`. Local Windows desktop Clippy passed with all targets, all features, no dependencies and warnings denied. The earlier targeted invocation missed this test. See [the previous audit](annie-questions-windows.md#what-changed-after-testing) for the repository-wide dependency issue.

This is a software trial. No printer ran. No learner was observed. The [supervised rounds](annie-workshop.md#supervised-rounds), parent bench record, observation-driven changes and follow-up remain open without a scheduled date. The [earlier authenticated trial](annie-windows.md) remains separate.
