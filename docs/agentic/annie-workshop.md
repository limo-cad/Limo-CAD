# Annie’s workshop | Can we trust the fit?

Start with a part you can turn in your hand. Finish by deciding which hole to print and how much travel to allow. A child can point, predict aloud, or drive the mouse. Stop at a saved result while they still want another turn.

## Movable course map

Each card is one short session. Follow the **Needs** column to swap activities. For a first visit try A1 → A2 → B1. For the engineer with a pin in hand try A2 → B3 → C1 → C3. Use B2 and B4 to diagnose unexpected changes. Leave C4 and D1 for a return visit.

| ID | Job | Needs | Open in Limo CAD |
|---|---|---|---|
| A1 | Read a view | None | Learn or Scripts → Look around a part |
| A2 | Find and measure a solid | A1 or prior navigation | Find the solid |
| B1 | Change one dimension | A2 | Make a taller tile |
| B2 | Decide what must stay equal | B1 | Annie’s box width lesson |
| B3 | Choose the right feature | A2 | Fit a pin through |
| B4 | Rescue a thin edge | B3 | Material around a mounting hole |
| B5 | Trace a missing support | B3 | Fresh copy of Fit a pin through |
| C1 | Allow for the print | B3 | Give a printed pin room |
| C2 | Transfer an allowance | C1 | Fit an axle |
| C3 | Compare a fit ladder | C1 | Blank tab → Creative → third idea |
| C4 | Check a sliding pair | C3 | d-screw-vise-fit |
| D1 | Set a travel limit | B1 and A2 | Assembly motion study below |

A1, A2, B1, B3, C1 and C2 are voiced native checks. **Learn** starts the sequence. After each pass choose **Next lesson**, then **Run in new design**. Scripts can also start a single activity. B2, B4 and C4 use recipe assertions. B4 adds live practice. The other cards use a parent and the stated CAD evidence. In the cards, **Show** names the native Show me action where available, or a parent demonstration using Help or a separate scratch copy. Close a demonstration before trying it yourself. Save each result under its own name.

To reorder native lessons move entries in [COURSE](../../desktop/src/session_bridge/native_interface/controller/annie_tutor.rs). The first entry starts Learn. Keep prediction, retry, action and pass words together with the corresponding activity. The [registry](../../crates/recipes/src/lib.rs) bundles the editable [scripts](../../examples/scripts). A change to wording should leave answer scoring alone. Rebuild and test both choices, an off-target edit, the corrected geometry and the next tab.

## A · Getting around

### A1 · One tile, many drawings

**Ask** “If I look straight down, what changes?” On paper a designer had to keep several views consistent. Turning a single digital solid gives another view without redrawing it. Read [the short history](../../knowledge/machine-design/concepts/cad-from-views-to-features.md) together and find the view controls.

**Try** Choose Top. A flat picture may look like a flattened part. **Hint** “Walk around a chair. Did the chair get thinner?” **Show** Use the solid selection preview to identify the same face, then switch from Isometric to Top on the tile.

**Check** Camera points down the practice Z axis within the native dot threshold of 0.9999. One valid extrusion still measures 30 × 20 × 8 mm. **Entry** Point to the side that disappears. **Stretch** Sketch the top and front rectangles. **Transfer** Switch to Front and verify that the 8 mm height reappears.

### A2 · Pick the whole cookie

**Ask** “Which would you pick to measure the whole solid?” The Browser lists things. History records how they were built. **Try** Choose Body and select Body1 in the Browser. Choose Inspect, find the height and close Measure. Find Sketch, Extrude and Hole in Help before choosing a tool.

**Hint** “The sketch is the cutter outline. Which piece has thickness?” Selecting a sketch can look like selecting the solid. **Show** Replay Selection Solid and point out the highlighted item. **Check** Picking the body unlocks the measurement step. A completed whole-body report on that same tile and revision must show 30 × 20 × 8 mm. A face measurement cannot pass. Ask the learner to point out the 8 mm height before closing Measure. **Entry** Point to the highlighted piece. **Stretch** Explain why Measure leaves history unchanged. **Transfer** Select the drilled plate and find the circular rim instead of the entire body.

## B · Designing parts

### B1 · Make a stack without changing its footprint

**Ask** “If we double the extrusion, what will change?” **Try** Double-click Extrude1 in Design History, try 12 mm, then reach 16. Learners often scale all three dimensions in their heads. **Hint** “I see 12. How many more to 16?” **Show** Replay Extrude and trace the fixed profile.

**Check** Valid Sketch → Extrude, unchanged 30 × 20 profile, 16 mm straight depth. **Entry** Hold two imaginary tiles together. **Stretch** Predict volume before measuring, 9,600 mm³. **Transfer** Make a 4 mm shim from another copy and verify 2,400 mm³. Ask which feature would change its width.

### B2 · Square lid or rectangular shelf?

**Ask** “If both sides start at 20, must they always match?” Equal measurements can be accidental. **Try** Pause [box width](../../examples/scripts/annie-box-width.limo.jsonc) at each chapter. Pick Equal for a square lid, independent driving dimensions for a shelf. **Hint** “Find the link between the edges.” **Show** Run the linked edit, then replace Equal with a 20 mm perpendicular dimension.

**Check** In the open sketch, the solver should report two degrees of freedom, then one with Equal, then zero with the driver. Removing Equal should free one again. Give the second side its own dimension and check for zero. Ask which edge will move before each edit. One body, zero errors. Bounds from the origin progress through 20 × 20 × 10, 25 × 25 × 10 and 25 × 20 × 10 mm. **Entry** Choose the lid that stays square. **Stretch** Explain why adding the second driver before removing Equal could conflict. **Transfer** Open separate copies of the [square lid](../../examples/annie/square-lid.limo) and [shelf](../../examples/annie/shelf.limo). Ask “Which one will still be square?” Edit the 25 mm driver in Box stock to 27 in each and finish the sketch. Confirm 27 × 27 × 10 mm on the lid and 27 × 20 × 10 mm on the shelf. Have the learner find the relationship that explains the difference.

### B3 · Make room without growing the plate

**Ask** “Will a wider opening move the outer edges?” **Try** Start at 4 mm. Change Hole1 diameter to 5, then 6. A bigger plate will not enlarge an independent hole. **Hint** “Trace the rim, then trace the edge.” **Show** Replay Hole. Compare the simple hole with a sketched Cut for a nonround opening.

**Check** A simple through-hole centered at (15, 10) on a 30 × 20 × 8 mm plate, diameter 6 mm. Matching nominal sizes leave zero diametral clearance. **Entry** Pick the circle to change. **Stretch** Measure the nearest ligament, 7 mm. **Transfer** On a duplicate try 8 mm and measure the remaining 6 mm.

### B4 · Keep the rim strong enough to test

**Ask** “Can we leave more material without changing the pin?” **Try** Run [edge practice](../../examples/scripts/annie-hole-edge-clearance.limo.jsonc). Move the center away from the negative X edge. Shrinking the hole would also change fit. **Hint** “Measure to the near rim, not the center.” **Show** Replay the diameter edit and then the position edit.

**Check** Hold stock, Y and Ø10 fixed. A center 8 mm from the edge leaves 3 mm after subtracting radius 5. That verifies a drawing requirement only. **Entry** Point to the thicker bridge. **Stretch** Predict the effect of moving 1 mm too far. **Transfer** For Ø8, test a 7 mm offset for the same rim.

### B5 · What broke first?

**Ask** “What was the hole sitting on?” **Try** Save a separate B3 copy, end the lesson and remove the supporting extrusion in that copy. Inspect the earliest failed step. If deletion also removes dependents, undo and use the rejected-hole demonstration instead. **Hint** “Look one step before the red mark.” **Show** Compare a rejected face selection with a missing upstream body. A rejected command can leave history entirely valid.

**Check** Identify the support from the actual error, Undo a destructive edit, and verify one restored solid with no errors and the original bore. For rejection verify the history never changed. **Entry** Find the missing piece. **Stretch** Explain why editing diameter cannot repair a lost face. **Transfer** Roll back before Hole1, then advance. Explain the difference between a rolled-back feature and a failed one.

## C · Designing for FDM

### C1 · Decide what CAD can promise

**Ask** “The drawing says six and six. Would you bet a whole print on that?” **Try** Use the 6 mm pin as a reference and add 0.3 mm to the hole diameter. **Hint** “Lines of plastic can leave bumps.” Equality in CAD does not prove sliding fit. **Show** Replay Measure, select the bore, and compare diameter and radius.

**Check** Same centered through-hole and 30 × 20 × 8 plate as B3, diameter 6.3 mm. Record 0.3 across, 0.15 per side when centered. **Entry** Point to the gap. **Stretch** Predict the clearance for a measured 6.08 mm pin, 0.22 nominal across. **Transfer** Try the axle below without revealing its target.

### C2 · A different axle

**Ask** “I need the same room on each side. What diameter will you try?” **Try** Start at 8 mm. Keep 0.15 mm per side. Learners may double the allowance again or add it on only one side. **Hint** “Gap, axle, gap. Trace it with me.” **Show** Replay Measure and mark both gaps on a paper cross-section.

**Check** Ø8.3 through at (15, 10), 30 × 20 × 8 stock. A trial at 8.6 should elicit a reduction of 0.3. If the bore measures 8.15 mm, trace both gaps on the drawing before another edit. **Entry** Place two equal paper strips beside a drawn axle. **Stretch** Explain why 8.15 would halve the desired gap. **Transfer** For a 10 mm pin, predict 10.3, then edit a saved copy and measure it. Compare an upright hole with a sideways hole in slicer preview. Orbiting in CAD alone leaves build orientation unchanged.

### C3 · The one-print decision

**Brief** “We have one print before we choose the guide. Can we test three fits with the same pin?” **Try** Open a blank design, enable Creative, open each idea and return to the blank tab between ideas. Save the [ladder](../../examples/annie/pin-fit-ladder.limo) separately. **Hint** “The biggest hole might slide easily and wobble.” **Show** Turn to Top and measure from left to right. Use the smallest opening that slides freely and meets the agreed play limit.

**Check** The compact mounting plate has two Ø5.5 holes 24 mm apart. The wide one spaces them 50 mm apart. Neither takes a nominal Ø6 pin. The 48 × 18 × 4 ladder has axes at X = 8, 24, 40 and Y = 9 mm. Diameters 6, 6.3 and 6.6 isolate clearance in one build. The ladder trades extra holes for comparable conditions. Its short bore can conceal binding in an 8 mm deep guide. **Entry** Order the holes by size. **Stretch** Set a maximum acceptable sideways movement before testing. **Transfer** Repeat the winning size in the thicker C1 plate. A failed repeat is evidence against assuming equal fit at different engagement lengths.

**Parent bench check** A parent handles the printer and small parts, presents cooled samples and keeps hold of the pin. Stop at resistance. Compare the same pin and material across two orientations, keeping other settings fixed. Record a row for every sample, including failures. Check toolpaths and supports before printing. No physical result is assumed.

| Date and drawing revision | Printer, nozzle, layer, profile and compensation | Material and lot | Bore axis vs bed, support | Nominal and measured bore, pin Ø, instrument | Slides, binds, play and repeats | Decision |
|---|---|---|---|---|---|---|
| Pending | | | | | | |

### C4 · Replace a round hole with a captive slide

**Ask** “Can a part slide without lifting out?” **Try** Replay the [vise coupons](../../examples/scripts/d-screw-vise-fit.limo.jsonc) and identify the matching dovetail and screw pieces. **Hint** “Trace the wider head under the lip.” No interference between separated specimens says little about friction when assembled. **Show** Section the guide, then compare its print pose with the C3 ring.

**Check** Four bodies, solved assembly and no interfering pairs in the supplied layout. Verify the guide specification of 12 mm base, 28 mm head, 8 mm height, 40 mm engagement and 0.4 mm clearance. **Entry** Match the pairs. **Stretch** Explain why a round pin allows rotation and a dovetail resists it. **Transfer** Change orientation in a slicer copy and identify any newly supported faces. Use the bench record for a physical trial, adding turning effort, sliding effort and wear.

## D · Motion and verification

### D1 · Stop before contact

**Ask** “Can the slide run a full second?” **Try** Extrude two 10 × 10 × 8 blocks from XY with lower corners (−12, −5) and (2, −5). Ground the first. Join negative X planar faces with a slider. In a one-second motion study drive primary translation from 4 mm at −5 mm/s with zero acceleration. **Hint** “Which pose are we measuring?” The static joint can already touch. Use the driven starting offset to predict the event.

**Show** Evaluate the study at 0.75, 0.8 and 1 second. Use [swept clearance](../ASSEMBLIES.md#interference-clearance-and-contact-stops) at 20 Hz, zero threshold, continuing after contact. **Check** 21 samples including endpoints. First contact at 0.8 s, final offset −1 mm and peak overlap 80 mm³. Sampling can miss events between frames. **Entry** Say stop as the gap closes. **Stretch** Derive overlap from 1 × 10 × 8 mm. **Transfer** Set travel time to 0.7 s. Expect 0.5 mm remaining. Recheck before choosing a limit. This is geometric interference only.

## Supervised rounds

Future, unscheduled work. Continue developer trials with fresh examples and deliberate mistakes before inviting learners. No family session or follow-up date is assumed.

Use an isolated profile, no microphone or cloud, and sample designs. Keep personal observations local. Record age band and task only. Ask permission to continue and let either child stop. Do not record a child’s voice or image.

1. Offer the younger learner A1 and A2. Let them choose who drives. Wait for a prediction before locating a control. Ask them to point out the same solid in another view. Offer B1 if they want another turn.
2. Offer the older learner B1 and C1, then C2 without supplying the number. Ask them to explain the extra space with a drawing. Let each child try a changed example away from the other’s answer.
3. For each attempt record first choice, independent action, hint requested, adult help (read, point, demonstrate or take over), exact CAD result, and explanation on transfer. Ask “When did Annie help?” and “When should she wait?” Record behavior separately from interpretations.
4. Choose one observed obstacle and change one prompt, control or demonstration. Repeat on the same device with a fresh copy and a changed task, such as Front instead of Top or a 10 mm pin. Compare help level, correct explanation, voluntary continuation and any new confusion. Preserve inconclusive results.

| Learner | Round and revision | Task and prediction | CAD result | Help and point of difficulty | Response to Annie | Transfer explanation | Change and retest |
|---|---|---|---|---|---|---|---|
| 5 | Unscheduled | | | | | | |
| 8 | Unscheduled | | | | | | |
