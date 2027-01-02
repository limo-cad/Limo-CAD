# Try edits on a copy

**Help → Find a tool** works offline. Guides with **Open a practice copy**
include their own example files. Pick a file to open a separate tab and use
**Save As** to keep your edits. The desktop bundles these files from
`examples/annie` at build time. No companion app or account is required.
For other examples linked here, save a local copy before editing.

## Try a size without losing your work

Open a copy of [the block with independent dimensions](../../examples/annie/independent-square.limo). Both sides start at 25 mm. In Design History, right-click the sketch and choose **Edit sketch**. Click the width and enter `31`. Before choosing **Try size**, predict whether the other side will move.

- [The preview](../qualification/standalone-help/try-size.png) shows the proposed outline. Check X and Y separately. **Escape** drops the proposal. The solid still has its original size.
- Try `25+`. [The incomplete expression](../qualification/standalone-help/incomplete-formula.png) needs another term. Replace it with `31`, press **Enter**, then **Finish sketch**. Measure the finished part. **Undo** should restore both the 25 mm width and the solid. **Redo** should restore the new width.
- If both sides grow, look for an Equal constraint or a formula before editing the second dimension. Two identical measurements alone tell you nothing about that link.

For a different kind of link, compare [Lime](../../examples/annie/Lime.limo) and [Plum](../../examples/annie/Plum.limo). In each, expand **Sketches**, edit **Index mark**, then choose **Edit → Project → References → Review 1 → Try a slide**. Both start at 46 mm. At 75%, [the point on the edge](../qualification/standalone-help/on-edge.png) can reach 49 mm. [The midpoint](../qualification/standalone-help/midpoint.png) cannot. **Cancel** keeps the original relation.

## Choose which version to copy

Start with a copy of [the coupon](../../examples/annie/print-fit.limo). Change the hole from 6.3 mm to 5.8 mm and apply the edit without saving. Which version do you want?

| File command | Starting diameter | What to check |
| --- | --- | --- |
| Open saved copy | 6.3 mm from disk | Find the Copy tab. The original still has its unsaved 5.8 mm edit. |
| Duplicate current | 5.8 mm from the working tab | Return to the original before duplicating. In the [Trial tab](../qualification/standalone-help/trial-tab.png), change the hole to 6.7 mm. Check all three tabs. |

Use **Save As** with a different name for each version you want to keep. If a destination already exists, cancel and choose a new name. If the file on disk has been moved, keep the working tab open and save it separately.

## Find the editable examples

Open **Scripts → Browse examples**. Select a search result and choose **Preview lesson**. Use **Next** to step through the build. Close the preview with **×** to return to the script. Choose **Run in new design** to make an editable part. The example in the preview stays separate from your open design.

### Which distance sets the step?

Search for `step stand` and select [Which distance sets the step?](../../examples/scripts/step-stand.limo.jsonc) or open a copy of [StepStand](../../examples/annie/StepStand.limo). A rigid cover must sit level on both pads. If the pads move farther apart without changing height, should the step under the cover get taller?

In **Top**, choose **Measure → Pick → Faces** and pick the two pad tops. Compare **Min** with **Spacing**. The pads are 4 mm apart horizontally and their tops are at 5 and 8 mm. The shortest line between the faces runs diagonally for 5 mm. The cover needs a 3 mm step. Widening the gap changes the diagonal but leaves the rise alone.

If you picked the bridge by mistake, use **Keep 1** or **Keep 2** to retain the correct face and pick the other pad. In **Help → Find a tool**, search for `step stand` and open **Trace two faces to Design History**. [Try a change](../qualification/standalone-help/find-step.png) shows which surfaces to compare.

### How can the top move without stretching the part?

Search for `lifted foot` and select [Move a foot without stretching it](../../examples/scripts/lifted-foot.limo.jsonc) or open a copy of [Runner](../../examples/annie/Runner.limo). The underside rests on a shelf at 6 mm. The top is at 16 mm. A new shelf is 3 mm higher. Which change keeps the foot 10 mm thick?

Try adding 3 mm to the extrusion distance with **Try rebuild**. Read **Low** and **High**, then **Cancel**. Try changing **Shelf height** from 6 to 9 mm instead. Both trials reach 19 mm at the top. Only the second moves the underside to 9 mm. If you just check the top, both changes look right.

If you cannot find the two readings, search **Help → Find a tool** for `move the sketch plane`. Open **Move a part or change its thickness?** and choose [Stuck?](../qualification/standalone-help/find-foot.png) for help picking the flat faces.

## Does a 6 mm pin have room?

In **Help → Find a tool**, search for `rounded hole diameter` to open **Measure precision and units**. Open a copy of [the coupon](../../examples/annie/print-fit.limo). Choose **Top → Measure** and pick the circular edge. Look for **Diameter**. **Length** goes all the way around the rim. If the panel shows a position, choose **Use whole rim**.

1. Set **Precision** to zero decimal places. [The diameter says 6 mm](../qualification/standalone-help/whole.png). Would you change the hole?
2. Keep the pick. Choose six places and set **Also show** to **Inches**. [Read the same rim in two units](../qualification/standalone-help/dual.png). The hole is 6.300000 mm across, or about 0.248031 in. A centred 6 mm pin would have 0.150 mm on each side.
3. Compare [Opening A](../../examples/annie/rounding/OpeningA.limo) and [Opening B](../../examples/annie/rounding/OpeningB.limo) in separate tabs. At zero places, both read 6 mm. Before changing precision, decide what evidence you need to choose one.

With three places, A measures 5.900 mm and B measures 6.100 mm. The pin is 0.100 mm too large for A. B leaves 0.050 mm per side when centred. More display digits tell you about the CAD dimensions. Check real fit with a printed pair in the intended material and orientation.

### Why does the section show a much smaller gap?

In B, choose **Section Analysis**. Use the **XY** plane at Z = 4 mm and enter 7 mm for **Probe Y**. Open the [section diagram](../qualification/standalone-help/probe.png). The two solid spans add up to about 29 mm across a 30 mm plate. Did the hole shrink?

The centre is at Y = 10 mm. The probe grazes the opening 3 mm off centre. It cuts a short chord. The exact chord is 1.10 mm, but a sampled outline near tangency gave about 1.00 mm here. Try the same line on A. It misses the opening entirely. Move **Probe Y** to 10 mm for a centre cut, then check the circular edge in **Measure** to decide which opening admits the pin.

## When does the slide reach the limit?

In **Help → Find a tool**, search for `missed collision` and choose **Motion study → Open a practice copy**. Pick [Travel390.limo](../../examples/annie/motion/Travel390.limo). Its motor closes a 3.90 mm gap at 5 mm/s. In **Assembly → Inspect**, select **Travel**. Turn on **Stop at first flagged sample**. The design needs at least 0.50 mm of clearance. Does the first warning mean that the parts touch?

Set **Clearance** to 0.50 mm and **Samples / second** to 20. Choose **Swept study**. Read **Before** and **Flag** for that pair. Use **View before** and **View flag** to inspect each pose, then **Return to sweep**. If the command is disabled, select the saved study and enter a rate from 1 to 240 Hz. At large text sizes, scroll down to the result.

| Clearance | Samples per second | First flagged pose | What it tells you |
| --- | --- | --- | --- |
| 0.50 mm | 20 | [0.70 s, 0.40 mm gap](../qualification/standalone-help/limit.png) | The slide is already too close. The parts are still apart. |
| 0.50 mm | 50 | 0.68 s, 0.50 mm gap | Equality triggers the warning and meets the minimum. |
| 0 mm | 50 | [0.78 s, zero gap within tolerance](../qualification/standalone-help/touch.png) | The two faces meet without measurable overlap. |
| 0 mm | 20 | [0.80 s, 8 mm³ overlap](../qualification/standalone-help/overlap.png) | The coarser samples skipped the instant of contact. |

At 20 samples per second the gap went from 0.65 to 0.40 mm in 0.05 s. For this straight, steady slide it took 0.03 s to close the first 0.15 mm. That puts the limit at 0.68 s. Would that calculation still work if the slide accelerated or changed direction? Inspect the motion near the turn. A sweep can miss events between samples.
