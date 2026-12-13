# Reviewing Annie’s lessons

See [local questions on ordinary documents](../../../docs/agentic/annie-bench-windows.md), the [two-pin assessment](../../../docs/agentic/annie-pins-windows.md), the [rim decision](../../../docs/agentic/annie-rim-windows.md), the [twelfth guided job and printer orientation test](../../../docs/agentic/annie-orientation-windows.md), the [selection and language retest](../../../docs/agentic/annie-selection-windows.md), the [eleventh guided job and history test](../../../docs/agentic/annie-history-windows.md), the [tenth guided job and through-hole check](../../../docs/agentic/annie-ladder-windows.md), the [Windows questions and mounting trial](../../../docs/agentic/annie-questions-windows.md) for the first nine guided jobs and the [kit](../../../examples/annie/print/README.md) for five matched CAD and mesh examples. Review the `rejection` cards in `course.json` with the lesson text. A missing face should identify which reference failed and give a concrete next action on one page. Do not read raw kernel diagnostics aloud.

Read the [workshop](../../../docs/agentic/annie-workshop.md) first. The learner should make a decision, change or inspect a real part and explain a changed example. A passing script only tells us the model can be made.

See [Annie at the bench](tutor/README.md) for tutor knowledge, [a design project](tutor/cart.md) and [fresh tasks](tutor/return.md). Use the [workbook study](../../../docs/agentic/annie-workbook-study.md), [Synthesis Tutor findings](../../../docs/agentic/annie-synthesis.md) and [content rehearsals](../../../docs/agentic/annie-rehearsals.md) to challenge the teaching separately from CAD delivery.

Start a review with the [book cart workbook](output/pdf/annie-workshop.pdf) and [sheet index](sheets/README.md). Open a single job without its key. Try it once by pointing and once by calculating. Then put the drawing away and choose an unseen [second-set problem](tutor/return.md#second-set). The first ten return tasks and the workshop variations can overlap with teaching examples.

**Attack the measurement rule.** Try A2 with “Body1 is lit, so I have the whole thing” and “I can use just the end face.” The first rule fails on a face or an edge. The second can be sound for a thin doorway if that end shows both limiting sizes. Ask what the learner can prove from the pick before looking at the software score. A good explanation and a completed whole-body inspection answer different questions. Repeat with [the books](tutor/look.md#the-wrong-parcel).

## Review the content without a build

1. Read [course.json](course.json) in lesson order. Move whole entries to reorder Learn and Next lesson. Preserve each ID and recipe. Check the prerequisite route in the workshop before moving an activity.
2. Read the script name and setup notes alongside each prediction. Cover the answer key. Could the learner win by copying a number, picking the longer label, following a pattern or looking at an already selected part? Write down the rule behind each wrong choice.
3. Read each prompt aloud. The program appends both choices in button order. The answer is a zero-based position. A hint should offer a different way to see the problem. The changed case should defeat at least one plausible wrong rule.
4. Read [concepts.json](concepts.json) separately. Each concept gives an optional explanation, one exact bundled Help ID and a search query for related material. Check the page with MCP **cad_help**, action **get**. Independently derive the result and name a condition that could invalidate it. For fit, distinguish the drawing, the measurement and the physical outcome.
5. Give someone else the fresh task with the parent key folded. Score reading and mouse help separately from conceptual help. Treat all sample numbers as local to that task.

Read [the wheel dialogue](wheel-order.json) alongside [the paper experiment](tutor/cart.md#half-the-tread-half-the-plastic). In each case ask which direction is being measured. Can the learner explain why a narrow tread still keeps the full guide length? The Windows [comparison](../../../docs/agentic/annie-order-windows.md) links the prediction to the actual designs. The [Rust builder](../../../desktop/src/session_bridge/native_interface/controller/annie_order.rs) owns the numeric limits, exact geometry and measurement checks. Keep those independent of the words. The [export reader](../../../crates/export/src/annular_face.rs) checks the generated file before the faceted-wheel card is used. Retest the numerical claim against [the saved exports](../../../crates/export/tests/annie_workshop.rs).

Read [bench.json](bench.json) beside [A2b](tutor/look.md#a2b). These are local questions on an ordinary saved file. Edit phrases and teaching words here. Keep the quantity placeholders intact. Challenge the text using two same-size openings with different ends. Can a learner tell how much space there is, whether the axle can leave and what still needs physical testing? Can they reject a misleading number from an earlier pick? Use [these objections](../../../docs/agentic/annie-rehearsals.md#can-a-true-answer-send-the-learner-to-the-wrong-part) before opening the app.

The [course route test](../../../crates/recipes/tests/annie_course.rs) follows every guided ID to its installed recipe and named partner section. Run it after moving or adding a lesson. Read the page yourself to check what the learner is actually asked to think about.

## Review the implementation independently

The desktop embeds the course, concept cards and local questions at build time. The [catalog reader](../../../desktop/src/session_bridge/native_interface/controller/annie_tutor/content.rs) checks typed entries. The [assessment](../../../desktop/src/session_bridge/native_interface/controller/annie_tutor/assessment.rs) reads the completed feature chain. The [session controller](../../../desktop/src/session_bridge/native_interface/controller/annie_tutor.rs) owns the current document, camera, selection, measurement, attempts and narration. [Native inspection](../../../desktop/src/session_bridge/native_interface/controller/annie_live.rs) exposes evidence for verification. Keep new UI actions keyed to typed steps. Changing a title must never enable a control.

| Task | Contract to test |
| --- | --- |
| top | An existing Top view or a demonstration requires a new attempt. After success let the learner compare another view. |
| measure | A face can carry a parent body ID. Require a whole pick, then a matching measurement on the installed revision. |
| depth | Check the 30 × 20 sketch, the linked straight extrusion and the target distance. Renaming a sketch must preserve the link. |
| width | Start with two 25 × 25 × 10 solids. Check the origin, sketch relations and driving dimensions. After a 27 mm width edit the lid must be 27 deep and the shelf 25 deep. |
| diameter | Match the drawing on a centered rectangular through-hole. Do not invent a mating pin or promise a sliding fit. |
| rim | At Y = 20, the Ø10 opening must leave **at least** 3 mm at the left. Check U = −23, −22 and −21 on the original face. Only the latter two pass. A Ø6 opening at U = −24 gives 3 mm but violates the bore requirement. |
| pins | Verify six steps, identity placements and the three installed solids. Require two exact **Check current** results on the practice tab. First distinguish overlap at 4 mm, then compare it with the result at 2 mm. Changing Clearance must withdraw the reading until checked again. A copy with the same geometry carries no lesson. |
| bore | Require a centered through-hole on the expected plate. Check both circular ends on the same wall. The target equals pin diameter plus twice the centered gap. Open Show me, close it and confirm that the inspection is still due. Require a fresh top rim measurement and a reading before transfer. C1 asks for the diameter and C2 for the radius. |

Six starters use 30 × 20 × 8 mm stock. The two square starters differ in their sketch constraints. The mounting plate starts at 60 × 40 × 6 mm. Verify both the edge ruler and the local origin of the support face. New stock, additional features or a different topology need an explicit evidence check. When changing a target, update the worked values, the starter, the retry and the parent key together. Follow [the Windows checks](../../../docs/agentic/annie-windows.md) on a fresh profile. Run the desktop library tests, including the course, Help, selection and MCP history tests. Reopen copies and confirm the actual solid with **solid_scene** and **cad_compare_solids**.

## Review record

For a counterexample, record the lesson ID, what the learner could do without understanding, model revision or view, expected decision, actual behavior, proposed change and one fresh case that might still fail. Use [the review log](../../../docs/agentic/annie-teaching-notes.md) for product and course issues. Keep family records private.

## Review questions as a learner

Edit [questions.json](questions.json) alongside [concepts.json](concepts.json). The task chooses the opening example and tool guidance. The lesson ID chooses the hints under `rethink` for prediction and transfer. C1, C2 and F1 also have a reading hint. Check `capped_stock` and `open_stock` in [course.json](course.json) against the [three editable guides](../../../examples/annie/guide-ends/README.md). A label in history cannot tell the learner which face stopped the pin. At 9 and 7 mm test the two views with Show me. Restore 8 and require another measurement. The `entrance` lines in questions.json pair a width answer with the independent end check. Test the right number on a blocked part. The learner should hear both facts without receiving credit. Check the two movement prompts under `rim_trace` against the paths in Measure. Preserve both when reordering. Each answer gets one short spoken turn. Use the longest numbers you expect when checking the visible words.

In F1 compare the [live check](../../../desktop/src/session_bridge/native_interface/controller/annie_tutor/pins.rs) and the [independent inspection exercise](../../../examples/annie/two-pins/README.md). Have the learner ask about a 3 mm lid and a 6 mm lid. Check that estimates use the latest measured overlap per millimeter and stop growing at the ends of the pins. Put away the choices and repeat with a new pin spacing.

1. Ask in everyday language before the first guess. If the phrasing gives away the transfer answer, replace it with a physical comparison.
2. After a wrong guess, ask “Why was I wrong?” Test a different wrong rule at transfer. Listen for a clue about the new case. No question should count as an answer.
3. Give the same number to two designs. Use an incorrect dimension, mixed units and a sentence outside the workshop. Never use a plausible number as evidence when the unit, subject or completed model is missing.
4. Edit the part with a reply showing. Check that the old reply closes. Ask again, then independently measure. A correct arithmetic example is still a prediction until checked.

The Rust matcher uses complete words and gives longer matching phrases priority. Keep specific phrases ahead of generic interpretations in your tests. New geometry reasoning belongs with the CAD checks. Text edits and alternative ways to ask an existing question belong in the question book. A person still needs to judge explanations, open-ended designs and real fit.
