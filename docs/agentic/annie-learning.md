# Annie’s first learning sequence

The activities use the actual Limo CAD interface and editable models. Kids can answer by clicking and can reread any spoken instruction on screen. Use the same activity with both children. Start with one visible task, then offer an explanation or a second attempt when the learner is ready. Annie gives a short hint after an attempt and lets the learner finish the edit.

## Find your way around CAD

- **Look around a part.** Rotate a prepared bracket, return to an isometric view, and select one face. Then select its edge. Ask what changed on screen and whether the part changed. Reuse [Select faces and edges](../../examples/scripts/show-me-selection-solid.limo.jsonc).
- **Make a taller tile.** Predict what changing Extrude will do, edit the step in Design History, and check the completed tile. The authored practice script creates a 30 × 20 × 8 mm seed. The learner changes the depth to 16 mm. Annie verifies the active model and asks where the learner would change the width. [Make a taller tile](../../examples/scripts/annie-first-design.limo.jsonc)
- **Open the right tool.** Find a solid in the Browser, measure one dimension, close Measure, and find the last modeling step. Ask what information each panel holds. [Measure an upright wall](../../examples/scripts/show-me-measure.limo.jsonc)
- **Follow the design over time.** Compare a flat sketch, its extruded body, and a saved model history. Explain how CAD lets you revisit the dimensions that made a part. For a follow-up, compare making a paper template, drawing the same object in 2D, and inspecting the editable 3D model.

## Design a part

- **Build from a closed outline.** Rebuild a rectangle from four edges and extrude it. If the operation is rejected, locate the open corner, repair it, then check that one solid was created. [Extrude a closed profile](../../examples/scripts/extrude-basics.limo.jsonc)
- **Choose what should stay the same.** Predict whether a second side will follow a driving width, change one dimension, and measure both sides. [Annie’s box width](../../examples/scripts/annie-box-width.limo.jsonc)
- **Move a mounting hole.** Choose one change that leaves more material at a nearby edge. Change the center or diameter, then measure what moved. Use the exercise’s stated target and discuss what information a real design would need. [Mounting-hole practice](../../examples/scripts/annie-hole-edge-clearance.limo.jsonc)
- **Feature exercises.** Follow the same pattern for Cut, Fillet, Pattern, and Shell. Give each exercise a part that uses the operation for a reason, one visible prediction, an editable demonstration, and a CAD check tied to the resulting feature or geometry.

## Design for a filament printer

- **Choose a face for the bed.** Compare a bracket in two orientations and predict where each needs support. Use the existing slicer preview to compare the result, then ask which surfaces matter for how the bracket will be used. [Supports and overhangs](../../knowledge/machine-design/concepts/am-supports-overhangs.md)
- **Design a fitting pair.** Choose two clearances for a small slide or pin and compare the nominal geometry. Inspect a printed coupon with a parent and compare the physical fit with the CAD numbers. Save what worked for that machine, material, and settings. [Fit coupon](../../examples/scripts/turbine-fit-coupons.limo.jsonc) · [Printed holes and fit](../../knowledge/machine-design/concepts/am-fdm-holes-fit-allowances.md)
- **Follow the layers.** Explain why a part printed on its side might behave differently from the same part printed flat. Compare a slicer layer preview with the directions in which the part will be loaded. [Layers and loading](../../knowledge/machine-design/concepts/am-fdm-load-layers-infill.md)

## Authoring and trial

- Give a lesson a stable recipe ID and keep its place in the curriculum editable. Each activity should have a specific action the learner can demonstrate and a recovery path after an error.
- Use `Show me` for a repeatable, isolated demonstration. Observe the learner’s actual actions and assess using CAD state. Use AI for a different way to explain, for a targeted hint, or for connecting the lesson to another design.
- The first native trial uses system speech for voice out, on-screen choices, and a separate practice tab. Cloud review still uses the existing Grok CLI. The native AI setup and lesson reasoning integration are separate work.
- For feedback, observe whether a child can find the next action, recover from a wrong choice, and explain the outcome. Ask the parent to note voice timing and interruptions. Change one of the explanation, action, or demonstration at a time so a second trial can distinguish them.

[Instructional reference for hands-on tasks and immediate guidance](https://www.synthesis.com/about)
