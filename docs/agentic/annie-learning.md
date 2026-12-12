# Learning with Annie

[Course map and twelve lesson cards](annie-workshop.md) · [Windows verification and open trials](annie-windows.md) · [Editable results](../../examples/annie)

Annie is a spoken guide inside the Limo CAD viewport. **Learn** opens a bundled script. **Run in new design** creates the editable practice part in a separate tab. Annie reads the first prompt, displays two answers, and gives a hint after a wrong choice. After a correct choice she asks for an action in the real CAD interface. **Show me** opens a repeatable demonstration and returns to the practice part on close.

| Lesson | What the learner tries | What Annie checks |
| --- | --- | --- |
| [Look around a part](../../examples/scripts/annie-look-around.limo.jsonc) | Predict what changes with a different view, then choose Top. Find the Browser and Design History. | The practice document is active, its tile is present, and the camera is looking down on it. |
| [Find the solid](../../examples/scripts/annie-select.limo.jsonc) | Choose between sketch and body, then select Body1 in the Browser. | The tile still has its original dimensions and one body was selected. Inspect opens Measure. |
| [Make a taller tile](../../examples/scripts/annie-first-design.limo.jsonc) | Predict what Extrude changes. Edit the depth from 8 to 16 mm. | The completed Extrude still uses the same 30 by 20 mm profile, and the history is valid. |
| [Fit a pin through](../../examples/scripts/annie-hole-size.limo.jsonc) | Compare a 4 mm hole with a 6 mm pin, then change Hole1. | The centered simple through-hole is 6 mm and the plate stays 30 by 20 by 8 mm. |
| [Give a printed pin room](../../examples/scripts/annie-print-fit.limo.jsonc) | Choose an allowance, then try a 6.3 mm nominal hole with the 6 mm pin in a separate model. | The centered hole gains 0.3 mm of diametral clearance. Real fit is a separate measurement for the printer and material. |
| [Fit an axle](../../examples/scripts/annie-wheel.limo.jsonc) | Keep the same gap for an 8 mm axle. | The centered bore reaches 8.3 mm. A miss gets a measured correction. |

## Lesson material

- [From paper views to editable CAD](../../knowledge/machine-design/concepts/cad-from-views-to-features.md) connects technical drawing, Sketchpad, the Limo interface and feature history.
- The bundled **Help** index includes the feature demonstrations. Follow Sketch, Extrude and Hole with Cut, Fillet, Pattern, Shell and Measure. Run each demonstration in an isolated lesson tab before asking a learner to repeat it in an editable practice design.
- [FDM design](../../knowledge/machine-design/concepts/dfam-fdm-overview.md), [printed holes and fit](../../knowledge/machine-design/concepts/am-fdm-holes-fit-allowances.md), [supports and overhangs](../../knowledge/machine-design/concepts/am-supports-overhangs.md) and [layers and loading](../../knowledge/machine-design/concepts/am-fdm-load-layers-infill.md) are bundled reference pages.
- [Motion, sensing and control](../../knowledge/machine-design/concepts/mechatronics-motion-sensing.md), [mechanisms](../../knowledge/machine-design/concepts/mechanisms-overview.md), [inspection](../../knowledge/machine-design/concepts/inspection-metrology-bridge.md) and [simulation verification](../../knowledge/machine-design/concepts/simulation-verification.md) connect a CAD part to the job a machine must do.

## Settings and cloud behavior

Annie starts off. Turning her on in an ordinary desktop profile opens Grok setup if necessary. The approval action opens the device page with its code prefilled. The authenticated catalog selects Grok 4.7 when available. On Windows, Annie keeps the refresh credential in Windows Credential Manager for the CAD profile and can resume on the next start. Only an already-enabled profile attempts to reconnect automatically. Annie can speak through the system voice. Captions and on-screen answers work independently of the speaker, and microphone controls are hidden by default.

Ordinary orbit, zoom, edits, lesson answers, narration and geometry checks are local. **Ask Annie** and some rejected CAD operations can request a brief cloud explanation. The desktop uses the active model revision, local help, operation catalog and preferences to assemble bounded context. It permits one outstanding coaching request, with at least 20 seconds between starts and up to six starts per hour. An answer arriving for a different document or revision is discarded. This desktop hint path uses a single low-effort Responses request. The multi-step CLI reviewer verifies a draft on the same WebSocket when available and can replay encrypted reasoning over HTTP. The cache key stays consistent for a document and model. [Grok model and reasoning options](https://docs.x.ai/developers/models/grok-4.7) ? [Responses API](https://docs.x.ai/developers/rest-api-reference/inference/responses)

## Author an activity and try it

Give each script a stable ID and each task one visible action. Keep the order in the desktop course list. Let the learner make a prediction, use Show me if needed, and check the actual CAD state after the action. Try a wrong answer and wrong edit before the correct one. Return to the previous design and compare its dimensions. Listen for a direction that sounds clear when spoken and tell whether it can be followed without an adult locating a button.

Use a parent-observed session to see when the learner can explain the result, which control they cannot find, and whether narration lands at the right time. Change one element before the next trial so the observations are comparable.
