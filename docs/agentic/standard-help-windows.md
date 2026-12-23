# Find a tool in Limo CAD

Open **Help → Find a tool**. Type part of a tool name or a clue about the problem. Try `baseline`, `joint`, `rollback` or `smooth shoulder`. Choose a workspace to narrow the results. **Clear** removes the query and the workspace filter. The results update as you type. Use **Next** and **Previous**, scroll over the list or press **Page Down** and **Page Up** with Help focused. The finder runs locally.

**Escape** takes you back from an illustrated guide to the same results. In the finder it first clears any filters, then returns to Help.

[Help home](../qualification/annie/help/help-home.png) · [Find a tool](../qualification/annie/help/tools.png) · [Filtered results](../qualification/annie/help/filter.png) · [Try edits on a copy](standalone-help-examples.md)

In the workbench, pause on a supported tool or give it keyboard focus. The book entry opens the matching example. Choose the book instead of activating the tool. If a dialog has focus, finish or cancel the dialog first. You can always return to the finder from Help.

Filter to **Solid** and search for **Chamfer**. Turn the example in the card. Choose **Instructions** for the picks, a recovery step and a question to try on another design. Would you choose this bevel or a fillet for a flat lead-in? Look at the section and identify the straight or curved face.

## When two sizes look the same

In **Find a tool**, search for `secondary units` and choose **Measure precision and units**. Follow the orange marks on both scales. The shorter ticks let you tell the marks apart without moving the endpoints. Before you choose **Compare**, decide whether a 6 mm tab will fit both slots if both widths round to 6 mm.

Search for `radius diameter` to compare a path from the centre, a path across the hole and a path around its edge. For corners, search for `XYZ delta`. Try reversing the order of the picks in your design. In a fixed frame each nonzero delta changes sign while the straight distance stays positive.

[Check the result](../qualification/annie/help/check.png) · [Compare at 150% in the light theme](../qualification/annie/help/compare-light.png)

## From a measurement to the feature that made it

Use a copy of [the coupon](../../examples/annie/print-fit.limo). Choose Top. Use a second copy for edits. Open Help → Find a tool for examples. A model preview has instructions and a separate scene. **Show me** inside an illustrated guide advances a diagram. For a measurement on your own geometry, return to your document.

| Start and entry | Smallest useful check | If the result surprises you |
| --- | --- | --- |
| Solid ribbon → Check → Measure, or the Measure button | Point at the top rim, away from the seam. The edge has a diameter of 6.300 mm. | An area means a face. Clear, then aim at the outline. Verify Radius is 3.150 mm. |
| Measure → Precision and Also show | Try zero places and inches. Raise precision to six. The same opening reads 6.300000 mm (0.248031 in). | Keep the pick. If the second unit vanished, choose one different from the document unit. Scroll to see remaining rows. |
| Pick → Bodies | Pick the top away from the hole. Size X is 30 mm. Snap point control is disabled. | Changing filter clears prior readings. Return to Vertices to target an individual corner. |
| Pick → Vertices | Pick bottom left on the top face. Click well inside the face. [The first corner stays marked](../qualification/annie/help/kept-corner.png). Pick top left to finish the 20 mm span. | A miss keeps good picks. Clear a wrong first pick. Reverse the order in Global to see −20 mm on Y. Hiding XYZ leaves the distance. |
| Browser → Bodies → Body1 → Measure | Verify Size X. Close Measure. [The original body remains selected](../qualification/annie/help/body-return.png). The approximate readout is from the display mesh. | Use the eye twice. Visibility changes while the history stays put. Check the active document before changing a feature. |
| Design History at 3/3 | Step back once with Previous feature. At 2/3 the circular rim is gone. Next feature restores the 3.15 mm radius. | If a body is visible but a hole is missing, check the history position. Return to the end and remeasure before cutting again. |

### A side instead of the other top

In [StepStand](../../examples/annie/StepStand.limo), pick Top → Measure → Faces. Click the left pad top. Switch to Front and click its front wall. A 90° angle and a zero minimum can both be right. The wall and top share an edge. Neither value tells you how high the next pad is.

Open the book beside Measure for the explanation, then close it. **Keep 1** keeps the first face even when you can no longer see it. **Keep 2** keeps only the second face and makes it the new first pick. Return to Top. Move Measure left if needed, then add the other pad top. Open the book again and compare Spacing with Minimum. Choose History to see both levels. Only one part and copy can supply this comparison.

**Plan** looks down the pad normal. **Profile** puts the rise upright and the higher end on the right. They use the nearest pair of points. Across and Rise describe that line, even if the part is turned. Hover Minimum to trace its full length. Choose Back before clicking a new view if you want the original camera. A manual orbit takes precedence.

**Which pull should change?** Choose History with both pad tops picked. On StepStand the left level matches step 4 and the right matches step 6. Reverse the picks and the shortcuts trade places. Follow Needs from each candidate to its sketch. A pull at the right level could be on the wrong side of the part. Choose Edit on a copy, predict which face moves, then measure again. A missing shortcut means the app could not pair two distinct levels with unique active pulls on this body from origin planes. You can still follow the saved dependencies.

**Which end floats?** Choose Profile → Try lip. A level 2 mm strip has a lip over the lower pad. The outline extends 4 mm onto each side. Its first lip depth comes from Minimum. On StepStand the left end lands while the right stays 2 mm high. Choose Match to try the actual rise. The outline checks two planes only. Verify the seats, the way in and any raised material between the pads. Back restores the view. The comparison leaves the part untouched.

## Check a roughing operation

Search for **Plunge milling** in CAM. Trace the outside loop, then the island to protect. A missing island loop can remove the boss. For a blind pocket, compare the bottom reference against the intended floor before you inspect the simulated stock. See the [plunge milling guide](../CAM_PLUNGE.md) for the full setup and limitations.
