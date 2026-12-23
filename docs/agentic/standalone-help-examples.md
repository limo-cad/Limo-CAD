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

Open **Scripts → Browse examples**. Search for `step stand` to find [Which distance sets the step?](../../examples/scripts/step-stand.limo.jsonc) or `lifted foot` to find [Move a foot without stretching it](../../examples/scripts/lifted-foot.limo.jsonc). Select an example to review it. **Run** creates a new design. For an already built part, open a copy of [StepStand](../../examples/annie/StepStand.limo) or [Runner](../../examples/annie/Runner.limo).
