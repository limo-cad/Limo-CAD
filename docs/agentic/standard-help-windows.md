# Find a tool in Limo CAD

Open **Help → Find a tool**. Type part of a tool name or a clue about the problem. Try `baseline`, `joint`, `rollback` or `smooth shoulder`. Choose a workspace to narrow the results. **Clear** removes the query and the workspace filter. The results update as you type. Use **Next** and **Previous**, scroll over the list or press **Page Down** and **Page Up** with Help focused. The finder runs locally with Annie off.

Look at the workspace and format on each row. **Illustrated** walks through a decision. **3D model** opens an example you can turn. To try both, search for `chamfer` and compare the Solid results. Search for `keyboard shortcuts` to practice navigating Help.

In the workshop, **Escape** steps back from the sheet to its list, then to Help.

[Compare Chamfer results at 175%](../qualification/standalone-help/finder-formats.png) · [Open a separate practice tab](../qualification/standalone-help/practice-copy.png)

If a workspace hides every match, choose **Show matches in all workspaces**. It keeps the search words. **Back to results** keeps the query, workspace and page. **Escape** dismisses an enlarged diagram, the practice picker or open instructions first. From the guide it returns to the results. In the finder it clears the filters before returning to Help. Use the close button to leave the panel.

In German, Spanish and Simplified Chinese, try `Nachkommastellen`, `decimales` or `小数位数`. The Finder includes translated text for 149 standalone illustrated guides, the additional Annie guide and 58 model procedures, including recovery notes. For a drawing, try `Maß verschieben`, `mover una cota` or `移动标注`. The search matches a question as well as the tool name. File names, user content and some live CAD messages can remain in their original language.

To find the companion guide, try `Annie einschalten`, `activar Annie` or `启用 Annie`. Opening the guide leaves Annie off. **Practice** opens the matching sheet. **Open a practice copy** starts a separate model. The workshop content itself has a separate translation scope.

When a guide opens, the focused action carries the current instruction and diagram caption. Use **Try a change** to hear the question, then **Compare** for the answer. Escape leaves an enlarged diagram before it leaves the guide. See the [Windows language and screen reader review](../qualification/standalone-help/Localization.md).

[Help home](../qualification/annie/help/help-home.png) · [Find a tool](../qualification/annie/help/tools.png) · [Filtered results](../qualification/annie/help/filter.png) · [Try edits on a copy](standalone-help-examples.md)

## Make a block taller without losing its footprint

Start on a copy. Suppose a stop must reach 12 mm above the table and still cover the same 30 × 20 mm mark. Look from the top. Can you tell whether it is tall enough? Turn to the front and find the edge you would lengthen.

Open **Help → Find a tool**, type **make this taller** and choose **Sketch · Make a first block**. Leave Annie off. With a finished rectangular block made from one origin sketch and one straight pull, compare **Top · XY** and **Front · XZ**. They share a scale. **Show me** identifies the step to edit. **Stuck? → Resume** returns to the same step. Close the guide before editing.

| Start with one 30 × 20 × 8 mm solid | Which input controls the change? | Check after rebuilding |
| --- | --- | --- |
| [FlatFoot](../../examples/annie/first-block/FlatFoot.limo) has a horizontal sketch | Double-click **Extrude1** in Design History. Set the distance to 12 mm and apply. | Z goes from 0 to 12. The top view should cover the same rectangle. |
| [FrontFoot](../../examples/annie/first-block/FrontFoot.limo) has a vertical sketch | Open **Sketch1**. Change the vertical 8 to 12, press Enter and choose **Finish sketch**. Keep the 20 mm pull. | One solid reaches X 30, Y 20, Z 12 from the origin. |
| [BridgeEnd](../../examples/annie/first-block/BridgeEnd.limo) starts from the end | This time extend the span to 34 mm. Change **Extrude1**, keeping the 20 × 8 mm end. | The ends should sit at X 0 and X 34. Check the end sizes again. |

**The solid rebuilt but the back moved.** On FrontFoot a 12 mm pull makes a valid 30 × 12 × 8 mm part. The pull runs along Y. Use **Undo**, check for 30 × 20 × 8, then try the sketch edit. In a new part also check which way the pull points. The right lengths can sit on the wrong side of your mark.

If you see the starting example instead of two views of your part, check the active tab, finish or cancel the current operation and inspect the end of Design History. A demonstration alone cannot tell you which step controls a more complicated model. In a blank design use **first sketch** to start at the plane choice.

## Will the other side move?

Open a copy of [the square lid](../../examples/annie/square-lid.limo). With the sketch finished, search **will both sides grow** in **Find a tool**. Choose **Driving and reference dimensions**. Read the X and Y sizes and imagine a stop 1 mm behind the back edge. Widen the front by 2 mm on paper. Which way would the back edge move? Choose **Show me** to see what the sketch rule predicts.

Try a second part before checking the table. Each starts with a 25 × 25 mm top. The first example stop sits at Y 26 and the front stays at Y 0. The mark across the Y bars shows the proposed limit. A new forecast puts a new stop 1 mm behind the current edge. Checking a trial keeps the original limit. A book needs support for 24 mm.

| Design | Expected depth after widening to 27 mm | What would you check? |
| --- | --- | --- |
| [Equal](../../examples/annie/square-lid.limo) | 27 mm | The side matches the front. The back passes the stop by 1 mm. |
| [Separate sizes](../../examples/annie/independent-square.limo) | 25 mm | The back stays still and the book fits with 1 mm to spare. |
| [Copied width](../../examples/annie/cupboard/Sample3.limo) | 27 mm | Even without Equal, the side formula uses the front. |
| [Shared total](../../examples/annie/cupboard/Sample4.limo) | 23 mm | The stop clears, but 1 mm of the book hangs over. |

**Check result → Try on a copy** opens the current design in a separate trial tab, including unsaved finished edits. In that tab right-click the sketch in Design History, choose **Edit sketch**, change the front dimension, press Enter and **Finish sketch**. Use **Help → Find a tool**. The first number on each row is the plan. The second comes from the finished solid. Measure both spans to cross-check.

**Recover a missed order.** On Shared total, start at 26 × 24 and aim for 28 × 22. Try 29 across instead. The solid rebuilds. Help shows why the 29 × 21 result misses both sizes. Choose **Back to part**. Use **Undo** to return to 26 × 24, or edit the width directly to 28. Finish the sketch and return to **Find a tool**. The original trial stop is still at Y 25.

**New forecast** starts another question for the current size. **Check my copy** returns to the last trial order on that tab. Starting another trial replaces that order. Keep a note of any earlier target. If the geometry no longer supports a comparison, return to the finished part and inspect the sketch rule directly. Replacing a formula with its current value can leave the picture unchanged while changing the next edit.

## Put a pin against the measured wall

In **Measure**, pick a complete inside rim. Open **Pin gap**. Enter the diameter of a round pin in mm or use **Try** to fill a smaller example. Leave both tolerances at zero and choose **Check gaps**. With positive clearance a pink circle marks the pin at the measured rim. The cross marks its center. Choose **Touch wall**, then **Centre pin**. Watch the gold opening. This is a section at the rim. Check the depth and surrounding parts separately.

On [Reef](../../examples/annie/rounding/Reef.limo) enter 7 mm. The two 0.1 mm gaps become one 0.2 mm gap opposite contact. Changing an input clears the drawing. Try ±0.15 mm on the hole and ±0.1 mm on the pin. The tightest pair overlaps by 0.05 mm. Choose **Back** to return to the measurement.

In **Help → Find a tool**, search for **copy unsaved changes**. Choose **Practice A2m → Read steps → New problem → See answer**. Change the proposed hole before checking both ends. The marks bound the accepted interval. The colored bar is the range across the possible pairs. These controls leave your model alone. To verify the middle proposal, open a copy of [Inlet](../../examples/annie/rounding/Inlet.limo) and repeat the same 7 mm pin and tolerances. Change **Hole ±** from 0.15 to 0.20. Which end fails now?

## What still needs saving?

In **Help → Find a tool**, search for **save failed** or **which files still need saving**. Read the active tab number, its destination and the number of other tabs with changes. The status comes from this window. It does not inspect the disk. A new copy with no destination needs **Save As**. If the filename is shortened, match the tab number in **Open documents**.

If saving stops during exit, cancel the close. Leave every edited tab open while you check the list. Some writes may already have succeeded. Choose an unsaved tab and use **Save As** with a fresh filename in a writable folder. Reopen the copy and measure the feature you meant to keep. Repeat for the other changed tabs. Renaming the project alone cannot protect an earlier file.

## Find the working tab before saving

With two or more designs open, click the number beside **+** for **Open documents**. Look for the project name, filename and save state. Choose the entry to see its Browser and Design History. If you are editing a sketch or feature, finish or cancel the edit first. On a focused tab, Left and Right move one document at a time.

Try a working part with an unsaved edit, a Trial from **Duplicate current** and a Copy from **Open saved copy**. Starting from Copy, **Previous document** can take you to Trial even when the working part is hidden. Check which part changed before saving. Two identical project names can lead to different files. If both are called **Pin guide.limo**, look for the folder beside the filename. For example, **Green → Parts** and **Amber → Parts** can each have a guide. Use Home and Down in the list, then Enter. Measure the opening before saving. The tab number tells you the order in this window. It can change after closing a document. Use a fresh name for a copy with no file.

## Find an editable example

Choose **Scripts → Browse examples** and search by a part, an operation or a task. Try `raise a part`, `round corners` or `construction_plane_offset`. The matches include tools the example uses along the way. Open a result to inspect its source. Run in new design is a separate decision. Return to Browse examples to pick a different match or Clear the filter. From B5h choose **Read steps → New problem → Foot script** to jump straight to the raised foot. On **See answer**, try each shelf. A third editable copy appears when neither original reaches the shelf without crossing it.

## Does zero gap mean the strip is supported?

With Annie off, open [Seated](../../examples/annie/cupboard/Seated.limo), also available through B2b → Save shelves. Choose **Right view**. At enlarged scale use **›** in Design History until **MoveCopy1** comes into view. Double-click it. **?** opens **Check contact after a move**, also in Find a tool under **zero gap**.

The shelf has a ledge from Y 20 to 21 mm. The loose strip starts at Y 30 before the move. Change **Translation Y**, choose **Try rebuild** before pressing Enter, then **Hide trial** to try another value. A successful rebuild alone accepts all three positions.

| Y move | Strip after the move | Check |
| --- | --- | --- |
| −9 mm | 21 to 24 | An edge touches. The horizontal contact area is zero. |
| −11 mm | 19 to 22 | The strip overlaps the top of the shelf. |
| −10 mm | 20 to 23 | One millimetre sits on the ledge across 25 mm. That gives 25 mm². |

Choose **Cancel** to leave the document unchanged. **Horizontal contact** measures opposing horizontal faces on two solids at their source placements when the kernel reports zero gap without interference. It requires simple rectangular horizontal faces bounded by X and Y planes. If that line is missing, do not assume zero. This check says nothing about tipping, fastening, strength or motion.

## Move a part without making it thicker

For an edit that changes both ends, open [Runner](../../examples/annie/Runner.limo) on a copy. Double-click Shelf height in Design History. Change Offset distance from 6 to 9, then click Try rebuild before Enter. Compare the two part Z planes in Original solid and Trial solid. Open **? → Move a part or change its thickness?** and return. Cancel. Repeat with Extrude1 set to 13. Both tops reach 19. The undersides are 9 and 6 respectively. Try the order that must keep the old underside. The readout compares one changing pair of axis-aligned planes on the single part. It cannot establish rigid motion, clearance or a fit.

## Check which end a fillet will change

Start with an editable copy of [EdgeStart](../../examples/annie/EdgeStart.limo), 60 × 30 × 14 mm. Leave Annie off. Pick Top, then **Refine → Fillet**. Move the panel if it covers an edge. The **?** in a new Fillet or Chamfer form opens **Pick the right rim for Fillet or Chamfer**. Find the same guide by searching for *keep the bottom sharp*. The bracket replay under Fillet is a separate example.

Pick a top edge on the input solid. The Edges card uses its boundary on a flat end face to report part Z. Pick again to remove it. On a plain blank, mix one lower pick with three upper ones and compare the counts before pressing OK. Clear them, then try four upper edges with a 2 mm fillet. A smooth chain may extend beyond the picked edges. The card describes only the picks. It leaves the usual prompt on shapes without two distinct horizontal ends and four upright walls.

Cancel to keep the original or apply on the copy and inspect from Front. Try Undo. Compare [EdgeA](../../examples/annie/EdgeA.limo) with [EdgeB](../../examples/annie/EdgeB.limo) from [B5h](../../assets/annie/learning/tutor/shape.md#b5h--find-the-rim-again). Both finish 12 mm high. Neither the final height nor the number of fillets tells you which end changed.

With Annie enabled, clear the selection on one finished copy. **Ask here → Check in profile** temporarily looks squarely at a side with the part’s Z axis up. **My pick** returns to the starting view. **Trace dependencies** opens the completed fillet. Use **Previous feature** and ask again. There is no finished round at that point. Roll forward to inspect the result again.

## Move a hole from an edge

On a copy of Pebble, use **Top**, double-click Hole2, and scroll down until the readout below Position V is in view. At 1360 × 860 the second scroll exposed it at 150% and 175%. **Zero** and **Start** are in part coordinates. The directions belong to the chosen cut plane. The adjacent **?** opens an illustrated guide. Close the example to get back to the same fields and the unfinished preview.

For this face, X 15 is zero. Try 25 mm for U. Start reaches X 40, past the edge. The trial stops without changing the model. **Hide trial** returns to the offsets. Direct OK also refused this cut and allowed correction. Choose U 10, keep V −5 and try again. Both ends of the 3 mm opening move from X 5 to X 25. Undo and Redo recover the two positions. A second solution keeps U −10 and changes V to 5, moving the opening from Y 5 to Y 15.

The edit check compares target face count and measured volume immediately before and after the selected step. It can catch a whole cut missing the part. It cannot certify that every requested position in a group removes material. The move comparison needs two matched rims on the same through wall, a single solid and one changed part axis. Ambiguous changes still need inspection.

## Locate the hole or measure to its edge

Open a copy of [PebblePlan](../../examples/annie/PebblePlan.limo) in **Drawing**. Try **More dimensions → Ordinate**. Start on the upper left corner by mistake. **Choose a new zero** keeps you in the tool. From the lower left, choose **Ends** and the left dot on the small hole. In **Read points**, X is 3.5 mm and Y is 5 mm. Return to the label and delete that annotation. Repeat with **Centers** and its square for (5, 5). Use the filters if the marks are close together. The dot is a projected endpoint. On other parts a rim endpoint can lie somewhere other than the nearest edge.

Edit Hole2 in Solid Modeling on [CenterLocation](../../examples/annie/CenterLocation.limo). Try U 10 without changing V. The linked center moves to X 25 while Y stays 5. Compare [MovedLayout](../../examples/annie/MovedLayout.limo). Select the label and press Enter on **Read points**. It uses the resolved picks, both view axes and model millimeters even if the label shows one axis or different units. **Swap zero** reads the opposite trip as (−25, −5) in this view. The sheet and its export still use (25, 5). **Restore zero** or **Back to label** ends the trial. With Annie enabled, ask **Which point?** for help choosing the stop. The Finder guide is illustrated. The four C3g drawings are editable copies.

**Recover a missing dimension.** On a fresh CenterLocation, right-click Hole2 in Design History and choose **Roll back before**. In Drawing the ordinate disappears and PDF export reports the unresolved reference without writing a page. Press Enter on **Review links**. Choose **Target** and pick the square on the remaining hole. The proposed Ø6.45 mm center belongs to Hole1. **Reset pick → Sheet setup** discards the candidate. In Solid Modeling use **Roll forward to end** on Hole2. Check the returned ordinate at (5, 5) mm and one-page export. This exercises rejection and recovery through history. For a deliberate change on a separate copy, use **Apply repair** on that larger center. If the origin is still missing, export remains blocked. Press Enter on **Review links**, confirm **Origin** and pick the lower left corner in the same view. Apply again. Check (15, 10) mm, the leader and one exported page. The first Undo restored the partially repaired annotation. The second restored the rolled-back sheet. A valid export alone cannot tell you which hole the drawing was meant to describe.

## Make it lighter and keep the fit

In **Find a tool**, try “too heavy”, “make it lighter” or “grams”. The everyday guide is illustrated. For a live comparison on a copy of FitCoupon, pick Body1 and draft the black Generic ABS preset. Choose **Compare mass**, pair 1060 and 1040 kg/m³, type a 4.80 g maximum and choose **Show masses**. One estimate starts over the limit. Follow **History** to Hole1. Try a diameter of 6.6 mm with **Try rebuild**. The denser estimate just passes, but a 6 mm pin has 0.6 mm of play across the diameter. Cancel, then use **Needs** to try 7.8 mm on Extrude1. This keeps the smaller opening and shortens the guide. Neither trial can guarantee printed mass. Cancel returns to the comparison. With Annie enabled, **Ask here → Mass limit** discusses the trade in the current trial.

**Which name will travel?** A material can still carry a color name after a swatch changes. In Appearance, read the **3MF label**. Keep an intentional name, switch to the hex code, or type a replacement. Apply to store it, or cancel to leave the body alone. With a black ABS preset, changing the swatch to `#D48125` and explicitly naming it Amber produced a standard definition 3MF with `ABS, Amber` and `#D48125`. Undo, Redo, save and reopen preserved the expected body records and edge geometry. No slicer or physical printer was involved.

## Check cam lift

Start with a single flat end of a circular disk with one cylindrical through hole. In **Measure → Cam lift**, watch the little mark on the turning rim. The center of the bore stays fixed. The bottom edge of the wide, level card follows the top of the rim. The panel always starts at **Low**. It does not change the orientation of your model.

Predict the rise, then use **+45°** until the card starts to fall. Compare **High** with **Low**. **Check lift** calculates the full rise from the measured offset, before rounding. **Back** or **Escape** returns to the rim readings. Increase precision there to investigate a close call. For a centered wheel compare the rotating mark with the stationary card. Enlarging only the hole leaves the rise unchanged as long as the disk is still intact.

If the button is missing, clear the picks and select the flat face away from the edges. A stepped bore, blind pocket or extra face can rule out this simple disk model. For the illustrated example, open the book inside Cam lift or search **Find a tool** for **flat card**. The local article is `guides.measure_lift`. The picture uses its own dimensions. Close it to resume your measured turn. Try [KeepLift](../../examples/annie/print/KeepLift.limo) and [KeepSize](../../examples/annie/print/KeepSize.limo) side by side. Check actual contact, guide friction, loads and clearances separately.

### Can the foot still touch if the top escapes?

In **Help → Find a tool** search for *narrow card*. Try [OffsetCam](../../examples/annie/print/OffsetCam.limo) on a copy. Pick the flat ring in Top view. Choose **Measure → Cam lift → Foot**. Use 3 mm across with the foot centered 2 mm to the right of the axle. Choose **Check**. The shift locates the middle of the foot. A negative number moves it left.

1. At Low, the top is outside the foot. Step by 45° twice. At 90° the high point sits on the flat. Predict the contact at the opposite side.
2. Choose **Farthest**. This puts the high point as far from the foot center as possible. The foot runs from +0.5 to +3.5 mm. At 270° the top is at −1.25 mm. Follow the ring at the left corner. The disk can still reach it, about 5.739 mm above the axle. **Back** keeps the angle and restores the wide card at 6 mm.
3. Try **Center → Check** with the same 3 mm width. The top now stays inside by at least 0.25 mm through the full turn. Reduce the width to 2.5 mm. At two positions the top just reaches the edge. A blank shift centers the foot.

The Foot bar spans the level foot. The Top bar spans the entire sideways sweep of the disk’s top. Watch the tick move along that bar. Height is for the current angle. The last line reports how far the top stays inside the nearer end at worst, or how far it goes outside. At an edge the foot can rest lower than the wide card. If neither the face nor a corner can rest on the upper arc, there is no supported height. The analysis assumes a level, vertically guided foot, a rigid round disk, one axle and ideal contact. Check the actual guide, side loads, friction and continued contact separately.

### Keep enough lift after a repair

Try **Help → Annie’s workshop → C2g** or search for **bore position**. Use a separate copy of OffsetCam with a centered 2.5 mm foot. After **Check** choose **Bore**. Enter the proposed distance between the two centers. **Compare** keeps both diameters and the guide fixed. A 1 mm offset improves the wall from 1.75 to 2 mm and keeps the top 0.25 mm inside. The wide card rises only 2 mm. Try 1.2 mm for a job that requires at least 2.4 mm of rise. The 0.05 mm spare width may be too little for the real guide. Try 3 mm to see why the ring needs a wall.

The two strips show a cut across the centers. The gap represents the bore and the tick marks the axle. Compare the wall on the right. Rise uses the wide card. The narrow foot can follow that result while the top stays underneath. Try the [worked repair](../../examples/annie/print/Bird24.limo) after making your prediction.

**History** follows the actual inner rim. A rim match means the diameter, axis and extent are consistent with one completed hole feature. Confirm the saved face coordinates. They can start somewhere other than the disk center. For example, NightCam’s V of +1 mm locates the starting point at Y of −1 mm. Very small computed coordinates appear as ≈0. With no unique match, use the last active step and follow **Needs** to inspect the sketches. Close History to keep comparing. Choose **Edit** on a copy to try a real change. Check the rebuilt diameter, nearest wall, rise and contact on a fresh measurement. **Back** from Bore returns to the unchanged foot and angle. A corner contact can give a different height from the wide card.

## Does the strip go around the holes?

Open [Corner](../../examples/annie/print/Corner.limo) in **Top**. Choose **Measure → Pick → Geometry** and pick the flat top away from the hole. If you get a diameter, clear the edge and try again. Hover over **Outside** and **Inner rims** to trace each route. The edge of this plate needs 200 mm of trim. Lining the opening adds about 18.85 mm. **Loop length** counts both. Allow separately for joints and waste.

Open the book to **Measure a border around a plate** and try a wider hole. Close the example and check [Latch](../../examples/annie/print/Latch.limo). The outer edge is unchanged. The opening now needs about 25.13 mm. If any inside loop is a slot or an incomplete circle, measure the individual edges along the intended route. This split needs a flat face with complete circular inner boundaries.

## Slide a body through a rectangular opening

Pick one whole body in the Browser, then open **Measure → Gate**. Starting with Measure also works. Set **Pick** to **Bodies** and select a solid. Clear an edge or a second pick first. Choose a global travel axis. The other two spans come from the measured occurrence in its current placement. Camera orientation does not change them. Enter the clear width and height in mm and choose **Check**. The colored rectangle is the body’s outer span. The outline is the opening. Thick ticks mark tight sides. Read the numbers for small differences.

On [FitCoupon](../../examples/annie/print/FitCoupon.limo) keep X, set 9 wide and 21 high. Y = 20 mm is too wide by 11 mm. **Roll 90°** tries putting Z = 8 mm across and Y = 20 mm up before entering. Both directions now have 1 mm spare overall. Set width to 7.9 and check again. A picture that looks nearly flush can still be 0.1 mm short. Try Y travel. Neither roll takes a 30 mm span through that gate.

**Six ways** compares all three travel axes and both rolls. Read one row from left to right. **Go** names the axis pointing through the gate. The next pair gives the directions across and up. The last column shows the smaller of the two total gaps. Pick a row to inspect both gaps. **Back to gate** keeps your original direction. Neither route changes the body. A tie can be two failures. Try 8 × 8 mm, then 8 × 20 and 9 × 21. Ask here can explain the result while the table is open. These six tests use the outside box, an empty approach and a straight pass. A diagonal path or a moving obstruction needs separate work.

**Bring a different part to A2.** With a single body in Measure, open **Help → Annie’s workshop → A2 → Read steps → My part**. Send its measured box along global X. Flat puts Y across and Z up. Predict before you try Rolled. Switch gates and predict again. **Try in Gate** carries your chosen opening and pose to Measure with the actual body still selected. Reopen the workshop to continue. To protect a Gate already in use, the button is offered only on a fresh body reading. **Kit part** goes back to the supplied model. For the second pair choose **New problem → My part**. The kit answer is about Strip7. After changing a dimension in your own sketch, finish it and measure again. Watch which limit changed.

**Tilt before sliding through.** Use [OtherEnd](../../examples/annie/print/OtherEnd.limo) on a copy. In Design History change Extrude1 to 1 mm. Pick Body1 and check a 7 × 6 mm gate with X as travel and Y across. **Six ways → Tilt along X** starts at 45° from the current row. Both spans are 6.364 mm. Tip down 5° and inspect the two total gaps. **Best 1° step** tries all 91 whole degrees from 0° through 90° and keeps the largest of the smaller gaps. It checks the outside box with that angle held still, assuming an empty approach and opening. A real part can differ. Back to six and Back to gate keep the original row and sizes.

Try 7.05 × 5.58 mm. The best whole degree fails, but +0.5° from 36° clears by 0.024 mm across and 0.018 mm vertically. Read the numbers because the difference is smaller than a line on the screen. Open the book in Tilt or search **slide at an angle** in Find a tool to compare the two poses. With Annie enabled, ask **Why?** to check the assumption behind the result.

**Turn inside** is available after Check. The case turns around its center inside a rectangular opening, with the travel axis held still. Set both sides to 21 on FitCoupon along X. Look at 0°, 45° and 90°. Now choose **Widest** and **Tallest**. Each reaches the same 21.541 mm diagonal at a different angle. The full quarter turn uses the maximum span over all angles. A rounded part may clear where its box cannot. Use **Back** or Escape to return to the same sizes. Test 22 wide and 21 high, then 22 both ways. Practice [A2i](../../assets/annie/learning/output/pdf/the-corner-that-got-away.pdf) has a second case with a different answer.

In A2i choose **Read steps → New problem**. Make a separate prediction for each door. Open Strip7 and choose **Measure → Gate**. After checking, use **Help → Annie’s workshop** to see the problem next to the measured turn. Closing the reading preserves your place for another trip. Try travel along Y or a rectangular opening to see how those change the question. A different body with the same end spans tests the same rectangular case. The workbook remembers choices within the activity. It gives no credit for looking at a solution.

The book opens **Will a body fit through a gate?** with a separate illustrated example. **Practice A2 → Read steps → New problem** compares two different gates using [Strip7](../../examples/annie/print/Strip7.limo). **Back** in Gate restores the body readings. **Clear** removes the trial. Annie is optional. With the panel on the right, **Ask here** after Check compares the limiting dimension and the other roll. Changing the trial retires the old explanation.

This is a nominal straight pass through a clear rectangle with room to line up beforehand. It does not move the model or check other bodies, corner radii, a turn in the opening, manufacturing variation or a physical fit. Within 0.000001 mm of a limit the comparison reports no clear gap.

## Measure a circle that looks oval

With Annie off choose **Top** on [Latch](../../examples/annie/print/Latch.limo). In **Measure → Pick → Edges**, select one circular edge. Compare **Face on** and **Tilt 60°**. A rim can look narrow and still read 8 mm across. Open the book while comparing. Close the guide to keep the measurement. **Back** restores the earlier view. Closing Measure restores it too, unless you chose a new view in the meantime.

For a flat face, compare the area at both angles. These views use the picked occurrence. The camera moves around the center of the circle or flat face. No component moves. A partial arc or curved wall does not give this comparison. A center or vertex can offer **Use whole rim**. Clear any second pick to compare again. When the panel covers the rim, use the arrow in its heading.

## Find the thinnest part of a rim

With Annie off, open [OffsetCam](../../examples/annie/print/OffsetCam.limo) on a copy. In Top view pick one flat ring and open **Measure**. **Min rim** and **Max rim** show the two strips on the line through the centers. Hover over either reading to isolate it. **Bore offset** shows the center separation. Use the arrow in the Measure heading to uncover the other side. Precision and secondary units apply to the widths. A rounded zero can hide a small offset.

The book beside Measure opens **Measure rim width** for that face. A section shows the hole between two strips. The upper tick marks the disk center. The lower tick marks the hole center. Predict the result of increasing the diameter by 1 mm. Choose **Show me → Check result**. Only the diagram changes. Close the guide and Measure. Edit Hole1 on the copy and pick again. Here 1.75 mm becomes 1.25 mm on the narrow side. Undo and remeasure. Check other depths separately.

**Clear** and pick the flat face again if the book is about measuring a round opening. A circular edge keeps that guide and the pin check. The rim readings need a flat end bounded by two full circles and a verified cylindrical opening. No width is inferred from a post, a partial arc or the screen outline. **Help → Find a tool → thinnest wall** opens the independent illustrated comparison. The full local article is `guides.measure_wall`.

## A pin catches in the guide

Search **swap pins** or **fit trial**. With Annie off, use **Measure** to pick the inside circular edge of a straight through hole. In **Pin gap** enter the pin diameter and both tolerances in mm. **Check gaps → Swaps** compares the measured drawing with invented reports. Choose **Try a rule**. Each button names the pairs you expect to catch. Predict a pass for every other pair. Look for a swap that could prove you wrong. **Change rule** keeps the results you have seen. **My own idea** lets you continue without a preset rule. **Next case** starts a fresh practice report. **Pin gap** returns to the same reading. A post or a blind hole cannot run this through test.

For example, open a copy of [FitCoupon](../../examples/annie/print/FitCoupon.limo). Its 6.30 mm hole leaves 0.30 mm across a 6 mm pin. Set both tolerances to zero. In practice 1, A catches in guide 1. Suppose both pins catch in guide 1. B passing in guide 2 agrees with that prediction. It also agrees with “only A catches.” Try A in 2 to separate those two ideas.

In **Try a rule → Try sizes**, the starting diameter sits next to each box. A blank uses that size. The model assumes straight, round parts lined up and calls a positive gap a pass. Try 6.40 for A. Both A gaps become −0.10 mm. Both B gaps remain +0.30 mm. **Test sizes** compares those predictions with only the open squares. Reveal the remaining pairs. The pattern fits, yet A exceeds the size you allowed. Check the actual part before changing the design. Clear a box to use its starting diameter again.

Try a fresh copy of [LargerBore](../../examples/annie/mass/LargerBore.limo) with a 6.30 mm pin. The 6.60 mm hole leaves the same nominal gap. In practice 4 only A in 1 and B in 2 catch. Can four diameters explain this? To pass B and stop A, guide 1 needs A to be wider. Guide 2 would need B to be wider. The assumptions cannot all hold. Check alignment and shape. The illustrated route is `guides.measure_sizes`.

If you enable Annie, leave Swaps on the right. **Ask here → My rule** checks the current prediction. **What can we tell?** uses only the results already visible. **Size limits** compares the tightest and loosest ideal sizes. Change one report or reveal another square. Ask again. The next suggestion can change without an edit to the solid.

**Try a turn by hand.** Open **Help → Annie’s workshop → C3n** or use [the two pin cutouts](../../assets/annie/learning/output/pdf/will-a-quarter-turn-help.pdf). The paper model uses 1 mm of flattening to make the difference easier to see. Both pins start with arrows up. The worked example below uses a smaller change.

**What if I use the same pin?** Search **test my hole limits** or open the book after checking a nonzero hole tolerance in Pin gap. The book keeps the largest pin for all three holes. Loosest in Measure uses the smallest pin. With a 6.3 ±0.2 mm hole and a 6 ±0.1 mm pin the two readings at the large end are 0.4 and 0.6 mm. Halving the hole tolerance in Help leaves the original trial untouched. Use C3p for the two editable layouts. Annie can build a separate pair for your checked hole sizes through Ask here → Plan coupons → Build both.

**Could shape explain the catches?** In Swaps choose Try a rule → Try ovals. Start with [FitCoupon](../../examples/annie/print/FitCoupon.limo) and a 6 mm pin. A blank or zero keeps both pins and guides round. Try 0.40 mm. This shortens one diameter of every section and leaves the other as drawn. The long direction runs across for A and guide 2, up for B and guide 1. You are proposing a shape independently of the diameter tolerances. Read width × height. Choose **Check four** and select each pair for its two total gaps.

A in 1 needs another 0.10 mm across. B in 2 needs another 0.10 mm vertically. Both other pairs clear by 0.30 mm in each direction. Choose **A in 1 → Turn A 90°**. Predict both results in that row, then check. A now clears guide 1 and catches in 2. Pin B stays put. Clear the loss field to compare with circles. **Rules** keeps the separate practice reports intact. Open the book for an illustration. With Annie enabled, **This pair** reads the two gaps after a check.

**Try a diagonal fit.** Start with A wide, 6 mm in FitCoupon’s 6.3 mm opening. Enter 0.50 mm. Choose **Turn A 45° → Check four**. Before the check, the pin label gives its two principal diameters. Afterward the marks show parallel fences and the labels give the full widths between them. Select **Turn fences** to compare across, up and back to the slant. Neither part moves. The pin’s projected width and height both clear the sides of guide 1. Yet a pair of parallel lines about 22° from the vertical reveals a total width excess of about 0.054 mm. Reduce the loss to 0.40 mm and check again. Undo the 45° turn to compare the original pose. The two guides and pin B have stayed still.

For straight, centered ellipses held in one pose, the opening must be wider in every direction. When the axes line up, checking the two matching diameters suffices. After a 45° turn, **Slant gap** compares the widths in the direction where the squared opening width minus the squared pin width is smallest. Its sign decides containment. It is a total width difference in that direction. Do a separate check for local wall clearance, turning in place, ridges or changes with height. The trial cannot identify the cause of a real jam or predict printer behavior.

**Real parts** starts a separate table. Record a single setup. Use only supervised observations of cooled parts. Tap a pair to cycle through pass, catch or blank. **Save locally** creates a new text file in the application settings folder under `fit-trials`. On standard Windows profiles this is `%APPDATA%\org.limocad.desktop\fit-trials`. A configured app directory takes precedence. It records dimensions, the CAD revision, settings, outcomes and a suggested check. Save before changing the setup, reading or model. Nothing is written to the part.

## Check a joint before saving

In Solid, choose **Joint** or open **Assembly → ASSEMBLY → Structure** and choose a pencil under Joints. The form takes the tree's place. Its **Help** opens the illustrated hinge guide. Close it to return to the same joint and scroll position. **Check gap** measures the nearest surfaces of the two connector solids in the proposed pose. This works with Annie disabled. It does not save a joint, inspect every component or evaluate the entire path.

* Pick two visible instances in the same subassembly. Use a flat or cylindrical face or a circular edge. Choose which component stays fixed. For an incorrect pick, activate its A or B card and pick again. **Clear selection** clears both.
* Choose Slider for travel or Revolute for a hinge. Use **Offsets** when present, or scroll with the arrows or wheel. Change one value, predict the direction, then choose **Check gap**. A change discards the previous reading. Check the message at the top when Save is disabled. Repair an invalid number or range before trying again.
* A gap uses millimeters. An overlap uses cubic millimeters. Zero gap with no measurable overlap is different from either one. A joint can solve even when the two solids overlap. **Save joint** commits a draft. **Cancel** restores the previous position. Check intervening poses separately or use a motion study.
* On copies of [Travel390](../../examples/annie/motion/Travel390.limo) and [Carriage](../../examples/annie/motion/Carriage.limo), try −0.50 mm. Expect 40 mm³ of overlap and 0.50 mm of clearance respectively. Carriage also accepts −1.25 mm with overlap, but rejects −2 mm against its lower limit. Try −0.50, cancel, then reopen. Check again before saving on a copy.

**Try three positions.** In the Joint editor, turn on **Limit motion** for Revolute or Slider and set two different limits. **Try min**, **Halfway** and **Try max** fill in the offset. They leave the limits alone. Each position needs a fresh **Check gap**. If the offset is outside the range, try one stop to recover. If the buttons are dim, correct the minimum and maximum. Open [Gate](../../examples/annie/motion/Gate.limo) through **Help → Annie’s workshop → D1e**. With the pencil by Gate, check 0°, 90° and 45°. Both endpoints pass. At the middle the arm intersects the post. Cancel. For [Reach](../../examples/annie/motion/Reach.limo), try a 3.40 mm requirement at 45° and 40°. Inspect → Swept study samples a saved drive. Neither the three shortcuts nor a sweep establish continuous clearance.

**Scope.** The two createJoint entries in the demonstration inventory share one illustrated guide. Editing, checking and recovering inside the dynamic form are additional routes. A committed assembly interference report and a sampled sweep answer different questions. The draft gap is a local native action. A script reading only the saved assembly cannot infer it.

## Return to a motion key

Open **Assembly → Motion** on a study. If two time entries coincide, choose the book in the Assembly header. Compare the two positions and select **Stuck?**. An edit button returns to each visible time field without applying the draft. For a pause, keep the same position at two distinct times. For a turn, choose when to reverse. Close the guide to return to its opener. Check the study again after applying a change.

## Try two ways of measuring the same step

Imagine an inspector who pushes the left end of a part against a stop. One shoulder is 10 mm from the stop. The far edge is 30 mm from it. If the shoulder moves right by 2 mm, should the far dimension change?

1. Choose **Drawings → Baseline dimension**. Identify the one face that touches the stop.
2. Choose **Show me**. The orange marks show where to pick. Follow both arrows back to the same end.
3. Choose **Check result**. The two readings are 10 mm and 30 mm. A 20 mm reading would describe the space between the two features.
4. Choose **Try a change**. Make a prediction before you choose **Compare**. Use **Stuck?** to see what to inspect. **Resume** brings you back to the step you left, including the diagram.
5. Use **Back to results** and **Clear**. Find **Chain dimension**. With a 12 mm first distance and a fixed 30 mm far edge, the second link is now 18 mm. Pick the convention that lets the inspector check the important dimension directly.

[Check the result](../qualification/annie/help/check.png) · [Compare at 150% in the light theme](../qualification/annie/help/compare-light.png)

## Take the same approach to a part

Filter to **Solid** and search for **Chamfer**. Turn the example in the card. Choose **Instructions** for the picks, a recovery step and a question to try on another design. Would you choose this bevel or a fillet for a flat lead-in? Look at the section and identify the straight or curved face.

To test an edit, work on a copy. For example, start with the spacer in **Revolve**. With a 10 mm bore and a 20 mm outside diameter, the radial wall is 5 mm. Doubling only the bore leaves no wall at all. To keep a 5 mm wall around a 20 mm bore, what outside diameter would you need? Check both sides of the bore in section. Each wall adds 5 mm, giving 30 mm.

In the workbench, pause on a supported tool or give it keyboard focus. The book entry opens the matching example. Choose the book instead of activating the tool. If a dialog has focus, finish or cancel the dialog first. You can always return to the finder from Help.

## When two sizes look the same

At **Try a change**, decide which slot has room before choosing **Compare**. The two practice buttons take you to different places.

- [**Practice A2c**](../qualification/annie/workshop/workbook-opening.png) opens the workbook sheet **Both say six**. Point to the reading you would need before trusting a fit. [**Back to guide**](../qualification/annie/workshop/workbook-return.png) restores the question without showing the answer.
- [**Practice copy**](../qualification/annie/workshop/workbook-and-model.png) opens a list of editable parts. Choose **OpeningA** to try measuring a round hole in a separate tab. Check the name in Browser before changing a dimension.

In **Find a tool**, search for `secondary units` and choose **Measure precision and units**. Choose **Open a practice copy** to try `print-fit.limo` in its own tab. This works even after you reach **Try a change**. The new tab keeps your place in the guide. Choose **Save As** to keep your experiment. Switch back to the original tab to resume your design.

Both scales mark the same endpoints. Only the lower scale gets finer divisions. The guide gives an example result. For your part, read **Diameter** in Measure. A 6.300 mm opening leaves room for a 6 mm pin. A 5.800 mm opening does not. Both can display 6 mm at zero places. Try a change and predict which slot has clearance before choosing **Compare**.

Choose **Enlarge** to inspect the slot edges before committing to a side. **Back to guide** returns to the same question. Explain where the clearance goes if the tab moves against one wall. Then choose **Compare** and enlarge the second picture. Which edges overlap? Check a round opening in `OpeningA.limo` or `OpeningB.limo` and decide again.

Search for `radius diameter` to compare a path from the centre, a path across the hole and a path around its edge. For corners, search for `XYZ delta`. Try reversing the order of the picks in your design. In a fixed frame each nonzero delta changes sign while the straight distance stays positive.

In **Help → Annie’s workshop → A2c · Both say six**, choose **Save 3D kit**. Try [Opening A](../../examples/annie/rounding/OpeningA.limo) and [Opening B](../../examples/annie/rounding/OpeningB.limo) with the [pin](../../examples/annie/print/FitPin.limo). Open copies, set Precision to zero and measure the circular edges. Which opening would you try first? For a hint, turn Annie on before measuring and use **Ask here → Last measure → Explain the digits** after closing Measure. To test the decision, edit Hole1 on a copy and remeasure. [Partner exercise and answers](../../assets/annie/learning/tutor/look.md#a2c)

[Compare the 6.300 mm example with a 5.800 mm reading](../qualification/standalone-help/live-example.png) · [Check the two slots at 175%](../qualification/standalone-help/slot-clearance.png)

## Measure the edge of a real opening

Open a copy of [the fitting sample](../../examples/annie/print-fit.limo), switch to **Top**, and open **Measure**. Choose the circular rim, then check that the selection says **Edge**. A face gives a different set of properties. **Clear** lets you pick again.

- For a pin that must go through the opening, use **Diameter**. The 6.300 mm opening around a centered 6 mm pin leaves 0.300 mm across, or 0.150 mm per side.
- **Radius** is 3.150 mm from the center to the rim. **Length** follows the rim once around. Its 19.792 mm reading is the circumference. Which of those three would you need for a strip around the rim?
- Change **Precision** to control rounding or **Secondary units** for a second reading. Neither changes the hole. For two points, compare the straight distance with **XYZ delta** in the selected frame. Use the arrows to reach more readings. Click a value to copy it.
- To see both spans on the part, open **Annie’s workshop → C1 → Open CAD job** in a new design. At the inspection prompt choose **Show me**, then switch between **Trace radius** and **Trace diameter**. A trace is a demonstration. Close Measure and make your own reading to continue. The physical fit still needs a printed check.

The isolated Windows tests `standard_help_measure` and `annie_large_measure` exercise the same rim pick at 100%, 150% and 175% and a separate guided edit at 150%. They check dimensions and clearing results. They leave the system clipboard alone.

### Check the tightest and loosest pair

On a copy of [SlimPlate](../../examples/annie/mass/SlimPlate.limo), use **Top → Measure** and pick one inner circular rim. Choose **Pin gap**. The measured hole is 6.3 mm across and goes through 7.8 mm of plate. If you pick the outside rim of [a post](../../examples/annie/print/FitPin.limo), go **Back** and choose **Clear**. A radius alone cannot establish an opening.

Enter the pin diameter and symmetric tolerances in millimeters. Each ± applies to the whole diameter. Zero holds that size fixed for this calculation. Try **6**, **0.12** and **0.08**. Will every pair have between 0.20 and 0.40 mm total clearance? Choose **Check gaps**.

- The nominal gap is 0.30 mm. The tightest pair gives 6.18 − 6.08 = 0.10 mm. The loosest gives 6.42 − 5.92 = 0.50 mm. Each leaves room, but either can miss the order.
- Changing a field hides the earlier answer. Set the hole tolerance to 0.24. A negative result indicates overlap. Try 0.04 on the hole and 0.05 on the pin. **Back** returns to the reading. The checks leave the design alone.
- Turn Annie on and ask **Would a 6 mm pin fit?** on a selected inner rim. **Try tolerances** carries the pin size into Measure. Look at [the capped guide](../../examples/annie/guide-ends/GuideB.limo) from **Bottom**. Even an 8 mm pin with room across can reach the floor about 8 mm inside.

The calculation assumes round, aligned parts and the stated size limits. The limits are examples for a design review. Measure a real set before promising performance. [Try a different order with a partner](../../assets/annie/learning/tutor/fit.md#when-the-numbers-drift).

### Check a gap rule

Search **mix the parts** or **gap rule**. After **Check gaps** on a single opening, choose **Gap rule**. Enter the least and most acceptable clearance **across the diameter** in millimeters. Both limits count. The trial uses the same hole and the same two tolerances. **Compare** shows the starting range above the trial range. **Pin gap** returns to the measured pair. The proposed pin never changes a sketch or a saved observation.

On a 6.30 mm opening with a 6 mm pin and ±0.10 on each diameter, try 0.20 through 0.40. Increasing the trial pin to 6.10 changes the gap range from 0.10–0.50 to 0–0.40. Lowering it to 5.90 gives 0.20–0.60. Both ranges are too wide. Return to **Pin gap**. With ±0.05 on each diameter, 6.10 is still too tight. A 6 mm pin now meets both limits exactly. This checks sizes only. A blind hole may still be too shallow.

**Hold the pin and try a different opening.** After **Compare**, choose **Size hole**. The trial pin and its variation stay fixed. The CAD row uses the selected opening with the original hole tolerance. The Trial row uses the two fields on this page. Compare both with the same total gap limits. To see why a diameter change can fail, open [Inlet](../../examples/annie/rounding/Inlet.limo), measure the 7.35 mm inside rim and try a 7 mm pin with hole ±0.20 and pin ±0.10 mm. Set Least to 0.10 and Most to 0.60. **Try hole** at 7.40 mm. The tight gap reaches 0.10, but the loose gap grows to 0.70. Try 7.35 with ±0.15 instead. Check whether your process can hold that variation before accepting it. **Back** returns to the pin comparison. **History** traces the measured solid. No trial changes it.

**Recheck the rebuilt solid.** Try the second order on an Inlet copy. Use a 7 mm pin, both tolerances at ±0.10 mm and total gaps of 0.20 to 0.70 mm. In **Size hole** try Ø7.45 mm. Choose **History**. The plan appears alongside the actual feature setting. Check which step made the opening before **Edit**. Try 7.55 for Diameter and choose **Try rebuild**. The rebuilt gap can reach 0.75 mm. Choose **Hide trial** and retry at 7.45. The range is now 0.25 to 0.65 mm. Compare **Original solid** with **Trial solid**. Cancel to keep the original, or apply on your disposable copy and remeasure.

The rebuild checks one straight opening in the completed solid. It uses the proposed tolerances for **both** versions to isolate the effect of the design edit. A tolerance in this exercise is an assumption. Applying a hole diameter does not change your printer or add a tolerance to a drawing. If the wall can’t be followed, check a new rim in Measure.

### Ask about this measurement

Use the book beside the arrow on **Measure**. Start with no picks for precision and units. Pick one round edge for rim Help, two round edges for two pins or two corners for distance along an axis. Inside **Pin gap**, the book follows **Gap rule**, **Depth**, **Swaps** and **Real parts**. A round edge can belong to a post. The article explains what to check, and the tool checks the geometry.

### Will the pin reach the mark?

In **Gap rule** choose **Depth**. You can try a depth before entering the two limits. Enter how far the tip must travel from the opening. **Try** shows a side view. The vertical line is your goal. The walls, pin thickness and colours are schematic. The lengths use one scale. **Reset** brings the pin back. Return to **Gap rule** to change the trial diameter.

Try 9 mm on [GuideB](../../examples/annie/guide-ends/GuideB.limo) and [GuideC](../../examples/annie/guide-ends/GuideC.limo) from **Bottom**. In each, measure the inside rim and try an 8 mm pin in the 8.30 mm opening. GuideB has a floor at 8.0001 mm. The tip stops 0.9999 mm short. The second projects 1 mm beyond the exit. Check the space outside the guide before counting on that projection. The section checks an ideal straight, aligned pin and one passage. Other bodies, real deformation and a shoulder on the pin can change the answer.

Try 8 mm in GuideB. A line in the picture may cover the remaining 0.0001 mm. Try 8.0001 mm and compare the words. With Annie enabled and Measure on the right, choose **Ask here** after **Try**. **The tip** compares the insertion and the far end. **Across** checks diameter limits. **What should I try?** offers another check. Changing the insertion, going back or choosing Reset retires the answer. No new score or model edit results.

After **Try**, open the book. Look for **Your section**. Read from the entry on the left and subtract the measured length from the requested insertion. A positive difference at a floor is travel you cannot get. At an exit it is length outside. Check the width first. **Try a change** switches to a separate pair of guides. **Close** returns to your readings. Opening the guide through **Find a tool** gives the worked example.

After **Try**, choose **History**. Compare the measured floor or exit and goal with each saved setting. A cut starting at a coordinate and a depth measured from a rim use different starting points. The first step shown is the last active writer of this body. A later feature could have left the measured rim untouched. Follow **Needs** to inspect the inputs. **Depth** returns to the same result. On a copy of GuideB, follow Hole1 to Extrude1 and choose **Edit**. Change 10.5 to 8 mm. Apply, pick the inside rim again and repeat the 9 mm insertion. The exit should now be at 8 mm. Recheck the hole diameter. Undo on the copy to recover the original floor.

### Will two pins fit at once?

Use **Help → Find a tool** and search for **lid jam** or **two pins**. The illustration shows the two pin centres closer together than the centres of the holes. To check your own work, start with two straight circular through holes in one flat face. Assume two equal rigid pins, parallel to the hole axes. Their centre line can move sideways as a unit and stays parallel to the line between the holes.

1. Open a copy of [LidA](../../examples/annie/two-pins/LidA.limo). Choose **Top**. Temporarily hide Body2 and Body3 so you can pick the lid. Visibility changes can mark a file modified.
2. Choose **Measure**. Pick one inner edge away from its centre. If the panel hides the second opening, click the arrow in its title to move it, then pick the other inner edge. **Minimum distance** measures between rims. Use **Center distance** to compare the spacing.
3. Choose **Two pins**. Enter **6** for the common diameter, **24** for the distance between pin centres and **0.04** for the minimum gap you need at each wall. All three inputs are in millimetres. Make a prediction before choosing **Check pair**.
4. The pink outlines are trial pins. For the same pitch, compare **Fix first** with **Share**. On LidD, fixing pin 1 at the first centre forces pin 2 into the wall by 0.05 mm. Sharing shifts both pins 0.10 mm toward the second opening and leaves 0.05 mm at the tightest point. This changes only the preview.
5. Try changing just the spacing. **Back** keeps the measurements. Click a selected edge again to release it. To start over choose **Clear**. Restore both pins after closing Measure and check the actual pose in **Assembly → Inspect**.

Inspect labels occurrences **O** and bodies **B**. Set Clearance to **0.04 mm** and choose **Check current**. LidD should show two clear gaps of 0.050 mm. At **0.05 mm** both are flagged. The warning includes equality within kernel tolerance. A flag may mean a small gap, touching, or an overlap. Only the last has an overlap volume. Inspect can skip distant pairs. Check visibility if you expected a missing body.

With Annie enabled before measuring, close Measure and choose **Ask here → Last measure → Try both pins**. You can also ask “Will both pins fit?” Annie reopens the rims in the order you picked them and checks the geometry again. Supply your own pin sizes. An edit or another document requires a new measurement.

**Best side gap** is the largest possible minimum gap at the two holes. A negative value means unavoidable overlap with these dimensions. Zero means contact at best. A positive result can still miss your requirement. The calculation allows the two pins to shift together and ignores other bodies, tilt, tolerances and deformation. A fixed first pin removes that freedom. Check slots and blind holes separately.

## Fix a number or calculation

Search for **invalid expression** or **Try rebuild disabled** in **Find a tool**. In a history editor with a marked numeric input, try **?** while the field is still incomplete. The guide’s number line shows the shift from the old value. **Stuck? → Resume** returns to the step. Close the guide to continue typing.

On a disposable copy of [Seated](../../examples/annie/cupboard/Seated.limo), open **MoveCopy1**. In **Translation Y** leave `-10 +` unfinished. Both **Try rebuild** and **OK** should stay dim. Point to where a positive step will go. Complete the field with `(-10 + 1) mm`. This length field takes one unit at the end of the calculation. Choose **Try rebuild** before Enter. With the strip starting at 30, the result is 21. It just touches the edge. **Hide trial** and try `(-10 + 0.5) mm`. The result is 20.5. Half a millimetre rests on the ledge across 25 mm, giving 12.5 mm².

**Cancel** keeps the previous move. If you instead accept a Move/Copy value, reopening gives a distance. A calculation in this field won’t keep two sketch dimensions linked. For a lasting relationship use **Follow a dimension formula**. A valid expression can still produce an unwanted clash.

## Check contact after a move

Leave Annie off. In **Help → Find a tool**, search for **zero gap** or **contact area**. Choose **Solid · Check contact after a move**. The guide is illustrated. For a live check get [Seated](../../examples/annie/cupboard/Seated.limo) and [ShortRail](../../examples/annie/cupboard/ShortRail.limo) from **Help → Annie’s workshop → B2b → Save shelves**. Open a copy. Both designs have a 3 mm deep strip and a last step called **MoveCopy1**.

1. Use **Right view**. In **Design History** use **Later features** until you see **MoveCopy1**. Double-click the step. The rolled-back input shows the strip starting at Y 30. Its translation is relative to that start.
2. Type a **Translation Y** value. Choose **Try rebuild** before pressing Enter. Read **Between solids** first. An overlap is a clash even if the edit rebuilds. Zero gap says the parts meet. The horizontal area tells you how much of the flat faces meets.
3. For a single patch choose **Trial solid**, then **Top**. Follow the orange rectangle through the part. **Original solid** returns to the previous shape without the trial outline. **Hide trial** restores editing. **Cancel** leaves the move unchanged. The editor’s **?** opens the same guide. **Stuck? → Resume** returns to your place.

| Y translation | Seated | ShortRail |
| --- | --- | --- |
| −9 mm | Edge touch, 0 mm² horizontal | 18 mm², Y 21–22 |
| −9.5 mm | Half a millimetre of depth across 25 mm | 27 mm², Y 20.5–22 |
| −10 mm | 25 mm², Y 20–21 | 36 mm², Y 20–22 |
| −11 mm | Overlap. Hide trial and move back. | Overlap with the upper step. |

A missing reading means the area is unknown. This comparison requires two bodies at their source placements, a verified gap and opposing horizontal rectangles bounded by axis-aligned planes. Several regions can contribute to the total. Only a single positive rectangle gets a trial outline. For other geometry, inspect a section through the joint. Contact area alone cannot establish strength or stability. A push near an unsupported end can change the decision even when the area stays fixed.

## Follow an edit without accepting it

With Annie off, open a copy of **Sample 4** in workshop B2b. Edit **Box stock** and try 31 mm on the front. Choose **Try size** and then **?**. The two bars for each axis show the starting span above and the trial below on one scale. The side follows 50 − 31. A 19 mm depth clears a 26 mm door but leaves a 22 mm book overhanging by 3 mm. Close Help to keep editing. Check the solid separately after finishing the sketch.

Try entering 25 on the original side, in place of its formula. Matching spans can hide a lost dependency. Before committing, compare **Try size** and **?**. Close Help, press Esc and try 29 on the front. If the side follows to 21 mm, the formula survived. Try a reference to the input itself to see a rejected edit. The guide uses the current dimension text and document revision. Without a current result it returns to its illustrated example.

After checking a proposed diameter in **Size hole**, choose **History** and edit the matching hole. On a single plain hole **Use … from Measure** fills the diameter in millimetres. Choose **Try rebuild** to check the finished passage. **Hide trial** lets you revise the setting. **OK** commits it and **Cancel** keeps your previous part.

**Four edits, four different problems.** On the front of Sample 4 try `50 - d2`, `foo+1`, `60 / 0` and `(30+` one at a time. Use **Try size**, leave the original sketch in place and close the answer before changing the field. The first rule loops through the side. The second uses an unknown name. The third divides by zero. The fourth is incomplete. Try `60 / 2`. The 30 × 20 mm sketch solves, but a 22 mm book still overhangs. Try 26 and check the 26 × 24 × 10 mm solid. The live guide and optional **Ask here** read the latest trial.

## What the examples do

| Examples | What to look for |
| --- | --- |
| 58 Sketch and Solid model previews | Turn the prepared geometry and inspect the operation steps. The executable recipes and the 236 existing frames are separate from the user's active design. |
| 8 Sketch illustrations | Start a block, distinguish a driver from a reading and follow a formula from one edge to another. |
| 37 Solid illustrations | Follow a through cut. Compare point, center and rim. Check thickness, cam lift, display precision, axes, paired holes, pin limits, depth, swaps and print trials. |
| 44 Drawings illustrations | Pick a reference, place the annotation, check its meaning, or review a sheet and its output. |
| 18 CAM illustrations | Distinguish a boundary from a cleared pocket, a [plunge](../CAM_PLUNGE.md) from a finishing pass, and stock simulation from NC review. No machine instructions are generated by a guide. |
| 6 Assembly illustrations | Compare a joint with a move, a motion study with a pose, and interference with surface contact. |
| 36 Everyday illustrations | Work with files, navigation, settings, Browser and History, exports, print preparation, scripts and the workshop. |

Illustrated guides show a starting state, an action and a result to inspect. Some use a prepared example. Others can read the current part, selection or trial and show its measurements. Check the caption before applying the advice. **Check result** explains what to verify. Reading the guide leaves the model unchanged. Use the [Annie course](annie-learning.md) for guided practice with model checks.

The new guidance is in English. Existing localized model instructions remain available. There is no cloud dependency for the finder, instructions, diagrams or model playback.

## Coverage and reproducibility

- [The control inventory](../../interface/demonstrations.json) maps 138 distinct workspace and control combinations to 125 records. The ribbon inventory assigns Measure one model and seven illustrated records. The workflow directory also includes contextual articles within the tool. For example, selecting a disk opens routes to Cam lift, Foot and Bore that share the original Measure command. Two drawing shortcuts share their menu lessons, leaving 65 distinct illustrations among the 67 illustrated records. Another 84 illustrated guides cover workflows and context. The shared catalog supplies 149 illustrated guides and 58 model instruction views. Entering a guide does not establish that the associated control works in every state.
- Disabled catalog commands (18) are excluded. The inventory tracks 13 areas where dynamic controls still need independent reconciliation. Coverage of an entry in the finder does not establish that every menu, dialog or dynamically created widget offers a book shortcut. Guides describing a feature do not enable that feature.
- [Shared content](../../crates/help/src/guides.rs) serves the local Help index and MCP. [Drawing](../../crates/help/src/drawing-guides.json) and [workflow](../../crates/help/src/workflow-guides.json) pages keep goals, steps, recovery and comparison answers separate from [native rendering](../../desktop/src/session_bridge/native_interface/controller/files/scripts/preview/diagrams.rs). The 58 model examples use the corresponding [knowledge pages](../../knowledge/concepts) for the additional English material.
- The Help tests check the enabled and unavailable sets against the catalog. Desktop tests render each illustration at three stages and check that successive layers change visible pixels. The search test looks up every title in its own group.
- [Windows acceptance tests](../../desktop/tests/annie_stage.rs) require a build with native computer control and an interactive desktop. Run the ignored tests serially with the filter `standard_help_`. The tests open separate copies of [the axle sample](../../examples/annie/axle.limo) in private settings and session directories. One covers search, no results, filters, recovery, comparison, a 3D preview and closing. A second checks the light theme at 150% and pages forward and back. The catalog test walks every page and enters each guide. Each checks the active model, the original and practice file bytes, and that Annie stays disabled.
- Run `annie_shelf_sheet` separately to turn on Annie inside an isolated session. Start **Will the door close?** from the workshop and check the [prediction](../qualification/annie/help/predict.png). The two choices carry equal weight. The [verified result](../qualification/annie/help/shelf-result.png) follows an edit and a new question in a separate design.
- The captures linked above are from the 13 December 2026 Windows preview (SHA-256 `09b0bdb7e912b850f066cb4b669bb0d18cc701dc4a1ca9add5aee32be285fb86`). Compare with the [earlier finder](../qualification/annie/help/finder.png) and [earlier comparison](../qualification/annie/help/compare.png). The [draft PR](https://github.com/limo-cad/Limo-CAD/pull/563) records installed-build results separately.

## Make the controls bigger without changing the part

On a copy of [the fitting sample](../../examples/annie/print-fit.limo), choose **File** (the upper-left logo) → **Settings**. Choose a theme you can read easily. If the interface size is below the visible area, use the down arrow at the bottom of Settings. Try **175%**. Read **Document units** near the end. The part still uses millimeters.

Close Settings. Choose **Top → Fit → Measure** and pick the circular rim. Its diameter should be **6.300 mm** at three decimal places. A radius of 3.150 mm describes the same edge. If you see a face area, clear the pick and try the edge. Changing interface size, fitting the camera and choosing secondary units in Measure all leave the diameter alone. Editing Hole1 can change it.

To return, open File again. On short displays the list continues at the top of a second column. Settings is just above Exit. With focus on a menu command, **End** then **Up** highlights Settings. Check the highlight before pressing Enter. Restore your earlier size and theme. The Windows case `standard_help_settings` uses a private preferences file and checks all 19 menu rows, including disabled commands, at 100%, 150% and 175%.

## Recover a familiar view

Open a copy of [the fitting sample](../../examples/annie/print-fit.limo). Choose **Top** and **Fit**. Drag in the canvas with the middle button to pan. Hold Shift while dragging with that button to orbit. If the view is hard to read, release the button and try **Front**, then **Top → Fit**. The circular rim should face you again. Hover over it in Measure, then pick it and check the 6.300 mm diameter. The Windows case `standard_help_navigation` checks the navigation responses and the original design at 150% with Annie off.

## What disappears in Top view?

Open the book on the orientation dial, or use **Find a tool → Orbit, pan, zoom and fit**. The three bars use imaginary 10 mm sticks placed along the global axes. My view projects them onto a flat drawing at your camera angle. **Try Top** and **Try Front** change only the chart. **My view** returns to the current projection. In Top, X and Y measure 10 mm and Z vanishes. In Front, Y vanishes. Isometric shortens all three equally to about 8.16 mm. The three sticks are a reference when there is no suitable measurement.

With **Measure** open, pick one full circular rim. Choose **Orbit, pan, zoom and fit** on the orientation dial. Compare Diameter with Narrow, the short axis of the same circle projected onto a flat page. Try Top and Front. The book leaves the camera and picks alone. A full-size rim viewed edge on can appear to have zero width. Use **My view** after turning the real model to see the effect of the camera direction. This comparison is a parallel projection, independent of perspective and zoom.

With two separated picks, the same book follows the endpoints of one shortest line returned by Measure. Minimum is the true distance. On page measures that segment in the chosen projection. Two ends can appear to coincide. They can still have a gap in depth. For circular edges this line is independent of centre spacing. Clear the picks or close Measure to return to the example sticks.

## Which hole travels farther?

Use **Find a tool → Measure travel around a pivot** for an illustration. With Annie off, open a copy of [BellCrank](../../examples/annie/frames/BellCrank.limo). The model has three through holes. In Top, call the elbow P, the right end A and the upper end B.

1. In **Measure → Pick → Circular rims**, take P first. Click the straight bottom edge. The first rim should stay selected. Try B at its rightmost point. With **Edges**, a narrow seam seen end on can give a minimum alone. Circular rims excludes it. Read 12.500 mm between centers and 9.500 mm between the nearest edges.
2. Click B again to release it. Move Measure left by its heading and pick A. Expect a 25 mm center distance. Choose **Turn** and pick B as the third mark. The pivot is 1, A is 2 and B is 3. A repeated rim cannot replace the third mark.
3. Choose a flag position before pressing **90°**. Both marks turn through the same angle. The arcs measure 39.270 and 19.635 mm. The straight chords are shorter. **Reverse** changes the stops but preserves these lengths. This preview leaves the part in place and assumes nothing blocks the arm.
4. Choose **Pivot** to hold A. Now B is farther away than P. Keep advancing by **+30°** to 360°. The chords return to zero. The paths remain 157.080 and 175.620 mm. **Back** returns to the original pair. A manual camera change takes precedence.
5. In **History**, choose a pick number. **Rim match** looks for one active hole at that axis and diameter. **Last on body** can be a different operation. Choose **Measure** to return. Swapping the pivot changes the radius used in the comparison. Picking the holes in another order changes their numbers.
6. Optionally enable Annie and move Turn right. Open **Ask here** to compare the paths or ask what might collide. Changing the pivot retires the answer. No result here proves joint clearance or earns independent practice credit.

On [Link25](../../examples/annie/frames/Link25.limo), swap the fixed hole and repeat the same angle. There is only one moving center. Its radius stays 25 mm whichever hole is fixed. Where would a third hole go to double that travel?

## Can I meet the travel target without drilling another hole?

Open **Find a tool → Check an arc travel target**. Try a copy of [BellCrank](../../examples/annie/frames/BellCrank.limo) with Annie off. In Top, choose **Measure → Circular rims**. Pick the elbow, then the upper hole. Move the panel left, choose **Turn**, pick the right end, then choose **90° → Target**.

1. Enter 15 and 16 mm for the limits. Choose **Check**. The flag at hole 2 travels about 19.635 mm. Why would a wider hole leave that reading alone?
2. **If 90° is fixed**, move the center closer. **History 2** should find Hole3 in this pick order. The suggested radius of about 9.87 mm is measured from the axle. The editor measures U and V from the plane zero. Try a 10 mm radius on [ShortFlag](../../examples/annie/frames/ShortFlag.limo). The 15.708 mm arc works even though the straight chord measures only 14.142 mm.
3. **If the holes must stay**, try **Try 71°**. Look at both paths. Hole 2 now travels about 15.490 mm. Choose **Hole 2 ↔** and check the right end against its own requirement of 39 to 40 mm. It only travels about 30.980 mm. **Restore 90°** brings the right end back into range. **Back** keeps the displayed turn. No features or joint limits change.
4. For a close call, return to the upper flag at 90°. Check a minimum of 19.635 mm and a maximum of 20 mm. The three-place reading looks equal to the minimum. The unrounded arc falls short by about 0.000046 mm. This is a calculation on the model. It gives no assurance about manufacturing accuracy or collisions.

**Try a position without changing the design.** On the original 15–16 mm check, choose **Try radius**. The outlined circle marks a proposed replacement for the moving hole on the same line from the pivot. The part underneath still has the original hole. The two circles in the panel put the closest picked hole on the left and the trial hole on the right. They share a scale. The short line between their rims shows either the gap or the overlap. The proposed radius is rounded to 0.01 mm before checking the arc. At 9.87 mm the center travels about 15.504 mm. **Gap to #1** is the material between the proposed opening and the closest other picked rim. It excludes the old position, unpicked holes and the outside of the part. Try 3 to 4 mm instead. The 2.23 mm proposal meets the arc limits and overlaps the pivot by 0.77 mm. Reject it. **Original holes** removes the overlay. Change a limit or the moving hole to start again. **History** always refers to the real feature.

**Choose a travel design.** With the upper flag still outside the 15–16 mm range at 90°, turn Annie on and choose **Ask here → Plan arms → Build both**. Close Measure and open **Ideas**. Save **Keep the turn** and **Keep the spacing** separately. With Annie off, use **Help → Annie’s workshop → By question → Which rule can change? → A2n**. The sheet includes copies of [KeepTurn](../../examples/annie/frames/KeepTurn.limo) and [KeepSpacing](../../examples/annie/frames/KeepSpacing.limo). Their 1 mm bores are a design proposal. A 3 mm pin will fail the size check. These are new lever studies. The first puts a hole 9.87 mm from the pivot. The second uses a 12.5 mm arm, a proposed 71° turn and an extra hole for a drive pin. The stop itself is up to the designer. Recheck both right-hand centers in Measure. A hole can follow the right arc and still miss the original mounting pin. Check the other arm before choosing.

**Check travel on the new part.** Open either new Idea and choose **Check travel**. Measure picks the upper-face rims on the new solid and checks the right-hand hole against the original limits at the proposed angle. In **Keep the spacing**, choose **Both jobs**. The flag keeps its own limits. The drive starts with the same numbers. Check the drive, then try 7 and 8 mm. The drive’s 7.745 mm and the flag’s 15.490 mm both work at 71°. What if the drive needs 8.1 to 9 mm? No common angle works. Try 7.9 to 8 mm instead. A 73° turn gets both into range. Restore takes both back to 71°. Swap holes to review their individual limits. **One job** keeps just the displayed order.

With Annie off you can start from any three suitable rims. Turn past 0°. Enter the first job and check it. **Both jobs** appears when that center meets its limits at the original angle. Try other angles in Turn if needed. A shared turn might exist only between whole degrees. The angular check compares center paths up to one revolution.

The shortcut belongs to the unchanged draft in this session. After editing or reopening, use **Top → Measure → Circular rims**, pick the elbow then the right hole and choose **Turn**. Add the upper hole on the L. At 90° check the flag against 15 and 16 mm and try the suggested 71° stop. On the straight bar use the left pivot and the 90° turn. Close Measure to return to the draft.

**Keep the measured holes.** In **Plan arms** choose **Use rim sizes** before **Build both**. Measure supplies the diameters of the current pivot and moving hole in that order, even when you picked three. The new drive hole on the L has no measured mate. Annie proposes the pivot diameter for it. **Back to plan** restores the first suggestion. Changing the target dismisses the choice.

With the original 3 mm openings the bar has 6.87 mm between the rims. The L has 3.25 mm between the elbow and drive rims. Check both in Top. A gap between holes tells you nothing about the clearance around a pin. A 3 mm pin in a nominal 3 mm hole has zero nominal side clearance. If the rims touch, overlap or have at most 0.000001 mm between them, **Build both** is unavailable on this page. Reconsider the spacing or the drive hole before proceeding.

The option needs a missed target, a working whole-degree stop and two constructible layouts. The proposed spacing is rounded to hundredths of a millimeter and each travel is checked again against the original limits. Only spacings from 4 to 500 mm are offered. Changing the limits or mark dismisses the old plan.

**Try** only offers a whole degree from 1 to 360 whose calculated arc meets both limits. A fractional angle might work even when none is offered. Changing a limit retires the earlier advice. **Check** compares again. A passing arc needs separate checks for wall thickness, range of motion and clearance along the path.

## Does a through cut leave a floor?

On a copy of [GuideB](../../examples/annie/guide-ends/GuideB.limo), use Bottom view. Right-click Hole1 in Design History or focus the step and press Shift+F10. Choose **Trace dependencies**. Before choosing **Check rim**, follow the direction from the saved start. The guide is 10.5 mm thick. How much of it lies behind the start at Z 8?

**Check rim** looks for a single straight opening that agrees with the active hole on the finished solid. The far end has an 8.3 mm opening with a floor about 8 mm in. **Measure** highlights the matched edge. Try **Pin gap** for width and depth. A missing or ambiguous match is inconclusive. Close the trace and inspect a rim by hand or put a section through the center. This check cannot establish which operation made a surface.

To try a repair, keep the original file. Close Measure, trace Hole1 again and follow **Needs** to Extrude1. Edit the thickness to 8 mm. Check for an exit, then Undo. If the outside thickness has to stay 10.5 mm, where could you put the start instead? With Annie on, **Ask here** while the guided rim is in Measure distinguishes a width change from an exit. Clear the picks to try for yourself.

## Will a straight link reach?

On a copy of [StepStand](../../examples/annie/StepStand.limo), choose Top → Measure → Vertices. At the bottom of the image, pick the two inside corners across the gap. Plan shows their global XY span, 4 mm. Link turns to see both ends at once. It takes 5 mm between dots to span 4 mm and rise 3 mm. A 4 mm link would be short. A 5 mm link still needs a separate clearance check. A missed click keeps both picks. Click an unwanted corner again to drop it. Back restores the view. Turning the camera yourself ends the comparison.

Try the same picks on [Pier](../../examples/annie/Pier.limo) in Practice A2f. Both stands are 8 mm tall. Both pads on Pier reach that height, so the direct span is now 4 mm. Try both covers in B5i. Which would keep a shelf level?

The book beside Measure opens the link guide during either comparison. Practice A2f includes [paper links](../../assets/annie/learning/output/pdf/will-the-link-reach.pdf). Compare [PostEast](../../examples/annie/frames/PostEast.limo) and [PostWest](../../examples/annie/frames/PostWest.limo). In Top, pick the bottom inside corner on each upper face. The global steps are 12 and 16 mm in plan. The plans agree at 20 mm. Only West rises 15 mm, so it needs a 25 mm link. Changing XYZ delta to Selection 2 uses the rotated block’s axes for the signed components. The plan stays global.

With Annie on, close Measure and choose **Ask here → Last measure → See both points**. In PostEast, moving the second occurrence up by 15 mm invalidates the earlier result. Pick the points again. A saved copy at the new height now gives West’s answer.

## Try an early edit before committing it

With Annie off, double-click **Post** in Design History on a copy of [AlongPin](../../examples/annie/motion/AlongPin.limo). The rest of the arm can disappear while the editor shows inputs to that step. Change **Distance** from 8 to 2 mm. Click **Try rebuild**, or focus that button and press Enter. Enter in the field can apply the edit. The trial runs through the active marker on a copy. Steps beyond a paused marker are outside the check.

Choose **Original solid** and **Trial solid** to compare the finished models at the same camera angle. Picks pause in these views. **OK** is disabled in the original view. **Hide trial** returns to your pending inputs.

Read **Now → Trial**. Post runs from 0 to 2 instead of 0 to 8. The Arm row moves from 9–17 to 3–11 mm on Z. The arm is still 8 mm thick. Those are rounded limits from the display mesh. They do not establish attachment or clearance. Choose **Hide trial** to return to the pending field. The question mark opens the illustrated **Try rebuild before you apply** guide. **Close example** returns to the edit. Choose **Cancel** to abandon or **OK** to rebuild the actual design, then check the joint at the pose you need.

On a copy of [mount](../../examples/annie/mount.limo), double-click **Hole1** and try 6.8 mm for Diameter. The outside limits agree, but volume grows from about 13,928.761 to 14,182.099 mm³. On this single plate with one straight passage the solid check compares the bore with four side faces. The minimum grows from 3 to 4.6 mm. In each solid view the mark shows one shortest span. There can be ties. If the side matters, check that specific face in Measure. Try Position U = −21 instead on an untouched copy. Does unchanged volume prove an unchanged edge distance?

A 250 mm hole here would consume the entire body. Both trial and application refuse it. Check Diameter, enter a smaller value and retry without losing the old part. An absent volume or side reading means that comparison is unavailable. With Annie enabled, **Ask here → This edit** can discuss the current result. Changing an input invalidates the comparison.

**One click on a circle.** If Measure shows a vertex or a center instead of a diameter, choose **Use whole rim**. You can then pick a second edge to check the strip of material between them. With Annie enabled, close Measure and choose **Ask here → Last measure → See this point** to get the same snap back. If you edit the model or hide the part, pick again.

### A hole can lose its exit

Open copies of [Maple](../../examples/annie/guide-ends/Maple.limo) and [Cedar](../../examples/annie/guide-ends/Cedar.limo). Choose Top. Both plates are 10.5 mm thick with an 8.3 mm opening. Which can grow a millimeter on top and still let an axle pass?

1. Double-click Extrude1 in Design History. Set the distance to 11.5 mm. Choose **Try rebuild** before accepting. Look at the end of the opening. **Exit** means there is a way through. **Floor** means the passage stops inside.
2. Switch between **Original solid** and **Trial solid**. Use **?** for a side view of the two cuts. Close the guide to keep comparing. Maple gains a cap. Cedar stays open. Look at where each cut starts. A cut toward the new layer and a cut away from it have different results even with Through All.
3. Cancel to keep the original, or apply on the copies. In Section Analysis try XY with Probe Y at 10 mm. At Z = 5 both have a gap. At Z = 11 the Maple section is solid across 30 mm. Undo the edit. Try extending the bottom instead. Which result do you expect to reverse?

**Keep the thickness.** On the 11.5 mm Maple copy edit Hole1. Compare **Start of cut → Saved** at Z 10.5 with **Face** at Z 11.5. Leave the downward direction alone. Choose Face and try the rebuild. Check for **Floor → Exit**, center X 15, Y 10, and Ø8.3 mm. Save separately after applying. Increase Extrude1 again to 12.5 mm. The saved start is still at 11.5. Undo to recover the open guide. For a changing top, compare a cut from the fixed bottom instead.

The comparison needs a single recognizable straight bore and an unchanged diameter. A missing result is inconclusive. Inspect both faces and use sections for other shapes. An open bore alone cannot establish fit, strength or insertion under load.

## Which hole should I edit?

Open [Robin](../../examples/annie/print/Robin.limo) on a copy, or choose **Help → Annie’s workshop → B5f**. In **Top** choose **Measure** with **Pick → Edges**. Click the left rim. Its diameter is 6.8 mm. Check Center X at 16 mm. **History** keeps the measurement beside the saved setting. **Rim match** means one active hole on this body agrees with the measured size and axis. A saved setting alone cannot prove which operation left that edge.

Follow **Used by** from Hole1 to Hole2. They use the same solid. Each has its own diameter. Choose **Back** and then **Measure** to resume with the pick. Or try **Edit** on Hole1. Set Diameter to 8 mm and apply. Check both ends of the left opening and both ends of the right. If the wrong hole grew, undo, verify the original sizes and check which center you picked.

On [Wren](../../examples/annie/print/Wren.limo), the same job requires Hole2. A correct total area cannot tell you which hole grew. Try a further case where one sketch made both holes. **Last on body** starts at the last active change. Follow **Needs** to earlier steps. The match needs a traceable inside wall and one explicit position. A sketch, an ambiguous cut or an associative placement may leave no unique match. When a point was picked, try **Use whole rim**. Clear any second pick.

With Annie enabled, close Measure and ask **Which hole did I measure?** With an edge selected, ask **Which hole should I edit?** instead. Annie keeps this pick separate from the last report. **Trace dependencies** opens the matching step. A missing match calls for a fresh pick or a look at the sketch. Changing the revision retires the answer.

## Measure to Browser and Design History

**Look ahead before you move the marker.** On [LooseCover](../../examples/annie/LooseCover.limo) and [FixedCover](../../examples/annie/FixedCover.limo) use separate copies. Close Measure. Choose Previous feature to stop at 3/4. **Look ahead** opens the next operation and its inputs. Which change will give you a second body with its own eye? Follow **Needs**, choose **Back**, then **Advance** to move one step. Count the solids in Browser. LooseCover adds a separate spacer. FixedCover joins a lip to the plate. Close or Escape leaves the marker alone. On a narrow timeline, right-click the next step or use Shift+F10 → Trace dependencies.

**Two marks at the same place.** Search **point won't move** or **why is Remove disabled**. In B5k open Lime and Plum separately. Edit Index mark. Use **Edit → Project → References → Review 1**. The source is Bottom rail. The first direct constraint on Lime keeps point 1 on that edge. In Plum the midpoint rule holds it halfway between the ends. The count includes all direct constraints. Other dimensions or indirect constraints can still prevent a move. **View sketch** folds the list without applying a change. **Back to list** restores the pick. Cancel leaves the reference alone. If an earlier source is missing, inspect it before changing the constraint. A link with zero direct constraints can still close a profile, as in B5j.

**Test before changing a sketch.** With a straight link selected and a point as its first contact, choose **Try a slide**. Pick 25%, 50% or 75% of the way from the source line’s first end. The ring marks the current point, the dot the requested position. The solver tries the exact position on a copy with snapping disabled. A grid hint shows where a drag could land instead. View size and nearby points also affect a manual pick. Compare the current distances above the buttons with the target distances below them. “Already here” at 50% tells you nothing about the freedom to slide. Try 75% on Lime and Plum. Only Lime should reach (49, 0) mm. Check how many other points move. A successful result says nothing about collisions along a path or how a later solid rebuilds. **Back to list** restores the same link. **Cancel** leaves the sketch untouched.

**What else can hold a point?** In **B5k → Read steps → New problem**, open [Kite](../../examples/annie/Kite.limo). Edit Side stop. The contact uses On edge. Can it move up 10 mm while the bar stays level? Review the reference. A horizontal bar shares its Y coordinate with its fixed right end. A vertical bar would share X instead. This readout follows a single alignment to a fixed point. Additional rules may still restrict movement. Cancel keeps the link. If the far end may move, try **Fix/Unfix** on that point in a copy and pull the contact up the edge. Compare with [Flag](../../examples/annie/Flag.limo) after the attempt. Does the contact have to stay there now?

**Find the point holding a line.** Search **line won't move**. The question mark in Project opens this guide when the reviewed contact shares X or Y with a fixed point. Practice B5k starts at Kite. Follow the bar to the locked tip. If the far end is a real attachment that cannot move, the request conflicts with keeping the bar level. Ask which requirement can change. Fix/Unfix toggles only the picked geometry. Compare the **Fix/UnFix** circle demonstration, where picking the rim locks both size and position.

A refused point drag can now identify a conflicting midpoint, fixed point, origin, horizontal or vertical alignment with a fixed point, or a target off the referenced edge. The check uses the snapped destination against the restored sketch. The general refusal remains when none of those facts explains the target. A successful drag cannot establish that the part will move under load.

**A line came back but the tab did not.** Search **broken projection**. In B5j compare LinkedTab, LostEdge, NewEdge and FixedTab in separate tabs. LostEdge and NewEdge deliberately open with errors. Replacing the bottom line left a reference to the former curve. First error led to step 5, Tab outline. After reconnecting the input, the first failure moved to Extrude2. The old profile and its replacement both covered 96 mm². Explicitly selecting the replacement restored two bodies. Reopening the three later stages gave one, one and two bodies. The initial repair used local sketch and solid operations through MCP.

The same repair now works from **Find a tool → Repair a missing projected edge → Practice B5j**. Both deliberately broken copies have a warning on the button. In LostEdge follow **First error → Edit → Edit tools → Project → References**. Choose **Review 1**. Cancel and reopen References to check that it survived. On this exercise the missing link carries no constraints. Choose **Review 1 → Remove 1**, reopen Project and preview a line from Tile outline. The highlight belongs to the large plate. Try the line from Bottom rail instead. Its 12 mm preview runs from (40, 0) to (52, 0) in this sketch. Does it join the two ends under the tab? Confirm that one and finish the sketch. At the next failure choose **Edit → Clear**, then pick inside the tab and keep **Create Body**.

**Two bodies can still be wrong.** Try rebuild at 3 mm, then 4 mm. The plate and the tab can stand 10 mm apart in both cases. Read the new body's spans in part coordinates. The 12 × 8 mm top cannot settle the height question. Which faces could? Switch between Original solid and Trial solid before applying. In the trial, the question mark opens **Check a block before you apply**. Compare the same part from above and from the front. The second column asks about a hypothetical change and leaves the edit untouched. Try changing Y instead. Why does the better view change?

The spans use pairs of flat faces on a single added block with six faces parallel to the part planes. They do not establish the position, the condition of a different body or a physical fit. A guide shown outside a suitable trial uses its illustration. On the repaired copy, measure the tab height and the plate opening separately. The opening should still be 6.3 mm.

**First error** takes precedence when a step before the marker has failed. The trace shows a diagnostic excerpt. Follow **Needs** to inspect an earlier input before editing the first reported problem. After a repair check **Used by**, the final body count and the dimensions. A suppressed step stays skipped. A refused move can leave the marker where it was with no new failed step. Read the refusal before trying a different edit.

**Find a missing part with Annie off.** Open [OpeningB](../../examples/annie/rounding/OpeningB.limo) on a copy. Use the eye next to Body1, then fold Bodies. Search **hidden body** in Find a tool. Browser and visibility reads the eye, list and marker together. Close Help, expand Bodies and show Body1. Folding the list leaves the saved visibility alone. An eye change is saved with the file. Choose **Previous feature** once, then search **missing hole**. At 2/3 look for Hole1 after the marker. Choose **Next feature** and check for the 6.10 mm opening at 3/3. A failed or suppressed feature needs a different check. Use **Practice B5 → Read steps** to try the same diagnosis on a loose spacer and a joined lip.

These are read-only guides. The live view needs matching Browser, viewport and Design History revisions in Solid Modeling. Otherwise follow the illustration. Opening a practice part creates a separate tab. **Back to guide** returns from the worksheet to the current step.

Use a copy of [the coupon](../../examples/annie/print-fit.limo). Choose Top. Start with Annie off. Use a second copy for edits. Open Help → Find a tool for examples. A model preview has instructions and a separate scene. **Show me** inside an illustrated guide advances a diagram. For a measurement on your own geometry, return to your document.

| Start and entry | Smallest useful check | If the result surprises you |
| --- | --- | --- |
| Solid ribbon → Check → Measure, or the Measure button | Point at the top rim, away from the seam. The edge has a diameter of 6.300 mm. | An area means a face. Clear, then aim at the outline. Verify Radius is 3.150 mm. |
| Measure → Precision and Also show | Try zero places and inches. Raise precision to six. The same opening reads 6.300000 mm (0.248031 in). | Keep the pick. If the second unit vanished, choose one different from the document unit. Scroll to see remaining rows. |
| Pick → Bodies | Pick the top away from the hole. Size X is 30 mm. Snap point control is disabled. | Changing filter clears prior readings. Return to Vertices to target an individual corner. |
| Pick → Edges | [Latch](../../examples/annie/print/Latch.limo) in Top view. Move Measure left. Pick the circle, then the bottom edge of the same face for 4 mm. Clear and try the right for 2 mm. Hover Δ Y to isolate the component. | Ignore centers and seam snaps. A miss keeps the first edge. Clear to start again. The book beside Measure explains how to choose a side. |
| Geometry → Use whole rim | On Latch pick the point at the far left of the circle and then the bottom. Check for Vertex and 8 mm. Use whole rim keeps the bottom edge and reads 4 mm. From center gives 8 mm again but the start moves. At the right edge the point gives 10, center 6 and rim 2 mm. With Annie enabled, close Measure. Ask here → Last measure explains the two picks. See both picks reopens the same pair in the same order. From center and Use whole rim alternate without another click on the part. Roll back before Hole1 to retire the comparison. | A point and a complete circle answer different questions. The action needs a snap on an identifiable closed circle. For Area or a straight edge, Clear and choose Edges. No change to Hole1. |
| Pick → Vertices | Pick bottom left on the top face. Click well inside the face. [The first corner stays marked](../qualification/annie/help/kept-corner.png). Pick top left to finish the 20 mm span. | A miss keeps good picks. Clear a wrong first pick. Reverse the order in Global to see −20 mm on Y. Hiding XYZ leaves the distance. |
| Two occurrences → XYZ delta | [Try A2d](../../assets/annie/learning/tutor/look.md#a2d). In QuarterTurn, (+20, +15) becomes (+15, −20) in Selection 2. Both spans are 25 mm. | An axis belongs to the chosen part. If you reverse the picks, change the frame selector too to keep that part’s arrows. Check the opposite turn in TwoStops. |
| Browser → Bodies → Body1 → Measure | Verify Size X. Close Measure. [The original body remains selected](../qualification/annie/help/body-return.png). The approximate readout is from the display mesh. | Use the eye twice. Visibility changes while the history stays put. Check the active document before changing a feature. |
| Design History at 3/3 | Step back once with Previous feature. At 2/3 the circular rim is gone. Next feature restores the 3.15 mm radius. | If a body is visible but a hole is missing, check the history position. Return to the end and remeasure before cutting again. |
| Optional Annie → Ask here | Last measure → Explain the digits explains the report on this revision. A separate fit question needs a live inner rim. [Check the selected edge and pin allowance](../qualification/annie/help/compact-fit.png). | A report alone cannot establish a bore. Close the answer, pick the inner rim in the document and ask again. Stop voice or switch documents. A revision change retires the old reading. |

### A side instead of the other top

In [StepStand](../../examples/annie/StepStand.limo), pick Top → Measure → Faces. Click the left pad top. Switch to Front and click its front wall. A 90° angle and a zero minimum can both be right. The wall and top share an edge. Neither value tells you how high the next pad is.

Open the book beside Measure for the explanation, then close it. **Keep 1** keeps the first face even when you can no longer see it. **Keep 2** keeps only the second face and makes it the new first pick. Return to Top. Move Measure left if needed, then add the other pad top. Open the book again and compare Spacing with Minimum. Choose History to see both levels. Only one part and copy can supply this comparison.

**Plan** looks down the pad normal. **Profile** puts the rise upright and the higher end on the right. They use the nearest pair of points. Across and Rise describe that line, even if the part is turned. Hover Minimum to trace its full length. Choose Back before clicking a new view if you want the original camera. A manual orbit takes precedence.

**Which pull should change?** Choose History with both pad tops picked. On StepStand the left level matches step 4 and the right matches step 6. Reverse the picks and the shortcuts trade places. Follow Needs from each candidate to its sketch. A pull at the right level could be on the wrong side of the part. Choose Edit on a copy, predict which face moves, then measure again. A missing shortcut means the app could not pair two distinct levels with unique active pulls on this body from origin planes. You can still follow the saved dependencies.

**Which end floats?** Choose Profile → Try lip. A level 2 mm strip has a lip over the lower pad. The outline extends 4 mm onto each side. Its first lip depth comes from Minimum. On StepStand the left end lands while the right stays 2 mm high. Choose Match to try the actual rise. The outline checks two planes only. Verify the seats, the way in and any raised material between the pads. Back restores the view. The comparison leaves the part untouched.

**Optional with Annie.** Close Measure. Choose Ask here → Last measure → Try a cover. Try each reading or type “Would a 5 mm step work?” Choose See both faces → Profile → Try lip to try that proposal. The prediction assumes a rigid cover kept level, lip over the lower pad, touching only the two chosen tops. Raise Extrude3 to 9.5 mm on a copy. At high zoom use Later features if needed. Remeasure in reverse order. Which pad will stop the cover now? What else could get in the way?

For a matching step, **Compare covers → Build in Creative** makes two separate CAD drafts from the measured span and rise. One joins a lip to the underside. The other places a loose spacer beside the strip for editing. The proposal assumes 4 × 8 mm seats. Verify those footprints and the intervening space on your part. These are samples, with no attachment or load calculation. Save each to a fresh path.

### A pair is missing from Inspect

Open [Cupboard D](../../examples/annie/cupboard/CupboardD.limo) on a copy. Use **Assembly → Inspect**. At zero clearance **Check current** can skip separated parts. An empty list gives no distance. Show the shelf and door, choose both under **Body pair** and use **Measure pair**. Read the minimum distance. Point to a Δ row to trace one component. Move away for the gap again, then close Measure. The pair and warning limit stay in Inspect. The original gap is 1 mm.

Try editing the shelf to 27 × 25 × 10 mm without moving the door. Compare the new 3 mm gap at 2 and 4 mm limits. Use **Measure pair** to see the distance without changing a limit. If the minimum is zero on another example, check the overlap volume before calling it a touch. This is the current pose only.

### How much of a pin goes in?

Open [ShoulderPin](../../examples/annie/guide-ends/ShoulderPin.limo) or a solid you made by joining two coaxial cylinders of different diameters. In **Measure** pick one face or a circular edge. In side view, hover the three readings in turn. **Stem length** runs from the flat shoulder to the narrow end, **Head depth** from the broad end to the shoulder and **Overall** from end to end. A circular edge also gives **Around**, its circumference. The book button opens **Measure a shoulder pin**. Close the guide to return to the same reading.

On the example, try a 7.25 mm sleeve. Predict the tip position if the shoulder seats flat. Compare 7.5 mm of stem with 9.5 mm overall. Close Measure, change Extrude2 to 9 mm on a copy and measure again. The tip moves from 0.25 mm beyond to 0.25 mm inside. Check the actual seat and width before assuming it can get there. Fillets, holes, off-center heads and extra steps need separate checks. Clear and pick a face if a snap selected a center instead.

Choose **History** in Measure. The measured stem, head and overall lengths stay together beside the current setting. A matching number is a clue. Check the start plane before deciding what the extrusion controls. Follow **Needs** to Extrude1 and **Used by** back toward the join, or choose **Measure** to return to the original pick. On a copy with 9.5 mm overall, try changing just Extrude1 to 3 mm. Predict whether the stem grows with it. Both sketches use XY. Both extrusions grow toward positive Z. The stem falls to 6.5 mm.

On the last B5g card compare [FixedShoulder](../../examples/annie/guide-ends/FixedShoulder.limo). It uses XY for both sketches too. Follow **Needs** from the join and compare the direction. The head grows toward negative Z. Try the same 3 mm head. The stem stays 7.5 mm and the whole length becomes 10.5 mm. Undo. If a selected face already supplied a reading, keep that pick or clear it before choosing a rim. A zero minimum distance between a face and its own edge says nothing about reach. With Annie on, measure a pin face and ask “Thicker head?” Choose **Trace dependencies** to check the step behind the prediction. A distance match alone cannot tell which end moves.

With Annie enabled, use **Ask here → Last measure** or select the face and ask “How long is the stem?” Both use the current solid. Neither proves the guide will accept it.

### A sketch number won’t change

In **Help → Find a tool**, search for **reference dimension**. The illustrated guide explains existing labels. The separate **Sketch Dimension** example starts with a line and adds a dimension.

Use copies of [Sample 1](../../examples/annie/independent-square.limo) and [Sample 2](../../examples/annie/square-lid.limo). Both start at 25 × 25 × 10 mm. In Design History right-click **Box stock** and choose **Edit sketch**. If you lose the outline, use **Return to Flat View**. If you lose the numbers, look for **Dimensions** under **More options** in Sketch Palette.

1. Click the width below the square. **Driving** means it helps set the size. A direct **Equal** link also highlights its partner. On [Sample 3](../../examples/annie/cupboard/Sample3.limo) pick the width. **Driving d1 · used by d2** points you to the side. Click that side to inspect the expression before typing. A formula can link two sizes without Equal. Highlighting shows direct links only. The final size still needs a check.
2. On Sample 1 open **… → Make reference**. Pick the reading again. It reports the current length. Releasing a rule can leave a part free to move even when the picture looks unchanged. Restore **Make driving** before resizing.
3. Set the horizontal driving dimension to **27 mm**. Press Enter, finish the sketch and measure both sides. Sample 1 should be 27 × 25 mm. Repeat the width edit on Sample 2 and check for 27 × 27 mm. Keep thickness at 10 mm in both cases.
4. If the number is in the wrong place, use **Reposition Dimension** and click a new label position. Check that the length stayed put. Cancel an uncommitted edit with Escape. Undo a committed experiment on your copy.

### Two numbers change together

Search for **dimension formula**. On [Sample 3](../../examples/annie/cupboard/Sample3.limo) or [Sample 4](../../examples/annie/cupboard/Sample4.limo), choose **Trace dependencies** on Box stock. Count the formulas and Equal constraints. Choose **Edit**. Click the front dimension. Its name is d1. Click the side and read its formula. Does it copy d1 or subtract d1 from 50? On an unfamiliar part, read the names first.

Try **31 mm** for the front only. Finish and measure. One shelf becomes 31 × 31 × 10 mm, the other 31 × 19 × 10 mm. Undo. If you replaced the formula with a literal number, restore it before you predict a second edit. For Sample 4 enter `50 - d1` on the side. A width of 50 would leave no depth.

**The outline can hide an edit.** Open the side of Sample 4 before changing the front. Type 25. The warning identifies the loss of the formula. Escape abandons that draft. Check the side still reads `50 - d1`. Type 29 on the front. The small formula result uses the input you are typing. It cannot establish that the sketch will solve. Finish and measure the solid.

On another copy accept 25 on the side first. Type 29 on the front. This time check for 29 × 25. To recover, put `50 - d1` back on the side, check the result above the field, finish and measure 29 × 21. The readout is limited to a single direct dependent for a plain length edit or a formula using literal driving lengths in that sketch. Other formulas still go through the regular sketch solver.

With Annie enabled, select Body1 on the original copy. Ask **Width 29 mm** and choose **Track width** before the edit. Change the side to a plain 25 and the front to 29. Finish. Select Body1 and **Ask here**. The side now has an independent size. **Forget** ends the comparison without changing the model. If you wanted the original link, choose **Edit sketch** instead. Restore the side rule, finish, select Body1 and ask again. The comparison requires a fresh check of the same solid and both steps. Equal sizes alone cannot confirm a repaired link.

In **B2b → See answer**, compare Front 27 with Front 29. The drawing uses the saved sketch rules. Check the result on a copy of Sample 4. Measure from back to front after each edit. Compare the 23 mm and 21 mm depths with a 22 mm book and a door at 26 mm. Both empty shelves clear the door. Only the deeper one supports the whole book. With Annie on, select Body1 and ask **Book depth 22 mm** and **Cupboard depth 26 mm**. Neither check establishes fit in the other directions.

With Annie enabled, select the finished body. Ask **Will it stay square?** or **Width 31 mm**. Choose **Track width**, edit on a copy, finish and ask on the body again. A direct copy and a fixed sum predict different side lengths. A completed comparison uses the rebuilt solid. If the rule changed, make a fresh prediction.

### Look inside without making a cut

Open a copy of [the fitting sample](../../examples/annie/print-fit.limo) with Annie off. **Help → Find a tool → look inside** opens a bracket example. In **Instructions**, focus the text and press **End** to see the comparison. To check your own part, close Help and choose **Check → Section Analysis**. There is also a direct ribbon button when it fits.

1. Choose **XY**. Put **Offset Z** halfway up the 8 mm plate, at 4 mm. Set **Probe Y** to 10 mm. **2D diagram** shows where the line crosses material. Use **Back to cut** in the compact view. Flip **Keep side**. The visible half changes. The probe still crosses the same material.
2. The nominal walls each measure (30 − 6.3) ÷ 2 = 11.85 mm. One Windows reading gave 11.850 and 11.858 mm. The probe follows straight segments sampled along curves. Check the actual hole size and position before acting on that small difference.
3. Keep the plane fixed. In **Compare**, choose **Keep line** at 10 mm. **Y −** moves by 2 mm on this part. At 8 mm, compare the shorter chord (about 4.87 mm nominal) with the kept opening. Another step moves **Probe Y** to 6 mm. One 30 mm interval appears. The line now misses the hole by 0.85 mm. [Which of two different openings will interrupt the line at 7 mm?](../../assets/annie/learning/tutor/fit.md#can-a-line-miss-a-hole)
4. Choose **Restore** and then **Controls**. Set **Offset Z** to 12 mm. There is no section and no current SVG. Drag the slider inside or enter 4 mm. If **Bodies** is empty, choose a body and **Done**. Close Section Analysis. The Browser returns with the original solid and all three history entries.

For a cross-check, start with Annie on, close the cut at Y = 8 mm, then measure the circular edge alone. Close Measure and choose **Ask here → Last section → Check against rim**. The comparison needs a rim on the same body and a straight cylindrical wall that can be followed to an exit or floor. It uses source coordinates. If the plane is parallel to the rim and within the passage, compare the calculated chord with the sampled interval around that opening. **Try the center** reopens Compare. At the center, **Try off center** moves half a radius. For a section beyond an end, **Try halfway down** changes the depth alone. Check **Restore** and try a different body, a revision change and an oblique plane separately. [Open the moving strip and paper challenge](../../assets/annie/learning/output/pdf/should-we-widen-it.pdf).

The comparison keeps one reference while the same bodies, plane and revision remain in view. **Keep line** replaces it. **Restore** includes the offset and retained side. Annie is optional. With her enabled, close a completed probe and choose **Ask here → Last section**. The prompt uses the local lines and gives no course credit. The earlier Windows evidence below predates Compare and Last section.

The Windows cases `standard_help_section_analysis` and `standard_help_section_transfer` exercise the menu and direct button, the diagram, recovery and unchanged designs. They check when copying is available without using the clipboard. A previous version closed the new panel while dismissing the menu and hid the diagram at 175%. A reported activation alone could miss both failures.

### Is there a gap between two bodies on this line?

Try **Find a tool → Check a gap in section** or search for “one solid span”. The illustrated guide zooms in on the ends, with a tick every millimetre. The two rows share a ruler. To check a different answer on [Cupboard D](../../examples/annie/cupboard/CupboardD.limo), find the first point on the door. Would you accept the gap for a 2 mm requirement?

With Annie off open [Cupboard A](../../examples/annie/cupboard/CupboardA.limo) on a copy. Choose **Check → Section Analysis → Bodies → Select all → Done**. Choose **YZ**, enter **10 mm** at Offset X and **5 mm** at Probe Z. Both source parts cross the line. Try [Cupboard B](../../examples/annie/cupboard/CupboardB.limo) at the same coordinates. Look at the lengths before deciding.

- A has 25 mm of shelf and 4 mm of door. The shelf stops at Y 25. The door starts at Y 26. There is a 1 mm gap here.
- B has 27 mm of shelf and 4 mm of door. Together they occupy 30 mm because they overlap by 1 mm. **Compare** draws one bar per body on the same scale.
- Choose **Ends**. Match the two bars to their names and Y coordinates. On B, select **History** on the 0 to 27 mm row. The section line remains on the part. **Extrude1** is the last operation on this body. A 10 mm pull sets the height, so changing that number may leave the overlap at Z 5. Open **Needs** and inspect the **Box stock** sketch. Choose **Section** to return to the same two readings. Check the other body too. Which sketch sets the 26 mm start of the door?
- On a copy of B, follow **History → Needs → Box stock → Edit** from the shelf. Predict which end moves if you change the 25 mm width to 27 mm. Finish the sketch. Open **Section Analysis → Recheck** to sample the same two bodies at the same coordinates. The shelf still ends at Y 27. Now repeat with a 25 mm depth. Does the gap match the order? Measure all three dimensions and check the whole pair in **Assembly → Inspect**.
- In **Ends** choose **Whole pair**. It checks the two complete solids in their solved assembly positions, even when the clearance exceeds an Inspect search limit. The section samples the original shapes. Each needs one visible occurrence. If a definition has multiple visible copies, go to **Assembly → Inspect** to select specific instances. **Back to ends** returns without changing the line.
- Try **End tab** at the last reading step of B2c. At X 10 and Z 5 the section shows 1 mm of air. The complete solids share 48 mm³. Choose X 21, still at Z 5. The 6 mm wide lip extends 1 mm into the door for 8 mm of height. At Z 9 the same section misses that overlap. When the pair is still in its original position, **Try** can propose a line just inside the model near a point returned by the solids check. This is a search hint. The new probe must verify it. **Back to lines → Restore** returns to the kept line. An existing kept line takes priority. A static pair check says nothing about the rest of a swing.
- **Move a part or cut a recess?** is an illustrated guide with a manual route from B2d’s End tab. A YZ section through X 21 at Z 5 exposes the lip. Compare a thicker door farther out with a thinner wall in the original footprint. Inspect the minimum static gap on each copy. **Gap ideas** is optional with Annie enabled on a checked pair of two source solids. Change the minimum and swap the fixed part before requesting drafts. The proposed translation follows the probe axis. A cut starts on XY and uses the protruding vertices to propose a rectangle. The exact pair check can reject either copy. Compare the outside sizes on the source and open either result first. **Same line** sends the original plane, side, pair IDs and probe coordinates to a new section on the current draft. Read the new bars, choose Whole pair, then close the section and use Back to source. A placed pair away from its source needs a placement decision first. Check the remaining wall before relying on the cut.
- For a post fixed to the bench, open **Will the post line up?** in Find a tool. **Pin gap → Check gaps → Post XY** takes the nominal pin and both size limits to a placed rim parallel to model Z. X and Y are absolute model millimeters, independent of the delta frame. **Check XY** draws the proposed post and measures the signed room at the entry. Change either field to withdraw the overlay and answer. **History** follows the measured body. Return to Pin gap to change diameters. Check depth and other surfaces separately. The inset maps allowable center positions at nominal size. The ring is contact. The dot represents the post center. Use the numbers when a difference is too small to see. From History compare the model rim with Move/Copy and the face coordinates of a single independent Hole position. A linked position can depend on a sketch. For one straight through hole choose Edit from the trace, change Position U, then click **Try rebuild**. Compare the pink proposal at the original and trial rim after the later steps. The gap between two placed solids excludes that outline. Use **Hide trial** to revise the offset. A changed or ambiguous passage needs a new measurement. **Keep the post still** in B2e uses the same measurement after rebuilding.
- **Recheck** reuses only the line, side and two body IDs after editing from **Ends**. The result is computed again on the current model. If a body was replaced, the document changed or you closed the panel, choose the pair and line again. To compare heights, start with the original copy of B.
- Choose **Back to lines** and **Keep line**. In **Controls** set Probe Z to **11 mm** and compare again. Only the door crosses that line. Can you still see the overlap on the kept line? Choose **Restore**. Changing the body selection clears the comparison.

With Annie on, close the view on the lower line. Choose **Ask here → Last section → Compare lines**. On B and D expect Compare to keep Z 5 and try Z 11. Predict how many bars will remain. Close on the new line and try **Compare lines** again to test Z 5. The suggested height comes from the two section outlines. Only a fresh cut can tell which bodies it crosses.

A paired reading needs a single sampled interval per body. Complex sections can still show combined material. This checks the source shapes at the chosen coordinates. Close Section Analysis and check the whole pair in **Assembly → Inspect** at the required pose before deciding. A closed pose leaves the rest of the swing unresolved.

### Keep an edit after a save refusal

On a separate copy, edit the hole to 5.8 mm. Choose a descriptive document name, then try saving to an occupied path without giving overwrite approval. If you close the changed document, choose **Cancel** to return to the edit. Choose a fresh filename, save there and check the diameter again.

`standard_help_save_recovery` uses native file commands and the close dialog at 150% in the light theme. It checks a long name and a short replacement, a refused save, the unsaved edit and both original files. The operating system's file picker and overwrite confirmation still need separate review.

### Follow the inputs before editing

With Annie off, right-click a body in the Browser or press **Shift+F10** on its row. The trace starts at the last successful active step that wrote to this body. A body can have several operations. This lookup alone cannot identify the creator of a particular face. From a timeline entry choose **Trace dependencies**. Follow **Needs** to a prerequisite or **Used by** to a direct consumer. **Back** retraces the path, **Close** dismisses the trace and **Find step** selects and reveals the displayed entry without moving the cursor.

These links use the engine’s ordering rules. They include steps outside the current build and distinguish suppressed, rolled-back and failed entries. They cannot establish all geometric consequences or guarantee that a move will rebuild. With Annie enabled, **Ask here → History** starts with the first active failure, a selected step or a stopped cursor before considering the picked body. [Try a change that preserves the entrance diameter but closes the exit](../../assets/annie/learning/tutor/shape.md#what-has-to-come-first). The trace shows settings from the current document, including saved values past the marker. Use **Edit** on an active editable step to open its usual form. **Cancel** there leaves the solid alone. While the trace is open, Body appearance steps aside.

**Why is there a floor in a Through all hole?** Open a copy of [GuideB](../../examples/annie/guide-ends/GuideB.limo). In Bottom, Measure the circular edge. **Pin gap** reports the floor about 8 mm in. Close Measure and right-click Body1. The last active step, Hole1, requests Ø8.3 mm and Through all. Follow **Needs** to Extrude1. The setting is 10.5 mm. A cut travels from its starting plane in a direction. The thicker block can extend behind that plane.

Predict the result before following **Edit**. On the copy, set the extrusion distance to 8 mm and confirm with **OK**. Use **Move left** to see the part or **Move right** to uncover Browser. Scroll down in the editor or use the floating distance field. Check both faces and measure the rim again. Look for an 8 mm path with an exit and the same Ø8.3 mm. If the part still needs to be 10.5 mm thick, reject this fix.

**Keep the full thickness.** Open a second GuideB. Trace Hole1 and choose **Edit**. The saved cut starts at Z = 8 mm and travels toward −Z. Point to the 2.5 mm above it. In **Start of cut**, compare **Saved** and **Face**. Choose Face and try **Cancel** first. Check the floor again. Reopen Hole1, choose **Face** at Z = 10.5 mm and confirm with **OK**. Check for a second opening, the same Ø8.3 mm and a full 10.5 mm path. Keep the two solutions in separate files.

Open **Edit Hole** to inspect the saved start. If you leave every input untouched, **OK** closes the editor without adding a revision. After trying another setting, use **Cancel** to discard the draft.

The choice appears when the saved plane and the rebuilt support differ. **Saved** keeps the original local coordinates and axes. **Face** uses the current face's axes, so inspect the center as well as the depth. Choosing a different support replaces the position list. The new starting plane is captured at this edit. If the block grows again, check it again.

With Annie on and Measure closed, select the rim and ask “Why does the pin stop?” The local answer compares the last active hole operation on the body with the wall at the current edge when the diameters agree. Another hole can have the same diameter. Check the support and a section before attributing a particular edge to an operation.

### Add thickness on the other side

When a part must grow past the sketch in both directions, use **Extrude → Extent → Two sides**. The two distances are measured from the sketch. Try [Maple](../../examples/annie/guide-ends/Maple.limo) and [Cedar](../../examples/annie/guide-ends/Cedar.limo). Make a prediction before applying the change.

- For 1 mm above the original top, use **Distance** at 11.5 mm. Measure from the bottom.
- On fresh copies, use **Two sides** at 10.5 mm and 1 mm. Expect the same 11.5 mm total thickness. Measure from the top. Setting 11.5 and 1 would give 12.5 mm.
- A highlighted rim may still show through the back. Read **Pin gap** at the entrance. On Cedar the floor is 10.5001 mm from the upper rim. The cutter overlaps its start by 0.0001 mm to clear the face, leaving 0.9999 mm of solid. Maple has an exit 11.5 mm away.
- Inspect Hole1 in both files. A through cut removes material ahead of its start. Check which way each cut goes before deciding which face can move. If you change the wrong end, cancel the draft or undo that change on the copy.

### When a feature refuses to move

On a **copy** of the fitting sample, right-click **Hole1** at the end of Design History. Which feature provides the face that carries the hole? Try **Move earlier** once. Extrude1 has to create the solid first. **Close menu** returns to Hole1. Check for 3/3 and measure the rim again. An unchanged diameter alone cannot establish that the order stayed the same.

Try **Roll back before** from the same menu. Check which commands are now unavailable. Choose **Roll forward to end** to restore the hole. The document can be marked as changed even when the same shape returns. Keep the original file separate. To inspect the confirmation for **Delete feature…**, choose **Cancel**. In **Rename feature**, a blank name disables **Rename**. Cancel to keep the original name.

`standard_help_history_recovery` exercises the context-menu action at 175% in the light theme. It compares history and hole data, checks a 3.150 mm radius and saves to a separate file after the rejection. A failed command with no new presentation receipt requires a fresh inspection. Do not repeat the command to find out whether it ran.

**Reproduce.** Run `standard_help_measure`, `standard_help_measure_choices`, `standard_help_measure_history`, `standard_help_rotated_frame`, `standard_help_frame_transfer` and `standard_help_reopen_frames` serially. The last three build or reopen editable occurrences, compare signed values and move one occurrence independently. `standard_help_ribbon_input` uses targeted Enter, Escape and click actions in native controls. Repeat, Reference and Assembly retain their full labels and menu commands at 150% light and 175% dark. `standard_help_walkthroughs` follows the Finder queries `hidden body`, `missing hole` and `local axes`. `standard_help_articles` compares full English responses from local MCP with the catalog and checks recovery and comparison prompts. `annie_scaled_ask_here` exercises the separate report and selection paths.

**Limits.** These are partial workflow checks. Native control actions do not qualify OS keyboard traversal or a screen reader. The copy test uses a private Rust sink for signed units, a busy destination and invalid rows. It leaves the system clipboard alone. Follow up on other context menus, successful reorders, arbitrary placements, unsaved document recovery, long translations and accessibility tools. A mesh estimate, exact CAD diameter and physical test answer different questions. No learner outcome is inferred from a Windows rehearsal.

The three linked captures above come from the second layout preview at 1360 × 860 and 175% (SHA-256 `154f995bf0eddb17a2cb87a5d7ce05bfc955919b63e569d542c313b9f121b660`).

### Move an independent sketch

On a copy of [slider stop](../../examples/annie/slider-stop.limo), right-click **Slide** in Design History and choose **Move earlier**. This sketch is on its own plane. It can move in front of Extrude1 because it does not need that solid. The order becomes Base, Slide, Extrude1, Extrude2. Check 4/4 and both bodies, then try Undo, Redo and Undo. The final order should be Base, Extrude1, Slide, Extrude2. The `standard_help_history_undo` check also compares the assembly, both six-face solids and the motion study after reordering.

## Find a missing view on paper

Open a copy of [the coupon](../../examples/annie/print-fit.limo). At the left end of the ribbon, choose **Solid Modeling → Drawing**. **No sheet** means you need a page. Choose **New Sheet**. The first page is A4 landscape. **Linear dimension** needs a view.

Choose **Top View**. Look for the rectangular outline and the circle. Predict what will happen to them if you add another sheet. Choose **New Sheet** again. **Sheet 2** is blank. Select **Sheet 1** to find the view. The view scale is 1∶1 even if the window says 41% beside Fit. That percentage changes how much paper you can see on screen.

Use **Drawing → Solid Modeling** to return. The Windows check `standard_help_drawing_sheets` saves both pages in a private copy, compares the first view and the model history and checks the six view controls at 100% and 175%. It sends no print job.

### Why did the PDF keep the old size?

Open a disposable [CirclePage](../../examples/annie/CirclePage.limo) and switch to **Drawing**. Choose **On paper**. The check uses the bounds of projected edges in this view. It excludes labels, margins and the title block. It cannot certify a template or a physical print.

1. Find **Top**. Its outline spans 30 × 20 mm at full size. Double the **screen zoom**. Predict what will happen to the saved page. **File → Export Drawing PDF…** still exports the applied sheet. **Fit sheet** restores the screen view.
2. Choose **Back to edits**, select **Top** under **Choose a view** and set **Scale** to 2. Before applying, open **On paper**. Is the next PDF 30 or 60 mm across the part? Check **PDF now** and **Draft**. Return and try **Reset** once.
3. Repeat and **Apply**. Compare the views. Top now spans 60 × 40 mm on the PDF. Front still spans 30 × 8 mm. The two views are independent here. A linked projection can rescale with its parent. The hole label still describes a 6.30 mm hole.
4. Try **New Sheet**. A sheet with a frame can have no part views. Export includes only the active sheet. Choose **Sheet 1** to recover the part. Export to a fresh filename and inspect the smallest callout and all four edges. A printer or viewer can scale the page again.

### Can I move it without shrinking it?

In [TwoScales](../../examples/annie/TwoScales.limo) choose **Drawing → On paper → Next view**. Top spans 60 × 40 mm on Sheet 1. The box around that view follows Zoom. Choose **Edit this view**. Use **More fields** if needed to reach **Paper X** or **Paper Y**. Open **On paper** after each proposal. **Back to edits → Reset** lets you try the next idea without changing the sheet.

* Set Paper X to 10. The middle of the view is only 10 mm from the left edge. Half the width is 30 mm. Move it right to keep the detail. Allow extra room for margins and leaders.
* Try Paper Y at 120. The draft covers Front. Overlapping boxes are a reason to inspect the projected edges. They cannot establish that two drawn lines cross.
* Try Scale at 11. No position fits a 330 × 220 mm outline onto this 297 × 210 mm sheet. Which change would preserve a small detail? Consider a larger sheet as well as a smaller scale.

These highlights stay in the application. Export uses the last applied values. When views are linked, scale can change a group. A constrained direction can also snap back. Inspect the other views before you accept the edit.

### Which side should Top go on?

On a copy of TwoScales, compare the projection in the title block with the position of the hole. **Drawing → On paper** checks a unique, upright Top and Front of the same body or assembly scope. For an ordinary pair, first angle puts Top below Front and third angle puts it above. A view can be intentionally placed separately. Check the order and any direction marks before moving it.

**Try swap** redraws a reversed pair at exchanged paper Y positions. Follow the hole and its leader to the other end of the sheet. The orange boxes reserve room for the captions. The current sheet is still used for export. **Cancel swap** leaves it untouched. **Apply swap** changes both positions in one edit. Inspect the scales, notes, dimensions and leaders on a new PDF. **Undo** restores both positions. For TwoScales expect Front at Y 50 and Top at Y 120 mm with both centers still at X 110.

No swap offered? Finish or reset other edits. A proposal needs exactly two free views in the same column and space for both swapped views within the layout margins. For linked views check the parent. If a shop really ordered third angle and Top already sits above Front, check **Sheet setup → Projection**. Changing that field alone does not lay out existing views. Keep the customer's convention.

### Keep the scale and separate two views

On a copy of TwoScales, select Top as above. Set Paper Y to 120 and return to **On paper**. The views overlap. This is a spacing experiment. Top above Front would still conflict with the first-angle mark. Keep the 60 mm width and keep the centers in a vertical line. Predict which coordinate can change.

* **Slide X** proposes a move sideways. **Undo slide** restores the 120 mm draft, including any other edits. Try **Slide Y**. At Y ≈ 78 mm Top still spans 60 × 40 mm. Its lower edge is 18 mm above Front, leaving space for the name in the small orange box. The views still share X = 110 mm. Check the leaders and captions on the sheet.
* **Back to edits → Apply** changes the drawing. **Reset** discards the draft. Export uses the applied sheet. A slide has no effect on a part’s dimensions or a view’s scale. With Annie enabled, choose **Ask here → What can I change?** for the available directions or the proposed coordinate.

The buttons offer one-axis moves for the edited view. They reserve space for the usual view captions, then allow 5 mm to the frame, title block and other boxes. Check notes, tables, dimensions and any shifted captions separately. No suggestion is available for a parent with dependent views, missing outlines or a sheet where both axes must move. An aligned child must respect its parent. A box larger than the sheet cannot be fixed by moving it.

### Which views follow an edit?

Use a copy of TwoScales. On Sheet 1 use **On paper → Next view → Try 1:1**. The orange preview is 30 × 20 mm. The PDF still uses the 60 × 40 mm applied view. **Back to edits → Reset** cancels the proposal. The copy keeps its original scales.

1. Choose empty Sheet 2. **Auto-layout** adds Front, Top, Right and Isometric to that sheet. A populated sheet disables Auto-layout. On a first-angle sheet Top is below Front and Right is on its left. Third-angle reverses those relationships.
2. Find Top in **On paper** and choose **Edit this view**. Enter 44 for **Paper X**. The preview stays aligned with Front. Reset, then try Scale 0.5. Inspect each view with **Previous view** and **Next view**.
3. Apply once on the copy. The linked group halves in size. Compare Sheet 1. Its scales are independent. Inspect the bottom view and its caption against the title block. Check the angled picture against a dimension before using it for any length.

### Will changing the label change the hole?

Open [CirclePage](../../examples/annie/CirclePage.limo) on a copy. In **Drawing**, find the Front and Top views. At **Fit sheet** the diameter label can be very small. Select the label on the Top view. Read **On sheet** in the editor, including the ± value. On long labels, use **Zoom drawing in** and check the entire line. The page zoom and view scale are separate.

To make the page from scratch, start with [the coupon](../../examples/annie/print-fit.limo). Choose **Drawing → New Sheet → Front View → Diameter**. If you see no ring, ask which way the hole runs. Use **Sheet setup**, add **Top View**, choose **Diameter** again and pick the circular edge. Look for ⌀6.30 mm. Trace the leader to the edge before reading the number.

On [CirclePage](../../examples/annie/CirclePage.limo), follow the arrow from the hole to the label on the upper right. Export the sheet to PDF. Check the side of the hole, the diameter sign and both ends of the tolerance. If another view hides the note, move that view on paper or drag the note into clear space. Leave the hole alone.

1. Change **Dimension type** to **Radius**. The sheet still shows the earlier value until you choose **Apply annotation**. Try **Reset annotation** first. Change to Radius again and apply. The new label reads R3.15 mm. The leader still points to the same circular edge.
2. Switch back to Diameter and apply. Use **More fields** to reach **Tolerance mode**. Choose **Plus/minus**, set **Upper tolerance** to 0.10 mm and apply. The label now reads ⌀6.30 mm ±0.10. Which two hole strips on [C3c](../../assets/annie/learning/output/pdf/can-we-mix-the-boxes.pdf) could the shop supply?
3. The drawing allows a diameter from 6.20 to 6.40 mm. This annotation neither changes the cut nor measures a printer. In Solid Modeling, try **Measure → Pin gap** with 6 for the pin and 0.10 for each tolerance. Those values are your proposed comparison. Measure does not silently import a drawing tolerance.

**Would you accept a 6.48 mm hole?** On a copy of CirclePage, change the type to Radius. The editor keeps the tolerance number. Apply it once without adjusting the tolerance. R3.15 ±0.10 permits diameters from 6.10 to 6.50 mm, so the same hole now passes. To keep the original limits, use **More fields** and set **Upper tolerance** to 0.05. Apply and check that the diameter limits are back to 6.20 and 6.40 mm.

**Check a proposed change before applying it.** Select the diameter label on a fresh copy, then switch to Radius. Choose **Try size**. Enter a diameter in the displayed units and press Enter. Both bands use the same scale. The upright marks show your reading. The endpoints count. With 6.40 mm both accept it. With 6.48 mm only the draft does. Try **Find a difference** for a size accepted by just one order. **Back to label** keeps your draft. The trial checks the primary printed size alone. A physical inspection also needs evidence about shape, measurement uncertainty and the mating part.

**Which two sizes get closest?** In **Try size**, choose a job for the circle. Each job remembers its own number while you work on the label. Press Enter after typing. **Try reading** returns to the single measurement.

- On [CirclePage](../../examples/annie/CirclePage.limo), switch to Radius without changing the ±0.10. Choose **Try pin**. Enter 6.15 mm, the largest allowed pin diameter. Look at the left end of each band. The sheet’s smallest hole leaves 0.05 mm across. The draft can overlap by 0.05 mm.
- On [WheelPage](../../examples/annie/WheelPage.limo), switch to Diameter and keep ±0.03. Choose **Try cover**. Enter 12.045 mm, the smallest inside diameter of the cover. Look at the right end. The largest allowed wheel changes from 12.06 to 12.03 mm. Only the draft guarantees a positive difference in widths.

Use the book beside the size field to open **Check the tightest pair on paper**. Its examples have their own numbers. Close the guide to continue your comparison. With Annie enabled, enter a size and choose **Ask here → Which sizes?** to use the limits of this label. Choose **Any space?** to compare the two orders or **In real life?** to challenge an assumption.

**Touch on sheet** puts the mark at the limiting sheet size. Touch leaves no space. These are differences across the whole diameter, assuming centered round parts. They cannot prove a printed mechanism will turn. **Back to label** preserves edits. **Reset annotation** discards them.

**Keep the order while changing the label.** Select the saved diameter callout on a fresh CirclePage. Switch to Radius. Compare **Sheet Ø** and **Draft Ø** at the bottom. Choose **Keep limits** to stage the matching allowance, then **Apply annotation**. **Reset annotation** discards the draft. The numbers compare the primary label at its drawing precision, including rounding of each displayed tolerance. A matching radius sometimes needs one more digit.

The shortcut is for resolved full circles with explicit tolerances. It leaves manually edited tolerances and precision alone. For an arc, a basic or reference dimension, a fit class or a case where matching printed endpoints cannot be established, inspect the specification before changing it.

Try a design change. In Solid Modeling, edit **Hole1** to 6.50 mm and return to the sheet. Look for R3.25 with the same ±0.05, or ⌀6.50 with ±0.10 if you kept the original label. Which edit changed the part? Undo the design change when you finish.

## Why is Simulate unavailable?

The workspace for CAM is **Manufacture**. Choose it on a copy of the same design. Read **Setups** and count them. With no setup, **New setup** is available while **Simulate**, **Show toolpaths** and **Report** are dim. A model alone supplies no machining sequence. Use **Manufacture → Solid Modeling** to get back to the design. The `standard_help_manufacture` case checks this round trip without creating a setup, generating paths or sending machine output.

## Same stock width, different work origin

Open a copy of [Pebble](../../examples/annie/mass/Pebble.limo). Choose **Manufacture → Setups → New setup**. Choose the model body. Use **More fields** to reach the allowances if necessary. Compare the part box, the stock and the work origin in model XYZ. The diagram looks down from above. A small dot marks the work origin at the top of the stock. It is at the low end of both X and Y. The display uses the body mesh bounds used for this draft. Check curved extremes separately before relying on them.

With millimeters selected, leave the Y and Z allowances alone. Check each draft before using **Create**.

| Stock −X | Stock +X | Part width | Stock width | Origin X |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 2 | 30 | 34 | −2 |
| 3 | 1 | 30 | 34 | −3 |
| 1 | 3 | 30 | 34 | −1 |

The sign in the field label names the side. Entering −1 for an allowance should stop creation. Replace it with a nonnegative amount. **Cancel** leaves the design alone. **Create** records the setup in the document. It does not generate paths or run a machine. In an existing setup, check the actual origin mode and orientation before reusing this rule.

### Which box supplies the work origin?

Open [StockTrial](../../examples/annie/StockTrial.limo) in **Manufacture**. Choose **Setup 1 → Work zero**. This shortcut goes to the page containing **WCS origin**, even if the field count changes with display scale. On that page **Stock fields** leads back. If the origin is inherited, review the source setup. Use **Find a tool → Work zero** for a read-only illustration with Annie off.

| State in StockTrial | Origin in model XYZ, mm | Check |
| --- | --- | --- |
| Stock box point | −1, −2, 10 | Minimum X, minimum Y, top Z |
| Model box point, pending | 0, 0, 8 | Compare **Draft zero** and **In design** before accepting. The view still shows the applied setup. |
| Reset | −1, −2, 10 | All pending setup changes are discarded. |
| Model box point, Apply | 0, 0, 8 | Compare [ModelOrigin](../../examples/annie/ModelOrigin.limo). Same 34 × 24 × 12 block in model space, same solid and history. |

The local coordinates of the stock change when the origin changes. Compare the box **in model space**. In [CenterTrial](../../examples/annie/CenterTrial.limo) switching references leaves zero at approximately (15, 10, 3.9) mm because both boxes share a center. With Annie enabled **Ask here → Other box** compares the actual two points at the current anchors. Close the answer to return to the edit. No setup here contains machining operations.

### Why is the tool still short?

In [StockTrial](../../examples/annie/StockTrial.limo) choose **Manufacture → Project tools → New project tool**. Keep the flat end mill. Use **More fields** until **Diameter** and **Flute length** appear. Compare these drafts in millimeters. No operation, setup change or library write is needed.

| Diameter | Flute length | Across the 6.30 mm hole | Along the 8 mm wall |
| ---: | ---: | --- | --- |
| 6.40 | 7 | Too wide by 0.10 | Short by 1 |
| 6.20 | 7 | 0.10 total, 0.05 per side if centered | Still short by 1 |
| 6.30 | 8 | Same nominal diameter | Same nominal length |
| 6.20 | 8 | 0.10 total | Same nominal length |

With Annie off read the two comparisons above the fields. With Annie on try **Ask here → Across**, **Depth** and **Both checks**. Close the answer to resume editing. **Cancel** drops the draft. Change to [CenterTrial](../../examples/annie/CenterTrial.limo) and predict which reading changes for the same 6.20 × 8 draft. Its wall is 7.80 mm. A longer flute cannot fix a diameter conflict. Neither dimension checks the shank, holder, approach or tolerances.

On [CenterLocation](../../examples/annie/CenterLocation.limo) keep a 6.20 mm diameter and use **Next bore**. Compare the same draft with the 6.45 and 3 mm openings. One leaves 0.25 mm across, the other is 3.20 mm too narrow. Match each rim to its displayed model coordinates. Only straight circular walls with a known floor or exit on a single solid take part. For a missing opening, return to **Solid Modeling → Measure** to inspect the actual rim.

**Central library** lists separate records. **Close** returns without copying. An import changes the project, a publish changes the library. The illustrated guide is under **Find a tool → Project tools and library**.

## Check which design is open

On launch, check the tab and the last feature in Design History. The fitting sample should end with **Hole1** at **3/3**. If your local client says the active design is empty, stop before requesting an edit. Two windows can show the same filename.

Pause over **MCP** or give it focus. Read the status above **MCP and desktop control**. Attached tells you a client is connected. The book opens an illustration. Compare your client's selected session and active tab with the expected window and a distinctive feature. Close the example to return.

Open **Scripts**. An empty **Path** leaves **Load script** disabled. Choose **Browse examples**. In **Sketch, extrude, ease the edges**, predict which edges get rounded. Check the description for the top rim. Try **Next examples** and **Previous examples**. Choose **Back to Scripts** and close with **Scripts**. This tour needs no script execution.

`standard_help_scripts_entry` uses a private file launch, a locally attached client, light 175% and dark 100%. It checks the unchanged design and library navigation. Blank launch, recovery, off and waiting states need separate checks.

## Go from a guide to a real part

In **Help → Find a tool**, open **FDM fit check** and choose **Show me**. Before you build, try **Practice C3i**. Use **Read steps** to compare the trays or open a copy of Strip7. **Back to guide** or Escape from the sheet returns to the same instruction. **Back to results** keeps the search. If you open a model, return through **Help → Annie’s workshop** and choose **Back to guide**. The page remembers where you were. Remeasure in the active design for fresh numbers.

Try **Practice A2c** from Measure precision and units, **Practice B5f** from Which hole should I edit? or **Practice C3g** from Ordinate dimension. A sheet can ask a related question on another part. Use the name on the model button to check which one you are opening. The drawing, print and motion sheets do not operate equipment. Loading an example makes a new, unsaved design. Save the copy separately if you want to keep an edit.

## Which part of a hole gets extra walls?

Find **Print modifiers** or search for **extra walls** with Annie off. The book shows two positions of the same box. **Practice C3j** opens the sheet. The [cutouts](../../assets/annie/learning/output/pdf/what-reaches-the-wall.pdf) model one layer inside the zone. A paper edge can hide the small difference between a 6.3 and a 6.6 mm opening. Use the editable parts for close calls.

1. In C3j open **FitCoupon**, choose **Top**, then select **Body1 → Part print settings**. Switch **Settings scope** to **Local modifiers**. **Zones** goes straight to the saved list and Create. The setting belongs to every copy, including hidden copies. The visible count describes the current view.
2. Create a zone. Under **Size**, enter 2 mm for each side. The farthest corner is about 1.736 mm short of touching the bore. Try −2. The preview drops the box and Apply is unavailable. Enter 2 again. Under **Move** change center X from 15 to 18. These are coordinates in the part. The corner now reaches about 0.973 mm past the rim. Open **Help**, try **Show me → Check result**, then close it. Check that X is still 18.
3. Under **Walls**, request 4. **Discard** leaves the stored settings alone. **Apply** changes the request on the practice part. Save a copy if you want to keep it. The same solid and three history steps appear in [WallPatch](../../examples/annie/print/WallPatch.limo) and [WallRing](../../examples/annie/print/WallRing.limo). Reopen the settings and compare the zone centers, shape and dimensions. The ring reaches 0.85 mm past the rim all around. How much of the wall height does it cover?

This check uses the part’s straight through bore on simple plates and disks. It compares a box or an aligned cylinder between the end faces. It can identify a miss even when the screen outlines appear to touch. Other shapes, tilted cylinders and uncertain overlaps need direct inspection. Compare the resulting paths with and without the request at the same layer in a compatible slicer. No strength conclusion follows from this comparison.

## Where did the print zone go?

On [WallRing](../../examples/annie/print/WallRing.limo), choose **File → Export All Bodies as 3MF**. A layout with one copy can pass the placement check. **Portable model** still leaves out the local wall request. The native dialog counts enabled zones with requested settings on the source parts in scope. The count describes those definitions, even if a saved view hides a copy. One zone on a repeated part can affect several copies.

Switch the file mode to **Bambu project**. This route needs a compatible saved template. Inspect it before making any decision about the printer, bindings or process. Use **Cancel** to go back without writing a file. Keep the editable .limo source. For a portable file or STL, plan to recreate the zone in the slicer. Check layers inside and above the band. A slicer preview is still separate from a supervised print trial.

## Which printed test piece fits?

Search for **test holes** or **FDM fit check**. With Annie off, open **C3i · Which tray?** in the workshop. Select **Strip7**. The kit contains the editable plans, including the square **Triangle7** with the same three holes. Use Measure on the middle rim and check a 7 mm pin. **Length** alone can be the outside edge. Clear it. **Position** can be a point on the rim. Choose **Use whole rim** for the diameter. With both tolerances zero, compare the centered and one-wall gaps. Try 0.30 in Hole ± to see the tightest and loosest pairs. If the diameter changes with your choice of edge, check the center and pick again. **Read steps → New problem** changes the offered designs to **Strip54** and **Triangle54**. The user’s document stays in its own tab. In Read steps and New problem the placement buttons compare one part at a time, flat with edges aligned. Change the tray to keep the part and check a different limit. This checks a paper outline. It cannot check print adhesion or fit.

With Annie on, **Ask here → Type a question → Coupon for a 7 mm pin** takes a proposed diameter from 2 through 20 mm. **Build both coupons** prepares two new layouts locally. Save each under a new name. Use **Back to source** on the draft note to return to its original tab. The second layout has a shorter footprint in X and costs more solid volume. Compare the actual printed fit only in a supervised trial.

## Will a solid meet a weight limit?

Start with Annie off on a copy of [the fitting sample](../../examples/annie/print-fit.limo). Find **Body appearance and material** through Help or select **Browser → Bodies → Body1** and choose **Help**. The illustrated guide returns to your draft. Close Measure first. An edge pick gives a length. Select one whole visible body to compare mass.

1. Choose **Compare mass**. The solid volume reads 4550.62 mm³. This solid is 30 × 20 × 8 mm with a 6.3 mm through-hole. The separate 4551.885 mm³ display estimate comes from triangles. Compare mass uses the solid and hides that estimate while you work.
2. Pick a source on each side. The arrows change the record. Home on both sides makes a useful tie. Predict, then choose **Show masses**. **Data** shows which property was used, how the units convert and where the number came from. **More** pages through the complete record. **Back** preserves the comparison. When the body lacks a saved density, the choices are examples.
3. Go **Back** to appearance. For a close decision try **Generic** for brand and the black **Generic ABS** preset. Use the panel arrows to reach fields. Without applying, choose **Compare mass**. A negative limit disables **Show masses**. Enter **4.80** or clear the field. At 1060 kg/m³ the FreeCAD estimate is about 0.02366 g over. At 1040 the OrcaSlicer estimate is about 0.06735 g under. Check which record represents your stock. These are separate assumptions.
4. Go **Back**. Check the unsaved preset. Open **Properties** for the data notes. An invalid color such as `#skies` leaves the rejected value beside its correction. Enter six hexadecimal digits or choose **Reset** to discard the whole draft. On the copy change **Hole1** to 6.5 mm, reselect the body and compare again. Look for 4534.54 mm³. The old result has expired.

With Annie on, pick a body and ask **How heavy is this?** locally. Choose **Compare materials**. Try [CartWheel](../../examples/annie/print/CartWheel.limo) with Generic PLA at 1240 kg/m³. A display of 0.43 g can exceed a 0.43 g ceiling. **Data** shows about 0.434746 g. The comparison uses the source values before rounding. For a print, check walls, infill and the mass of an actual sample. See [the two redesigns](annie-workshop-native.md#what-can-we-shave-off) for an order that also limits clearance.

## Save the angle, then change the hole

Start with Annie off and a copy of [the fitting sample](../../examples/annie/print-fit.limo). Choose **Top** and **Fit**. Pick the round rim with Measure and read **Diameter**. Close Measure. A view is useful when you want to inspect that same edge after editing the part.

1. In **Browser → Named Views**, choose **New view**, name it **Rim from above**, then **Capture camera and visibility**. Try **Help** in the panel before saving. Closing the illustrated guide leaves the name intact. **Save view** adds the view to this document. Save the document separately to keep it on disk.
2. Close the panel. Turn to Front. Reopen Named Views and choose **Rim from above** under **Saved named view**. Compare the indicated direction change with your prediction. A direction alone cannot tell you whether zoom, roll or placement changed.
3. **Preview draft** shows the other angle. **Back to view** restores the earlier camera, visibility and placement and keeps the draft. **Activate view** applies the saved configuration to this document. If activation is dim, return from preview and save or discard edits first. **Discard edits** also loses any unsaved offsets.
4. Close Named Views. On the copy, change **Hole1** from 6.3 to 6.5 mm. Predict which number will come back with the saved angle. Activate the saved view and measure the rim again. It should read 6.5 mm. The feature controls its diameter.

For a separate placement check, select **Body1** under **CAD occurrence or body** and enter **11** in **View offset X** in a millimetre document. Preview and return. The body comes back and the field keeps 11. Discard to leave the saved view alone. In a print layout the panel's Help button leads to preflight.

With Annie enabled on a normal design tab, select one closed circular edge and choose **Ask here → Turn this rim**. Compare **Tilt 60°** and **Look straight**. Use **Back to pick** to restore the camera or **Measure pick** to check the same edge. A round edge by itself does not establish a passage. Try the [partner activity](../../assets/annie/learning/tutor/look.md#a2b--the-rim-looks-squeezed) with the end of a pin.

## Would changing one opening rescue the lid?

On a copy of [LidA](../../examples/annie/two-pins/LidA.limo), edit **Lid layout**. Select the first Ø6.30. Type **6.5** and choose **Try size → ?**. With two circles the card reports both diameters, selected one first, and centre spacing. Open **Practice F1 → Read steps → Try in CAD**. Predict before choosing **Hold first**, **Split evenly** or **Best shift**. The middle tick on each bar means contact. Left means overlap, right means room. These are sketch circles. The exercise assumes two through holes and a rigid pair of 6 mm pins spaced 24 mm apart.

Back in the field, change 6.5 to 6.7. Keep the edit with Enter and Finish Sketch. From Top, hide Body2 and Body3, measure the two inside rims from left to right and choose **Two pins**. Use 6, 24 and 0.04. With the first pin centred the other overlaps by 0.25 mm. A 0.30 mm shift toward the second hole leaves 0.05 mm on each side. This proposal does not move the model. Restore both pins and check Inspect. The actual right pin still intersects the lid. On [LidB](../../examples/annie/two-pins/LidB.limo), the second opening is a slot. Check both ends and the slot direction in the solid.

### Would a slot help?

With Annie off, search **Find a tool** for **slot direction**. **Choose a round hole or a slot → Practice F1d** has the [pin centre map](../../assets/annie/learning/sheets/F1d.svg) and two editable samples in **Read steps**. Hold the first pin centred and prevent rotation. At 24.4 mm [Matched](../../examples/annie/two-pins/Matched.limo) misses by 0.05 mm and [Sliding](../../examples/annie/two-pins/Sliding.limo) keeps 0.15. Moving 0.2 mm across instead of along the slot makes both miss by 0.05. These are plates without pins. Inspect cannot check the absent parts.

For a trial on an editable slot, open **One slot** in Design History, select an end diameter, type the proposed size and choose **Try size**. With one circle, two equal semicircles and both straight sides joined, the preview reports the width and distance between end centres. Choose **? → Practice F1d → Read steps → Try in CAD**. **Your sketch** checks both 6 mm pins against the solved curves, with pin 1 centred. **F1d plates** compares the two paper designs instead. Each move starts at 24.2 mm along the line toward the slot midpoint. Up is perpendicular in the sketch plane. A positive gap can still miss the 0.04 mm order. These checks assume straight walls and ignore other profiles. Return to the field and press Esc to keep the original.

To make a new pair, use an unedited LidA with Annie on. Measure both round openings. Enter 6, 24.2 and 0.04 in Two pins. Choose **Check pair → Fix first → Lid ideas**. Open **Round pair**, save separately, then go back to the source and open **One slot**. The new 3 mm plates use the checked spacing and the measured spacing. They omit other source features. For a refused pick, use **Back** and deselect it. For a slot, return to the map or inspect a model that includes the pins.

## Which copy will move?

Choose **Help → Find a tool → Who moves → Assembly structure → Practice A2j** for [Hold the mark](../../assets/annie/learning/output/pdf/hold-the-mark.pdf). It includes two cutouts. Open the [QuarterTurn](../../examples/annie/frames/QuarterTurn.limo) copy. Choose Top and Fit. In **Assembly → Structure** select **Quarter turn**. Scroll down to **Selected instance**.

* For one placement, change X from 20 to 22 mm. Choose **Who moves?** and **Next**. The upper copy shifts 2 mm right, the lower stays put. **Reset** the placement.
* For a shared origin, change X under **Component coordinate system** from 0 to 2 mm. Predict before checking. The upper plate shifts down 2 mm and the lower plate left 2 mm. In the guide the live numbers refer to the row being read. The tree picture is an illustration. With Annie enabled choose **Ask here → Why?** to try this with your hands.
* **Apply** commits one group and clears the other fields. On a practice copy, use **Measure → Vertices** on the upper copy’s bottom right corner. It should be (20, 33, 8) mm. Undo. In [TwoStops](../../examples/annie/frames/TwoStops.limo), the clockwise copy goes up instead. With shared origin X at 3 mm, the lower left corner of the right block on its top face is (36, 15, 10) mm.

The trial compares rigid poses before and after one edit using the assembly solver. It counts changed instances with solids, including hidden ones. A joint can hold a copy still or bring a different part along. A turn changes the shift from point to point. Pick a corner to check. Optional pink edges show one proposed copy over the current body. Hidden, displaced, incomplete or very dense displays can omit them. No trial checks the intervening path. Use **Inspect** after Apply for the resulting pose. A rejected value disables the two actions for that group. Scroll below the fields for details, correct the value or choose **Reset**. Collapsing Selected instance makes the usual appearance tools available.

## Make a trial without saving over a design

Finish a sketch or apply a pending edit. **File → Duplicate current** opens a Trial tab from the finished design, including unsaved edits. It has a separate camera, Undo history and no file destination. Before switching tabs, change one size and choose **Compare** by the history arrows. The first differing supported setting in matching steps is a clue. Measure the result. Use **Save As** with a new name to keep each version. This is a local experiment. Closing an unsaved tab can lose it. The comparison ends on switching documents.

For example, start with a disposable [Cove](../../examples/annie/rounding/Cove.limo). Change Hole1 from 6.3 to 7.5 mm and leave that edit unsaved. Duplicate current, then try 7.2 mm only on Trial. Compare against the 7.5 mm starting point. Undo the trial edit. Switch back to the original and open its saved copy. Which three-step plate still has the 6.3 mm hole? With Annie off, search **copy unsaved changes** to see the three designs. Local MCP can use `duplicate_current` with the `file` action of `cad_interface`. Omit the path and reattach to the new tab.

**When the edges still match.** Duplicate [Alder](../../examples/annie/cupboard/Alder.limo). In Trial change the side of Box stock from `50 - d1` to `23` and finish the sketch. Measure still gives 27 × 23 mm. In **Design History → Compare**, read the two instructions for d2. What change would make them disagree? Try 29 across. Check the side against the [two cupboard orders](../../examples/annie/cupboard/README.md#two-shelves-that-look-the-same).

Undo the width and the rule change. Edit only the width to 29. This time the side should reach 21. **Compare** should point to the width you edited. A new value calculated by the same formula is a consequence of that edit. Compare follows driving inputs in matching completed steps. New, deleted, renamed and reference dimensions need a separate check. If a long expression ends in an ellipsis, read it in the sketch.

## Compare a saved design with work in progress

Use **File → Open saved copy** on a tab associated with a project file. The command reads the file currently on disk and gives the new tab no destination. The original stays open with its edits. Save As under a new name to retain a separate version. An overwritten file or a lost unsaved edit needs other evidence. To try this without touching a project, find **compare last save** and open **Practice A2m** for [two plates and a changed order](../../assets/annie/learning/output/pdf/which-one-do-we-send.pdf).

**Compare** near the history arrows shows one differing input at a matching completed step. It can catch a hole diameter or depth, one-sided extrude distance, offset, fillet radius, chamfer distance or revolve angle. Choose **Find step**, then measure the same geometry in both tabs. No Compare button does not imply identical parts. The comparison expires on revision or tab change. With Annie on, **Ask here → Which tab?** explains the two readings. Local MCP can use `cad_interface` with action `file` and command `open_saved_copy` on the active document. Omit the path and reattach to the newly published tab.

## Check what lies behind a rim

Find **Import STEP** with **hole goes through**. **Practice A2l** opens [Can a pin get through?](../../assets/annie/learning/output/pdf/can-a-pin-get-through.pdf) with editable [Dune](../../examples/annie/rounding/Dune.limo) and [Cove](../../examples/annie/rounding/Cove.limo). Open either in a separate tab. In the original design use Check → Section Analysis, XZ, Offset Y 10 mm. In a fresh STEP import use Next sample → Measure rim → Close → Section. The comparison needs the last export’s exact bytes, while measuring and sectioning can use the imported geometry alone. A non-unique sample leaves those shortcuts unavailable. Close to return to the same sample. Undo the import in the practice tab.

On [Shoal](../../examples/annie/rounding/Shoal.limo), the lower and upper openings are both 6.3 mm across. Look at the rim’s Z coordinate before choosing Trace wall. The floor is 5 mm from the bottom, 2 mm from the top. Section through either opening shows the same 4 mm of material. Change the sample to clear both readings. The wall check requires a simple straight cylindrical face bounded by an entrance and a verified floor or exit. Use Section if the connection cannot be established.

A section through a centre can miss an inclined axis. The centre-line reading is available for axis-aligned rims and uses the sampled section contours across the imported body, including other pieces. It is neither a volume check nor a printer test. A single Browser row or a matching edge cannot establish how many solids arrived.

## Send a placed copy and check the returned edge

Open **Help → Find a tool → send one copy → Export STEP → Practice A2k**. [Send the right stop](../../assets/annie/learning/output/pdf/send-the-right-stop.pdf) includes [TwoStops](../../examples/annie/frames/TwoStops.limo) and a second order on [QuarterTurn](../../examples/annie/frames/QuarterTurn.limo). These are illustrated articles with editable practice documents. No example automatically writes a STEP file.

* In **Assembly** select **Clockwise**. Choose **File → Export Selected Body as STEP**. The picked copy has a 27 mm edge at X 61. A pick of the source body without an occurrence can include multiple visible copies. **Export All Bodies as STEP** ignores that pick. **Next copy** walks the list without changing it. Check the count. Cancel returns to the source.
* Hide a copy or its parent in Assembly, or hide the body in the Browser. The review uses assembled positions with live visibility. A named view’s offsets stay out. When nothing remains Continue is disabled. Cancel, show the body and its parents and try again. An explicit file command with no eligible copy also fails before writing.
* With both shown, write a fresh STEP file. Open a blank tab before **File → Import STEP**. Fit the result. Import adds a history step and selects its body. A Browser row can include both pieces. Look for both. The local check remembers the latest successful STEP export in this window by file content. It compares paired edge endpoints in file coordinates within 0.001 mm, in either order. A split edge may fail this comparison. Coincident edges can be ambiguous. It checks neither solid count nor full equivalence.
* **Next sample** visits another reference when available. **Measure edge** opens the real imported edge. A curved edge can be longer than its endpoint distance. Close Measure to return, or choose **Body appearance** to leave the check. A different file offers a measurement against your own reference. Keep the original .limo for the sketches. Undo reverses import in the target tab.

## Can the same board do a different job?

1. Edit **Box stock** on a copy of [Sample 4](../../examples/annie/cupboard/Sample4.limo). Try 31 on the horizontal dimension. Choose **Try size → ? → Test a shelf**. Point to one length you could use from back to front. You can turn the board before inserting it. The left mark shows the minimum depth for the book. The board must stop before the right mark so the door can close.
2. Choose **Compare**. Using 31 as depth puts the board 5 mm past the door. Using 19 leaves 3 mm of overhang. Close the guide. Try 25 and then 26. The formula changes the other edge each time. What does a quarter turn solve now?
3. Try 20 on [Sample 1](../../examples/annie/independent-square.limo). After **Compare** choose **Narrow case**. Now the opposite edge has to fit across 19 mm. **My trial** goes back to the original comparison. Close Help, try 19, then press Enter and finish on a copy. Check the 19 × 25 × 10 mm solid. An exact width has no allowance for paint or variation.
4. For a second opinion, enable Annie outside a lesson, select the whole plain block in the Browser and choose **Ask here → Type a question**. Try “Book 22 mm, door 26 mm, width 19 mm”. Then try “Book 18 mm, door 21 mm, width 26 mm”. Compare which edge serves as depth. Omit the width only if you want to leave it unchecked.

The trial compares the two sketch spans as a hypothetical board. The local question needs a supported rectangular sketch, a single finished extrusion and matching planar faces. This checks the board lined up at the back. Verify the actual support surface, installation path and moving door separately.

## Predict a sketch change before rebuilding

Edit **Box stock** from the history menu. Select a driving length. Type a value and choose **Try size** before Enter. The orange dots outline the solved copy, including arcs. A spline shows its sampled path without claiming exact spans. X and Y refer to the sketch axes. Points by themselves, projected boundaries and later solid features are outside that comparison. A length preview cannot tell you that the shelf clears the door in its assembly. **?** at the field opens the illustrated guide.

At 1360 × 860, widening 25 to 31 gave three different answers. Dark 175%, the Equal lid became 31 × 31 in the trial. Esc and Finish Sketch kept 25 × 25 × 10. Light 100%, the independent side remained 25 through the guide and back. Enter and Finish Sketch gave 31 × 25 × 10. Light 150%, [Sample 4](../../examples/annie/cupboard/Sample4.limo) proposed 31 × 19. Trying d1 + 2 as the value of d1 retired the outline and showed a loop. Replacing it with 29 and finishing produced 29 × 21 × 10. Measure both ways after rebuilding. A later hole or offset still needs its own check.

## Keep a print request on the intended surfaces

Use disposable copies. **Part print settings** is in the selected body’s Browser actions. In Settings scope choose **Print-Z settings ranges**. The Band tab uses the printable group bottom or plate zero. At 1360 × 860, dark 175%, FitCoupon gave 6–8 mm from a depth of 2. A depth of 9 was refused. Changing to 3–5 kept the width and moved the stripe. Light 150%, CartWheel refused 6–8 and accepted 2–4. The Help book opens the illustrated height guide. Practice opens C3l.

In [HighOnly](../../examples/annie/print/HighOnly.limo), double-click Extrude3 in Design History. At 175% use Distance above the model. Type 5 and click **Try rebuild** before Enter. The saved range is 6–8, outside 0–5. The copy remains unchanged in this trial. Ask here → Print band is optional. Choose Hide trial and OK to keep the shorter stand. Return to Band, enter depth 2 and use **Review → Review height rebind**. Compare the old and new layout. Changing depth to 1 retired the review. Restoring 2 and reviewing again allowed **Apply reviewed height rebind**. The separately saved file retained four walls at 3–5, a 5 mm top and the three extrusion distances 2, 5 and 5.

In [BothPads](../../examples/annie/print/BothPads.limo) at 150%, the same trial left 3–5 inside the new limits. Cancel preserved the six-step model. A valid interval still needs review against the changed layout. Neither a highlighted surface nor a saved request proves what a slicer will emit. Multiple layouts, external slicing and physical results need separate checks.

## Bring a part back onto the plate

With Annie off, open **Help → Find a tool → 3D print layout and preflight**. On a copy of [the fitting sample](../../examples/annie/print-fit.limo), open **Named Views** in the Browser. Use the arrows at the bottom of the panel to reach the next fields. Choose **Print layout** for **View purpose**. Choose **Bambu X2D** from the local list and select **Body1** under **CAD occurrence or body**.

Try X **1000 mm** and Y **10 mm**. Predict whether the circle is still 6.3 mm across and whether this placement will work. Choose **Check print layout**. Look for one instance and the `outside_bed` issue. A change to the view can put the body outside the usable bed without changing the hole.

- Change X to **10 mm** and check again. Or read **Proposed correction**. The signed X, Y and Z amounts tell you how far the group would move along the world axes in millimeters. They are changes to the current placement. Apply the move to the draft and check again.
- Look for **No layout issues found**. This result concerns the placement. It cannot establish printed clearance, surface quality or a slicer's settings.
- Choose **Discard edits**, then **Close**. The Windows case `standard_help_print_layout` compares the model before, during and after each route. No slicer or printer is required.

### Check which parts the layout includes

Open a copy of [LidD](../../examples/annie/two-pins/LidD.limo) without Annie. Imagine the two pins are still good. **Named Views → View purpose → Print layout** makes **Parts** available. Choose a printer bed for the check. The exercise uses a local bed and needs no device.

| Decision | Smallest useful action | How to tell |
| --- | --- | --- |
| Is one part enough information? | Try **Only** beside B3, then **Check layout**. | One copy is in and two are out. The included copy is a pin. |
| What if the last part is removed? | **Exclude** B3 and check. Return to **Layout**. | The plate is empty. Moving a group cannot put a missing body back. |
| Which part replaces the lid? | In **Parts**, include B1 alone and check. | The total matches the pin trial. This time the B1 row accounts for the included copy. |
| Is that what I see on screen? | Choose **Preview** in Parts. | Look for the two holes and no pins. Print preview hides construction planes and sketches. **Back to view** restores them before you change membership again. |
| What if one body appears twice? | In [TwoLids](../../examples/annie/two-pins/TwoLids.limo), choose **Only** on B1. | The two lid placements share a body. Check that both copies are included. |
| I need just one of those copies. | Choose **Pick copies → Only** on B1 · Copy 4, then **Check layout**. | **By body** shows one of two lids. In a top preview the upper lid remains. Swap to Copy 1 and compare the position. |

The number in **Pick copies** identifies a placement in the assembly. It can skip numbers. A saved choice of Copy 4 keeps that specific placement even if more copies are added later. The assembly can still hide it. Use **By body → Only** on B1 to request every lid instead. **Include all** requests every body and clears individual choices. **Check layout** counts copies using the resolved visibility and mesh selection. A checked count measures membership. Use the main layout report for bed and overlap warnings. Two overlapping bounding boxes may contain separated solids. Compare with Assembly → Inspect before treating the warning as interference. **Discard edits** returns to the original view settings. **Parts → Help** or **Find a tool → reprint** opens the illustrated comparison, also available locally as `guides.print_parts`.

**Ask here** in Parts is optional. Predict the contents, run **Check layout**, then compare the count with **On the plate**. **Placement** interprets a bed or overlap warning. Close the answer to return to the same page. Ask again after a change. A checked list alone is not a preview. Use **Preview** to see it.

When exporting a saved print layout, compare both quantity and location. For TwoLids, Copy 1 starts at Y = 0 mm and Copy 4 starts at Y = 28 mm. An STL reader sees the translated vertices. A 3MF reader must apply the build transform. Both files can represent one lid with two holes even if a reader ignores its placement. For STL, Limo writes binary only when the vertex coordinates are exact in single precision. The writer uses ASCII for coordinates that need more precision. Confirm units and position in the receiving application.

### Does the eye change an STL?

On a copy of [Spacer](../../examples/annie/LooseCover.limo), hide Body2. In **File → Export All Bodies as STL** the current view includes the plate alone. **Part coordinates** includes both original bodies, even the hidden spacer. Return to **Assembled placement** to choose a view. A saved view uses its own visibility. For the current view, cancel and hide Body1 too. With no visible copy the dialog keeps **Continue** disabled. Cancel and show Body2 alone. The count is one again, this time the spacer. Restore both eyes when done. A sketch outline can remain after hiding the solid.

### Why would this STL contain five parts?

Open [StarOrder](../../examples/annie/two-pins/StarOrder.limo) and choose **File → Export All Bodies as STL**. You can compare the following choices without writing a file. Start with **Assembled placement**.

| Choice | What the shop would get | When it makes sense |
| --- | --- | --- |
| Current displayed view, with the file just opened | Five placements. Three lids and two pins. | Inspect how the design was put together. Check for overlapping parts before considering a print. |
| Saved view **Star** | B1 · Copy 4. A lid at Y = 28 to 48 mm. | Keep the placement the customer ordered. |
| **Part coordinates** | Three source bodies, each at its original coordinates. | Send one of each source to lay out elsewhere. The saved placement no longer applies. |

To verify the position, open **Named Views → Star → Parts → Pick copies**. Choose **Check layout**, then **Preview**. The included row shows the minimum and maximum X, Y and Z of the transformed mesh in millimetres, rounded to three decimal places. These are the extents of the mesh. Two parts can have identical extents and different holes. Use **Back to view** before changing the order.

If the view selector is unavailable, return to **Assembled placement**. If a selected-body export has no copies in the chosen view, cancel and check that the selected body belongs to the order. Choose **Cancel** to keep working. A receiving application may arrange the parts again. Inspect its placement before printing.

### Will editing this part change every copy?

Right-click a body under **Browser → Bodies** or press **Shift+F10** on its row. The trace starts at the last active step that shaped the body. **Used by** counts direct links to other steps. Look separately for the placement count. A hidden copy or one omitted from the print order can still use the same shape.

Try [StarOrder](../../examples/annie/two-pins/StarOrder.limo) on a copy. Body1 has three placements even though Extrude1 has no dependent step. Choose **Edit**. Set **Distance** to 6 mm and choose **OK**. In **Named Views → Star → Parts → Pick copies**, choose **Include all → Check layout → Preview**. The preview frames the included meshes while keeping the saved direction. Compare the three Z ranges. **Back to view** restores the previous camera. Return to Layout, discard the layout draft and close Named Views. Use **Undo** to reverse the extrusion. Check a pin on another copy. Similar shapes can have separate sources.

**Help → Find a tool → Change just one copy** illustrates a different design. In [MixedSet](../../examples/annie/two-pins/MixedSet.limo) one extrusion makes two outside lids, both 4 mm. A second extrusion makes the middle lid 6 mm. Right-click Body4 and follow **Needs** through MoveCopy1 to Extrude4. Set its distance to 5 mm. Check from the side and undo. Both kinds of lid still share the Lid layout sketch.

## Check a moving gap

In Assembly, use the **Help** book beside the title. Structure opens the occurrence guide. Motion opens the joint guide when there is no study, otherwise it opens Motion study. Inspect opens the interference guide. In a sweep preview the same book explains how to compare samples. Close the guide to return to the current work.

Try [Two passes](../../examples/annie/motion/TwoPasses.limo) at 0.80 mm and 100 samples per second with stopping off. The first flag at 0.09 s and last flag at 0.86 s belong to different visits. The longest run of consecutive flags spans 0.12 s. Check the keys at 0.25 and 0.65 s. They place the slide outside the reader’s range. At 10 samples per second each visit is just one flag. The duration is unknown from those samples.

Open a copy of [Travel390](../../examples/annie/motion/Travel390.limo). Open the **Assembly** group and choose **ASSEMBLY**, then **Motion** in the left panel. Look for **Travel** and a one-second duration. The parked pose is separate from the first driven pose. If the time bar is disabled, check for an unapplied study edit. Keep your edits and use a fresh copy for this exercise.

- With the motor enabled, check Start 3.9, Speed −5 and Accel 0. Move the time bar to 0.75 s. The remaining space is 3.9 − 5 × 0.75 = 0.15 mm. The two nearly coincident edges cannot establish the gap by eye.
- Use the square **Stop** control, then **Model**. Check the four completed features. Playback requires no changes to the saved study. Compare [the other drive](../../examples/annie/slider-stop.limo) at the same time. That gap is 0.25 mm.
- The Windows case `annie_motion_samples` exercises the menu, timeline and return. Separately, local `assembly_evaluate_motion_study` checks individual poses. `assembly_swept_collision_check` with a zero threshold first reports the shorter trip at 0.80 s at 20 Hz and 0.78 s at 50 Hz. Each check measures geometry at its sample times. Neither predicts how quickly a machine brakes.

**Optional local check with Annie.** Return to Model. With Annie on, try **Ask here → Type a question → Where is the slider at 0.75 s?** The single driven slider in Travel390 reads 0.15 mm at that time. Try an incomplete question, a time past the end and a different start setting. The offset is relative to the joint zero. A separate check must establish which faces are close. This local question samples one pose in a two-part study and awards no lesson credit.

### A flagged sample with room left

On a copy of Travel390, choose **Assembly → ASSEMBLY → Inspect**. Set **Clearance** to 0.50 mm and try zero samples per second. **Swept study** is unavailable. Set 20, turn on **Stop at first flagged sample** and choose **Swept study**. At large text sizes use the lower arrow to scroll the assembly panel. Read the gap along with the time, then try a new rate or limit. Changing either clears the previous sweep.

| Samples per second | Limit | First flagged sample | What the geometry shows there |
| --- | --- | --- | --- |
| 20 | 0.50 mm | 0.70 s | 0.40 mm gap |
| 50 | 0.50 mm | 0.68 s | 0.50 mm gap |
| 50 | 0 mm | 0.78 s | Touching within tolerance, no overlap found |
| 20 | 0 mm | 0.80 s | 8 mm³ overlap |

Use **View before** and **View flag** on the first pair. At 20 Hz compare 0.65 s (0.65 mm) with 0.70 s (0.40 mm). At 50 Hz compare 0.66 s (0.60 mm) with 0.68 s (0.50 mm). The second flag meets a requirement of *at least* 0.50 mm in this model. Preview shows the drive path without contact stops or braking. **Return to sweep** restores the parked geometry and keeps the result. A flag at zero has no earlier sample. When there is no flag, increasing the sample rate can expose a missed crossing.

**Which gap did I measure?** Check gap reports a minimum for the two connector bodies in the proposed pose. If the endpoints line up on one model axis, the next line gives their coordinates in mm. Other views may hide the gap. An oblique gap has no single-axis range. Try AlongPin at Halfway. Read Z at both ends. Cancel. Double-click Post in Design History, change the extrusion distance from 8 to 2 mm and check again. The attachment follows the face. The 1 mm gap moves from Z = 8…9 mm to Z = 2…3 mm. Cancel the preview and Undo the edit to restore the original.

**Keep the turn after a hit.** Open **Help → Annie’s workshop → By question → Which hinge will fit?** with Annie off. Open [SideShift](../../examples/annie/motion/SideShift.limo) and [AlongPin](../../examples/annie/motion/AlongPin.limo) as independent copies. In each, check the Gate joint at 45° and 40°. Both pass 0.50 mm. Compare the gap in plan and from the side. The post and arm are in the model. Use the [side views](../../assets/annie/learning/output/pdf/which-hinge-will-fit.pdf) for the lid and pin constraint. In SideShift try a limit of 0.82 mm. At 40 samples per second the one-second study misses the shortfall. At 90 it catches it. **Cancel** leaves the saved joint alone.

**Optional alternatives on your own study.** On a flagged sweep of one driven hinge with two visible parts, choose **Ask here → Plan layouts → Build in Creative**. The original study stays on its own tab. Open the named draft, use **More text** for a design question and **View motion** for its study. Save to a fresh file. Return to the original tab, then **Back to ideas** if Motion is still open. If paused, stop playback, finish or revert any pending driver changes and use **Model**. After a model edit run the sweep again. The shortcut needs one enabled rotation driver, a planar fixed connector, separate root components, no loop, gears or active contact sets, and at most 500 sampling intervals. Each gap belongs to the checked samples.

On [ScanA](../../examples/annie/motion/ScanA.limo), try **0.80 mm** and **10 Hz** with stopping off. Scroll down. No pair flagged, but the 0.55 s key sits between 0.50 and 0.60 s. **Sweep at 20 Hz** includes that time and keeps the old samples. Check the 0.25 mm gap. At 30 Hz two warnings straddle the key and suggest just 0.50 mm at the closest sample. Choose **Sweep at 60 Hz**. Compare **View flag** at 0.5167 s with **View closest gap** at 0.55 s. **Return to sweep** restores the parked pose. For interfering solids, **View peak overlap** uses the largest sampled shared volume instead. Each reported pair keeps its own first time at the worst observed value. The suggestion uses an enabled key in the selected saved study. If no allowed multiple reaches it, use **Motion → View**. A key is a reason to check. Only sampled poses have a measured gap.

In **Motion**, choose **View** on an applied key to see the position at its time. **Stop** restores the parked model. Joint values in mm or degrees describe the drive. Check the gap separately. With **Inspect → Swept study** and stopping off, each run groups consecutive flags for the same bodies. Compare the longest run with the time your device needs. A single flag gives no duration. A missed excursion can split a run when you increase the rate.

With Annie enabled, **Ask here** on the completed sweep explains the warning. **What next?** gives the earlier reading when available. Choose **Trip result → How long?** for the first pair. Changing a limit, rate, study or document retires the old answer.

With stopping off, a pair can appear at several times. First and last mark sampled observations. They cannot establish uninterrupted contact. Return with **Model**. The `standard_help_swept_clearance` test checks the two rates with the local CAD operation and captures each result.

## Windows measurement trials, 13 December 2026

Release `d3607e2bc59518bc95aa1f1beb6b1f5586d502bc` · SHA-256 `df5192c1357b2cccc7eca67f5cf7c385adf73ccddbe4e520084fda20f2425a6d`. Six isolated desktop trials passed. The local Help interface returned all 152 full articles. These captures show the release before the subsequent Windows profile fix.

- **Help with Annie off.** [Compare the scales](../qualification/annie/help/precision.png). The first layout passed a control-label check but clipped the converted values at 175%. A first revision separated the units but hid two readings below the fold. The retest shows [all three paired readings](../qualification/annie/help/paired-units.png) together. [Reversing two picks](../qualification/annie/help/reverse-picks.png) gave −20 mm on Y and a positive 20 mm distance. The tests did not write to the system clipboard.
- **Local answers.** [Explain the rounded diameter](../qualification/annie/help/explain-rounding.png) uses a previous pick on the same revision. Picking a face does not silently rename that reading. A change in history retires it. In the [smaller opening](../qualification/annie/help/too-tight.png) the pin is 0.1 mm too wide. In the [larger opening](../qualification/annie/help/nominal-room.png) it has 0.05 mm nominal space on each side when centered. Neither result predicts a printed fit by itself.
- **Reproduce.** In `desktop/tests/annie_stage.rs`, run the ignored Windows cases `standard_help_walkthroughs`, `standard_help_measure`, `standard_help_measure_choices`, `annie_large_measure`, `annie_ask_here` and `annie_rounding_transfer` serially with native computer control. The last saves the two challenge designs. The additional `annie_reopen_rounding_pair` checks the shared examples at both ends and edits each one through the other diameter. These are software checks. Independent learner explanations and a supervised print remain open.

## Printable practice in the application

[Find the sheet](../qualification/annie/help/kit-contents.png) · [Both say six](../qualification/annie/help/number-line.png)

On Windows release `0b546504bdd7b076d4de85c8eb38c7de62c81485` (SHA-256 `ebb7c2441a2998bf79a18c3a42b9f5b4a22cc113b0bb232b99c35a33b6281702`), the native finder opened 152 distinct entries. The trial ran through the prompts of 94 illustrated guides and opened Instructions for 58 model previews. It checked that the active model and source files were unchanged. A separate local MCP check read all 152 full articles. The workshop opened the sheet with Annie off. Copies of both saved examples reopened and supported an edit that reversed the decision. Tests generated a Letter PDF in memory and verified the exported kit on disk, including overwrite protection. No print job was sent.

**Why does it say zero inches?** At zero decimal places the coupon shows 6 mm (0 in). Even an opening of exactly 6 mm would appear to be zero inches at this setting. Try three decimal places before making a decision. The 6.3 mm opening shows 0.248 in. The 6 mm pin shows 0.236 in. Only compare values expressed in the same unit.

## Ask here on a scaled display

During a Windows trial at 150%, choosing **Ask here** after closing Measure initially produced no panel. The visibility rule for unsolicited suggestions hid a requested response. A second test at 175% found that the title bar also tied **Ask here** to space for **Creative**. The two controls now have independent space checks. A requested answer can use the compact Browser layout used by a lesson. Closing it restores the space to the Browser.

The regression cases `annie_visible_readings` and `annie_scaled_ask_here` use a 1360 × 860 window. The former compares the text of a measured edge with Annie’s local record at all seven precision settings in each secondary-unit mode, then checks the snap toggle and four XYZ frame choices on a pair of vertices. The latter checks the smaller layout with a second part. Neither copies a result to the clipboard. The frame example uses aligned vertices. An assembly whose axes are rotated is a separate test.

## Review a native Bevy interface

Use a real design and one decision to make. For example, “Can I dimension both steps from the same stop?” Follow it from the ribbon or Help to the example and back to the part. Check the result in the native window at normal and enlarged scale.

1. **Read the screen before clicking.** Identify the purpose, the next action and the way back. Give competing predictions equal emphasis. Keep a question beside its explanation. The [Impeccable critique and audit tools](https://github.com/pbakaus/impeccable) are useful separate passes for clarity and interaction defects.
2. **Walk the controls.** Check focus as well as pointer targets. Type a query, delete the last letter, try a phrase that returns nothing, narrow the workspace, page both ways and return from a hint. Look for unexpected viewport movement. Follow [Windows keyboard guidance](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions) for predictable focus and escape paths.
3. **Inspect actual Bevy state.** Compare captions with accessible names, verify noninteractive labels let the button receive the click, and reuse a text node with a changed font size. Test a stale document and an open dialog. The [Bevy UI guide for 0.20](https://github.com/chrisgliddon/bevy-skills/tree/475ed421de043b0a8c1d248243f1e937962dfd02/skills/bevy-ui) covers focus, input and widget state. Check APIs against the [desktop manifest](../../desktop/Cargo.toml) and pinned sources before using them here.
4. **Capture the second pass.** Inspect the search caret, title wrapping, diagrams and bottom controls in both themes. Compare model state and file bytes before and after Help. Keep native results, visual observations and actual learner feedback separate.
