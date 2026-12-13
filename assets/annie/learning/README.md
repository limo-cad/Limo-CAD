# Reviewing Annie’s lessons

See the [integrated Windows run](../../../docs/agentic/annie-cart-windows.md) for the eight guided jobs and the [kit](../../../examples/annie/print/README.md) for five matched CAD and mesh examples. Review the `rejection` cards in `course.json` with the lesson text. A missing face should identify which reference failed and give a concrete next action on one page. Do not read raw kernel diagnostics aloud.

Read the [workshop](../../../docs/agentic/annie-workshop.md) first. The learner should make a decision, change or inspect a real part and explain a changed example. A passing script only tells us the model can be made.

See [Annie at the bench](tutor/README.md) for tutor knowledge, [a design project](tutor/cart.md) and [fresh tasks](tutor/return.md). Use the [workbook study](../../../docs/agentic/annie-workbook-study.md), [Synthesis Tutor findings](../../../docs/agentic/annie-synthesis.md) and [content rehearsals](../../../docs/agentic/annie-rehearsals.md) to challenge the teaching separately from CAD delivery.

Start a review with the [book cart workbook](output/pdf/annie-workshop.pdf) and [sheet index](sheets/README.md). Open a single job without its key. Try it once by pointing and once by calculating. Then put the drawing away and choose an unseen [second-set problem](tutor/return.md#second-set). The first ten return tasks and the workshop variations can overlap with teaching examples.

## Review the content without a build

1. Read [course.json](course.json) in lesson order. Move whole entries to reorder Learn and Next lesson. Preserve each ID and recipe. Check the prerequisite route in the workshop before moving an activity.
2. Read the script name and setup notes alongside each prediction. Cover the answer key. Could the learner win by copying a number, picking the longer label, following a pattern or looking at an already selected part? Write down the rule behind each wrong choice.
3. Read each prompt aloud. The program appends both choices in button order. The answer is a zero-based position. A hint should offer a different way to see the problem. The changed case should defeat at least one plausible wrong rule.
4. Read [concepts.json](concepts.json) separately. Each concept gives an optional explanation, one exact bundled Help ID and a search query for related material. Check the page with MCP **cad_help**, action **get**. Independently derive the result and name a condition that could invalidate it. For fit, distinguish the drawing, the measurement and the physical outcome.
5. Give someone else the fresh task with the parent key folded. Score reading and mouse help separately from conceptual help. Treat all sample numbers as local to that task.

## Review the implementation independently

The desktop embeds both JSON files at build time. The [catalog reader](../../../desktop/src/session_bridge/native_interface/controller/annie_tutor/content.rs) checks typed entries. The [assessment](../../../desktop/src/session_bridge/native_interface/controller/annie_tutor/assessment.rs) reads the completed feature chain. The [session controller](../../../desktop/src/session_bridge/native_interface/controller/annie_tutor.rs) owns the current document, camera, selection, measurement, attempts and narration. [Native inspection](../../../desktop/src/session_bridge/native_interface/controller/annie_live.rs) exposes evidence for verification. Keep new UI actions keyed to typed steps. Changing a title must never enable a control.

| Task | Contract to test |
| --- | --- |
| top | An existing Top view or a demonstration requires a new attempt. After success let the learner compare another view. |
| measure | A face can carry a parent body ID. Require a whole pick, then a matching measurement on the installed revision. |
| depth | Check the 30 × 20 sketch, the linked straight extrusion and the target distance. Renaming a sketch must preserve the link. |
| width | Start with two 25 × 25 × 10 solids. Check the origin, sketch relations and driving dimensions. After a 27 mm width edit the lid must be 27 deep and the shelf 25 deep. |
| diameter | Match the drawing on a centered rectangular through-hole. Do not invent a mating pin or promise a sliding fit. |
| bore | Require a centered through-hole on the expected plate. The target equals pin diameter plus twice the centered gap. Zero gap means nominal equality. |

Six starters use 30 × 20 × 8 mm stock. The two square starters differ in their sketch constraints. New stock, additional features or a different topology need an explicit evidence check. When changing a target, update the worked values, the starter, the retry and the parent key together. Follow [the Windows checks](../../../docs/agentic/annie-windows.md) on a fresh profile. Run the desktop library tests, including the course, Help, selection and MCP history tests. Reopen copies and confirm the actual solid with **solid_scene** and **cad_compare_solids**.

## Review record

For a counterexample, record the lesson ID, what the learner could do without understanding, model revision or view, expected decision, actual behavior, proposed change and one fresh case that might still fail. Use [the review log](../../../docs/agentic/annie-teaching-notes.md) for product and course issues. Keep family records private.
