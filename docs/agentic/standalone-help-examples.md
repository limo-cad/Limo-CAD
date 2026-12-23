# Try edits on a copy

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
