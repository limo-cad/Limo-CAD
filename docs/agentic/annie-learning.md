# Learning with Annie

[Picking a face, edge or body on Windows](annie-selection-windows.md) · [History recovery on Windows](annie-history-windows.md) · [Through-hole investigation on Windows](annie-ladder-windows.md) · [Windows question and mounting trials](annie-questions-windows.md) · [Native Help and print controls](annie-workshop-native.md) · [Illustrated workbook](../../assets/annie/learning/output/pdf/annie-workshop.pdf) · [Course map and twelve lesson cards](annie-workshop.md) · [Teaching conversations](../../assets/annie/learning/tutor/README.md) · [Design a cart](../../assets/annie/learning/tutor/cart.md) · [Synthesis Tutor feedback](annie-synthesis.md) · [Windows course and recovery retest](annie-cart-windows.md) · [Older Windows verification and account trial](annie-windows.md) · [Editable results](../../examples/annie) · [Workbook study](annie-workbook-study.md) · [Earlier review](annie-teaching-notes.md)

**Help → Annie’s workshop → Save 3D kit** creates a new **Annie Cart Shop** folder in the chosen location. It includes five editable designs, five 3MF files and a [bench guide with a blank test record](../../examples/annie/print/README.md). No printer is contacted. Try C1, then use **Creative** on the verified coupon. Return to its tab after each idea.

For a first visit, try [the cart problem](../../assets/annie/learning/sheets/E1.svg) or [the door puzzle](../../assets/annie/learning/sheets/A2.svg). The [partner guide](../../assets/annie/learning/tutor/README.md) has ways to respond to unexpected solutions. The extended tutor conversations are authored teaching material. The Windows record covers the earlier wording.

Turn **Annie** on. Choose **Learn**, then **Run in new design**. This makes a separate editable tab. Leave **Connect Grok** alone for a local lesson. Choose **Mute lesson** for captions only. Mute carries across lessons in this session.

Choose **Questions** at any point during practice. **My part** uses the same evidence as the CAD check. **Try by hand**, **Harder case** and **Compare ideas** draw on the local teaching material. **Back to task** resumes the same attempt.

**Questions → Type a question** opens a local text box. Press Enter or **Ask locally**. Keep the lesson muted if you want to read in silence. Try “Why was I wrong?” after a missed prediction and again after a missed follow-up. The two hints address different decisions. A child can also point to a choice or dictate a short question to a parent.

| Ask Annie | Test the answer yourself |
| --- | --- |
| “What did I pick?” | In A2 after the prediction, pick the top face, then an edge, then Body1 in the Browser. Ask after each. Why does Body1 light up all three times? |
| “What if I change the width to 29 mm?” | In B2 and B2b change just the width, finish the sketch and compare depths. A drawing of a square cannot settle this. |
| “What if the center is 9 mm from the left?” | In B4 compare the edge ruler with Position U. Try the proposed position and check the strip. Does your solution meet the minimum? Find the smallest move that also works. |
| “Would a 6.1 mm pin fit?” | In C1 ask at 6.15 mm and again at 6.3 mm. Compare the two predictions. The printed fit still needs a parent and a cooled pair. |

The [question book](../../assets/annie/learning/questions.json) covers familiar workshop language and one explicit size in mm at a time. Annie can suggest a narrower question. She cannot interpret every sentence or take an order to change the part from this box. The question goes through the native text editor. Only a lesson intent or trial size is needed for the reply. No provider or sign-in is needed.

Predict, try the change in CAD, then use what you observed to answer a different question. A wrong answer gets another clue. **Next lesson** appears only after a valid result and an accepted follow-up, when another lesson is available. **Why?** offers a short local explanation after the follow-up. **Back** returns to the result. **End lesson** leaves the design editable. Save the practice tab separately. For a stronger check of understanding, put away the choices and give one [unseen challenge](../../assets/annie/learning/tutor/return.md#second-set).

| Guided script | Required evidence | Follow-up decision |
| --- | --- | --- |
| [A1 · Look around a part](../../examples/scripts/annie-look-around.limo.jsonc) | Take the unchanged tile to Top after predicting. If already there, leave and return. **Show me** moves the camera and asks for a repeat. | Which view shows height? |
| [A2 · Find the solid](../../examples/scripts/annie-select.limo.jsonc) | Select just the whole body. **Inspect** must return 30 × 20 × 8 mm on this revision. Close Measure. | Which door clears both width and height? |
| [B1 · Make a taller tile](../../examples/scripts/annie-first-design.limo.jsonc) | Double the 8 mm depth on the same 30 × 20 profile. Check the completed extrusion. | Which step lengthens a rail drawn from the end? |
| [B2 · Square lid](../../examples/scripts/annie-lid.limo.jsonc) | Edit the driving width from 25 to 27 mm. Check Equal, both 27 mm spans, origin and 10 mm thickness. | Does a square on screen prove the sides are linked? |
| [B2b · Shelf](../../examples/scripts/annie-shelf.limo.jsonc) | Make the same edit on two independent 25 mm dimensions. The shelf must still be 25 mm deep to clear the door. | Would the door still close after a quarter turn? |
| [B3 · Fit a pin through](../../examples/scripts/annie-hole-size.limo.jsonc) | Change a centered Ø4 through-hole to Ø6. Keep 30 × 20 × 8 stock. | How much material did each side lose? |
| [B4 · Save the mount](../../examples/scripts/annie-rim.limo.jsonc) | Keep a Ø10 through-hole and Y = 20. Move X from 6 to leave **at least** 3 mm on the left. [One editable solution](../../examples/annie/mount.limo) uses X = 8. Check the signed face coordinate and 60 × 40 × 6 stock. | What else can move if the mating pin is fixed? |
| [B5 · Where did the hole go?](../../examples/scripts/annie-history.limo.jsonc) | Recover the last of three steps. Verify the original solid and read Ø6 with Measure rim. | A bad number was refused. What would Undo remove? |
| [C1 · Give a printed pin room](../../examples/scripts/annie-print-fit.limo.jsonc) | Give the Ø6 pin 0.3 mm diametral clearance in CAD. | Can a test that changes both parts establish the cause of a catch? |
| [C2 · Fit an axle](../../examples/scripts/annie-wheel.limo.jsonc) | Leave 0.15 mm on each side of a centered Ø8 axle. | For Ø10 with 0.2 mm extra in all, what diameter would you draw? |
| [C3 · One pin, three openings](../../examples/scripts/annie-ladder.limo.jsonc) | Double the guide depth. Verify three continuous bores from 0 to 8 mm. Pick the rim that leaves 0.30 mm across and close Measure. | Three free slides, no play reading. Can you accept the order? |

**Try C3 directly** in **Help → Annie’s workshop → C3 → Open CAD job → Run in new design**. Compare the [short](../../examples/annie/pin-fit-ladder.limo) and [deep](../../examples/annie/deep-pin-fit-ladder.limo) results. On the practice tab, use **Left**, **Middle** or **Right** in Top-view order. Each asks Measure about a specific circular edge. Change the depth again and return to 8 mm. Annie needs another measurement. A saved file by itself has no lesson score.

In A2, **Show me** changes from selection to Measure after picking the body. B1 and B3 demonstrate Extrude and Hole. In B4, **Show me** opens the worked mounting example. Run it in its own design and return to the original tab to do the edit. B5 compares a 4 mm [demonstration](../../examples/scripts/annie-history-show.limo.jsonc) with a 6 mm practice opening. Ask “Where did my hole go?” at 1, 2 and 3 of 3. The marker changes what Annie can say. C1 and C2 demonstrate Measure on flat faces. Practice the cylindrical pick on the actual part. After a rejected operation, use **Back to lesson** and check the unchanged part before retrying.

## Lesson material

- [From paper views to editable CAD](../../knowledge/machine-design/concepts/cad-from-views-to-features.md) connects technical drawing, Sketchpad, the Limo interface and feature history.
- The bundled **Help** index includes the feature demonstrations. Follow Sketch, Extrude and Hole with Cut, Fillet, Pattern, Shell and Measure. Run each demonstration in an isolated lesson tab before asking a learner to repeat it in an editable practice design.
- [FDM design](../../knowledge/machine-design/concepts/dfam-fdm-overview.md), [printed holes and fit](../../knowledge/machine-design/concepts/am-fdm-holes-fit-allowances.md), [supports and overhangs](../../knowledge/machine-design/concepts/am-supports-overhangs.md) and [layers and loading](../../knowledge/machine-design/concepts/am-fdm-load-layers-infill.md) are bundled reference pages.
- [Motion, sensing and control](../../knowledge/machine-design/concepts/mechatronics-motion-sensing.md), [mechanisms](../../knowledge/machine-design/concepts/mechanisms-overview.md), [inspection](../../knowledge/machine-design/concepts/inspection-metrology-bridge.md) and [simulation verification](../../knowledge/machine-design/concepts/simulation-verification.md) connect a CAD part to the job a machine must do.

## Inspect the live workbench

Attach to the intended desktop session with **cad_attach**. Call **cad_interface** with action **inspect** and that session ID. With Annie enabled, read **state.annie**. This read does not trigger a coaching request or run a feature. The same native workbench snapshot supplies context for a requested explanation.

1. Wait for **status** to be **current**. Compare document ID, epoch and revision before combining observations. A change invalidates the previous evidence. Read again after selection or tool changes even if the revision stays fixed.
2. Read **workbench** for the active tool, selected IDs, history, lesson, sketch dimensions and Measure. History includes the rollback position, up to eight recent active features and the first active error. A missing history snapshot means it is unavailable. Only trust **scene** for committed geometry when **geometry_status** is **current**. A preview omits that scene. **draft.numeric_inputs** reports up to 16 visible numeric entries from the current feature form. Values reflect the input fields. They can be invalid or in display units. Expressions and arbitrary text are omitted.
3. Compare **measure** (open tool) with **last_measurement** (last successful report on this receipt). Measure temporarily clears the viewport selection. Use the report targets to identify the measured body or occurrence. Never infer a new measurement from the previous report.
4. In a sketch, compare **active_sketch.dof** with the listed relations and driving dimensions. Up to 24 constraints are shown. A nonzero count of degrees of freedom alone cannot identify a moving edge. Test the prediction on a practice copy. **related_tools** lists matching names from the local registry. It neither runs them nor guarantees the current operation will succeed.
5. Use **cad_project_model** for the full model and **solid_scene** for topology. The summary caps each selection list at 32 IDs, dimensions at 12 and body and cylinder examples at eight each. Cylindrical surfaces can be outside bosses. Check the feature and axis before calling one a bore. Use **cad_compare_solids** when a volume or bounds comparison matters.

6. Read **workbench.lesson** for the stable lesson ID, goal, phase and visible step. The **concept** and **help_id** identify the engineering principle and its local reference. Use **cad_help** with action **get** and that ID to read it. The two first-choice fields start null. A retry preserves the first result. During a local question the visible step is null. The question field reports a mode such as **write** or **reply**. Resolve the textbox again after setting its value before sending Enter through MCP. These fields are session observations for the local reviewer. They are excluded from the optional coaching snapshot. A correct choice after a hint still unlocks practice. It cannot establish independent transfer.

The optional operation is the last observed commit on this revision. A rejected attempt can leave that commit intact. Check **rejected** separately. Turning Annie off removes her inspection section. A late coaching answer also has to match the selection, active tool, feature edit generation, preview state, rejection event, measurement generation, grid visibility, effective settings and lesson phase.

## Settings and cloud behavior

Annie starts off. Turning her on makes local guidance available. Use **Connect Grok** for optional setup. The approval action opens the device page with its code prefilled. The authenticated catalog selects Grok 4.7 when available. On Windows, Annie keeps the refresh credential in Windows Credential Manager for the CAD profile and can resume on the next start. Only an already-enabled profile attempts to reconnect automatically. Annie can speak through the system voice. Captions and on-screen answers work independently of the speaker, and microphone controls are hidden by default.

Ordinary orbit, zoom, edits, lesson answers, narration and geometry checks are local. A rejected CAD operation can give local guidance. **Ask Annie** explicitly requests a brief cloud explanation. The desktop uses the active model revision, local help, operation catalog and preferences to assemble bounded context. It permits one outstanding coaching request, with at least 20 seconds between starts and up to six starts per hour. An answer arriving for a different document or revision is discarded. This desktop hint path uses a single low-effort Responses request. The multi-step CLI reviewer verifies a draft on the same WebSocket when available and can replay encrypted reasoning over HTTP. The cache key stays consistent for a document and model. [Grok model and reasoning options](https://docs.x.ai/developers/models/grok-4.7) · [Responses API](https://docs.x.ai/developers/rest-api-reference/inference/responses)

## Author an activity and try it

Give each script a stable ID and each task one visible action. Edit order and wording in the [course file](../../assets/annie/learning/course.json). Follow the [author and reviewer checks](../../assets/annie/learning/README.md). Let the learner make a prediction, use Show me if needed, and check the actual CAD state after the action. Try a wrong answer and wrong edit before the correct one. Return to the previous design and compare its dimensions. Listen for a direction that sounds clear when spoken and tell whether it can be followed without an adult locating a button.

Use a parent-observed session to see when the learner can explain the result, which control they cannot find, and whether narration lands at the right time. Change one element before the next trial so the observations are comparable.
