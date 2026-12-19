# Will the cupboard close?

**In Limo CAD** choose **Help → Annie’s workshop → B2b**. **Print sheet** opens the [cutout](../../../assets/annie/learning/output/pdf/turn-the-shelf.pdf) for printing. **Save shelves** creates a new **Annie Shelves** folder containing the models, print files, paper sheet and a short guide called **Start here.txt**. Start on copies of Sample 1 and Sample 2 outside a lesson. With Annie on, pick Body1 and try **Ask here → Predict edit**. Ask “Cupboard depth 26 mm” after changing the front. The answer compares the measured side to your stated limit. Use the two-body studies below to check the actual closed position.

## Two shelves that look the same

In B2b choose **Read steps → New problem → Two orders**. Open **Alder** and **Willow** on separate tabs. Return through **Help → Annie’s workshop** after opening each. You can also use [Alder](Alder.limo) and [Willow](Willow.limo) from **Save shelves**. Save each under a fresh name. Both shelves measure 27 × 23 × 10 mm. The edge at Y = 0 stays put. The shelf reaches toward a closed door in the +Y direction.

A customer wants the front **29 mm wide**. Change only that dimension. Keep the board flat and facing the same way. For each cupboard, choose Alder, Willow, both or neither. You can also ask for more evidence.

| Cupboard | Depth needed under the book | Door starts at |
| --- | --- | --- |
| Atlas | At least 22 mm | Y = 24 mm |
| Pocket | At least 20 mm | Y = 22 mm |

Touching the door counts as a miss. Before editing, point to where you expect each shelf to end. Could someone who measured both finished parts today promise how they will change?

In **Design History**, edit the **Box stock** sketch. Check what sets the side length. Change the 27 mm dimension to 29 and finish the sketch. In **Top**, use **Measure** on each solid. Give the customer two numbers for each choice. How much of the book can rest on the shelf? How much room is left before the door? In **Two orders**, choose **Plan 29** to see what each original sketch predicts. The **Tab** line checks the current solid separately. It can read a plain block with whole millimetre sizes. For a different part, use Measure. If the result surprised you, undo the edit and show a partner the clue you missed.

**Another order.** The front can shrink to 28 mm. Does that rescue a shelf for one cupboard and rule it out for the other?

### A third design for Pocket

Use [the paper shelf](../../../assets/annie/learning/output/pdf/where-will-you-stop.pdf) to try the same fold in both cupboards. Set **Plan 28**. Neither supplied plan leaves room at the Pocket door. Keep the width and try a depth of your own. Before measuring, mark how far the book reaches and where the door closes. Which edge could you move? Keep the side rule in Alder for comparison. Open a fresh copy of Willow and change the two driving sizes in **Box stock**. Finish and return to **Two orders → My fix**.

Read the **Book** and **Door** columns separately. “Spare” measures how much shelf extends beyond the book. “Free” measures the gap to the closed door. A book can sit flush. A door needs a gap. Test a different depth, then argue for or against one fixed design for both orders. Does an adjustable shelf change your answer?

The table reads the finished tab, including unsaved edits, for a single supported rectangular extrusion at the origin in 0.01 mm steps. **Measure** the edges directly for a different part or finer sizes. These two checks leave strength, manufacturing variation, insertion and door travel open.

### A shelf you can change

Draw your own idea before looking. These two examples keep the book and door limits and change the opening to **25 mm across**. They work with Annie off and ship in **Save shelves**.

- Open [Boards](Boards.limo). Put a finger on the board for each job. Both are 10 mm thick. Compare the lengths **along Y**. One starts at 30 mm, so a far edge at 53 does not mean the board is 53 mm deep. Which door hits if you swap them?
- Open [Seated](Seated.limo). Choose **Right view**. Step back once in Design History to see the strip apart. Predict where the underside will land, then step forward. The step reaches Y 21. The strip covers Y 20 to 23. Trace the 1 mm that rests on the ledge. What keeps it from tipping if the book loads its front? There is no attachment in this model.
- In a copy, edit **MoveCopy1**. Change the Y translation from −10 to −9 mm. Does the strip still rest on a face? At −11 mm the other end overlaps the shelf. Both edits can rebuild. Return to −10 and check the side again.

**Could a narrower strip give more contact?** Take [the loose strip](../../../assets/annie/learning/output/pdf/where-does-the-push-land.pdf) from one ledge to the next. Hold its left end at 20. On [ShortRail](ShortRail.limo), mark the middle of the underside before trying **MoveCopy1 → Try rebuild → Trial solid**. Switch to **Top** to see the contact outline. Try −9, −9.5 and −10 mm in Y. Trace what sits under the middle each time. With Annie enabled ask **Ask here → Contact → Middle?** before **What next?**. [Check your reasoning](../../../assets/annie/learning/tutor/shape.md#which-way-could-it-tip).

To make different proposals, pick your own finished rectangular block. Ask Annie **Will this fit Pocket? → Both cupboards? → Build in Creative**. The two designs take the width and thickness from your selection. Save each separately. **Back to source** returns to the original for the next idea. After editing a draft, use **Source** (or **Back** in a narrow window). Keep the original open. These drawings check geometry at rest. They say nothing about load capacity or the path of a swinging door.

## More orders

**A different case with no hooks.** Open a copy of [Sample 1](../independent-square.limo). In Box stock try a 20 mm front. Choose **Try size → ? → Test a shelf**, predict, then **Compare → Narrow case**. Which way would you put the board in? Try changing just one number. Repeat on [Sample 4](Sample4.limo). Is the same edit enough? To check a finished plain board, pick Body1 in the Browser. With Annie enabled choose **Ask here → Type a question**. Try “Book 22 mm, door 26 mm, width 19 mm”. Give a different order, “Book 18 mm, door 21 mm, width 26 mm”, before trimming the original 20 × 25 board. Check both directions in Measure. These limits describe a board already in place with its back lined up. They leave the insertion path, load, tolerances and door swing to check.

**The customer wants a shelf 27 mm wide, 25 mm deep and 10 mm thick.** The closed door starts 26 mm from the back. A second builder says “I made mine with just as much wood.” Do you have enough evidence to send theirs too?

Use the [order slip](../../../assets/annie/learning/output/pdf/would-you-send-it.pdf) or choose **Help → Annie’s workshop → B2c**. Open [A](CupboardA.limo) and [B](CupboardB.limo) on separate tabs. Try [C](CupboardC.limo) when everyone has a rule. Save changes under fresh names. Each example has a shelf and a closed door. The back is the line at Y = 0. Assume plenty of width. No hinge moves in these studies.

## Before you check

1. Choose **Top**. Point from the back toward the closed door. Which edge of each shelf runs that way? Cover the numbers. A partner can point or read aloud.
2. Ask “If we cut the shelf from the same rectangle of wood and turned it, which measurement would change jobs?” Pick a winner. Describe what would persuade you to change your mind.
3. Choose **Body1**. With Annie on outside a lesson, use **Ask here → Measure pick**. Close Measure, then **Ask here → Last measure**. Which span decides the door? Does that check the customer's full order?
4. In Assembly Inspect set the clearance threshold to **2 mm** and check the current arrangement. A small gap and an overlap can both attract attention. Ask someone to point to air or show where both parts want the same space. Decide separately whether the closed door clears the shelf and whether the shelf is the one ordered.
5. Open **Box stock** on a working copy. Read the two drivers before editing. Correct the front and depth independently, finish the sketch and check again. Leave **Closed door** alone. Try to keep one wrong answer long enough to explain it.

| Copy | My prediction | Front × depth | Gap or collision? | Send, change or ask? |
|---|---|---|---|---|
| A | | | | |
| B | | | | |
| C | | | | |

**Try another job.** A neighbor has a deeper cupboard. They want a shelf 25 across the front and 27 from back to front. Use [D](CupboardD.limo). Ask the learner to choose the smallest set of measurements they need to give a verdict. Would moving the camera help change a clearance?

**A puzzle with no parts moved.** On a separate copy of D, try the first customer’s 27 × 25 shelf. Check the closed position with a 2 mm clearance threshold. If the pair disappears, choose the shelf and door under **Body pair**. Use **Measure pair** without changing the threshold. Close Measure. What will **Check current** show at 4 mm? Run a fresh check without editing anything. Which number did you change, the size of a part or the range of a report?

## Can a second dimension fool you?

Open [one more unmarked block](Sample3.limo) through **B2b → Read steps → New problem**. In **Save shelves** set Sample 3 aside until both predictions are in. Can two driving dimensions and no Equal relation guarantee that only the front moves? Inspect, predict, test a new width on a copy and use [the partner notes](../../../assets/annie/learning/tutor/shape.md#try-it-without-a-lesson-running) afterward.

## Keep the edging

Open [Sample 4](Sample4.limo) from the last B2b card. A strip 100 mm long wraps once around the original 25 mm square. Keep that same length. Can you make the front 31 mm long and clear a door line 26 mm from the back? Decide before changing the sketch.

Choose **Box stock → Edit sketch** and click the side number. Read its formula. Change only the front, finish the sketch, then measure both directions and the height. Try [Sample 3](Sample3.limo) the same way. Click **Body1 → Ask here** with Annie on to compare your prediction. On a new copy try a width of 29 mm. This time the shelf must also be at least 22 mm deep.

<details>
<summary>Check the strip</summary>

Each front and side together get 50 mm. A 31 mm front leaves 19 mm for the side. The shelf clears the door by 7 mm. The 29 mm version is only 21 mm deep. Both still measure 100 mm around. For the second job try the [independent side](../independent-square.limo). It keeps 25 mm of depth.

</details>

## Hold it in your hands

Use the **same piece twice**. On paper draw a rectangle 31 wide by 26 deep and a second one 27 by 25. Enlarge both by the same amount if useful. Have an adult cut out the second one. A learner can keep one edge along the back and try the short and long sides front to back. Turning the paper is the experiment. The CAD comparisons hold the back fixed and exchange the two sizes in the sketch.

For a three-dimensional version use [the shelf](Shelf.3mf) and [the test frame](Frame.3mf). The separate editable files are [Shelf.limo](Shelf.limo) and [Frame.limo](Frame.limo). **Only print the two separate pieces.** The A–D studies intentionally include close or overlapping parts. They are for inspection. The frame replaces the back and door with a fixed opening. It tests a rectangle held flat and square to the opening. It cannot establish how a real door swings.

An adult handles printing, cutting and the small pieces. Inspect both models in the slicer, keep millimeters at 100%, and use the broad flat faces on the bed. With the cooled pieces, compare the outside of the shelf with the inside opening. Keep the 31 mm direction across the front. Try each orientation straight down without pushing. If a print surprises you, record which face touched, the actual dimensions near both ends and the bed side. Keep it separate from the drawing result.

| Material and machine | Nozzle, layer, temperatures, slicer profile and scale | Orientation, measured shelf and opening | Result both ways, contact and next test |
|---|---|---|---|
| | | | |

### A change at one end

The maker added a lip to D to hold a loose card. Open [EndTab.limo](EndTab.limo) and keep the lip in your first design. Choose a place to check before opening a section. Can you close the door? Would somebody cutting through a different place agree? Use **Compare → Ends → Whole pair**. Save each proposed fix separately. Which requirement does each fix protect?

<details>
<summary>Partner check after the prediction</summary>

| Copy | Shelf in mm | Closed door | CAD result | Decision |
|---|---|---|---|---|
| A | 27 × 25 × 10 | 26 | 1 mm gap | Clears and matches. |
| B | 25 × 27 × 10 | 26 | 250 mm³ overlap | Turned size. One mm of intrusion over 25 × 10. |
| C | 29 × 25 × 10 | 26 | 1 mm gap | Clears but misses the width order. |
| D | 25 × 27 × 10 | 28 | 1 mm gap | Matches the neighbor’s order. |

EndTab has D’s door at Y 28. At Z 5, X 10 shows a 1 mm gap but X 21 shows a 1 mm overlap. The 6 mm wide lip runs to Y 29 at heights up to 8 mm. It shares 48 mm³ with the door. Repeat at Z 9. The probe now clears the door. The closed parts still intersect. Can you move the door to leave a 1 mm gap and keep the lip? What other dimensions would need checking?

For a movable door, keep the lip. From **Ends → History** on the door, follow **Needs → Closed door → Edit**. The 30 mm dimension is width, 4 mm is thickness and 28 mm is the distance from the back. Set that last one to 30. Finish the sketch and choose **Section Analysis → Recheck → Whole pair**. The lip should have 1 mm to spare. The outside of the door is now at 34 mm. Can the cupboard be that deep?

For a fixed door, reopen the untouched copy. Follow the other bar to **End tab**. The 5 mm leg starts 24 mm from the back. Try 4 mm. What's wrong with zero gap if the part has to move? Try 3.5 mm. That leaves half a millimetre clear and only half a millimetre of lip beyond the shelf. Check how much lip the card needs before accepting this trade.

**Keep the entire lip and fit a 32 mm case.** On the original two bodies in EndTab, try **Help → Find a tool → Move a part or cut a recess?** The manual route works with Annie off. With Annie on, choose **Whole pair → Gap ideas**, keep body 1, and try 1 mm. Compare the two outside sizes. Try **Open cut** or **Open move**, then **Back to source** for the other. Save under distinct names. A move needs 34 mm. A rectangular cut in the door from XY up to Z 9, over X 17–25 and Y 27–30, can leave a 2 mm wall at the lip. Both proposals need a whole-pair check. Inspect **Design History** before changing the move or the cut. Ask how much material a real door needs. A 35 mm case and a ban on cutting change the decision.

**B2d** includes [two paper doors](../../../assets/annie/learning/output/pdf/move-it-or-cut-it.pdf), [the moved door](MovedDoor.limo) and [the recess](SmallRecess.limo). Compare the last features in Design History. On a fresh [plate with a stop](PlateStop.limo) keep the stop and the hole center fixed. Aim for 0.75 mm at rest. Predict first, then open [the shifted plate](ShiftedPlate.limo) and [the notched plate](NotchedPlate.limo). Measure the center from the model origin. How could both gaps be right while one hole is in the wrong place?

**B2e** keeps the shifted plate rectangular. With the block and post fixed, predict where to put the opening on a fresh plate. Use the [face strip](../../../assets/annie/learning/output/pdf/keep-the-post-still.pdf) and a copy of [Shifted](ShiftedPlate.limo). Edit Hole1, then measure after MoveCopy1. Check the gap to the stop too. Compare with [New mount](NewMount.limo) after trying. Change the post to X 14 for a new order.

A and B each contain 6,750 mm³ of shelf. B and D use identical shelves. A and C have the same gap. Each pair challenges a different shortcut. If a learner says “one millimeter,” ask which way and where. If they say “the red part,” ask which dimension they would change first. Accept a finger tracing a side or a drawing of the contact.

A controlled edit to **27 × 25 × 10** should leave 1 mm in A, B and C and 3 mm in D. A 2 mm search skips this pair. Measure pair finds 3 mm. At 4 mm the same 3 mm gap triggers a warning. The shelf and door did not move. That last repair spoils the neighbor's order. Ask when to undo it.

The frame is 39 × 34 × 4 mm with a 31 × 26 mm opening. The nominal space in depth changes from 1 mm available to 1 mm short. The loose physical gauge and two-body inspection are different experiments. The frame's thickness does not reproduce the 12 mm high door's overlap volume. A cooled print needs its own measurements.

</details>

[Guided shelf task](../../../assets/annie/learning/tutor/shape.md#b2b) · [Windows evidence](../../../docs/agentic/annie-bench-windows.md) · [A fresh starter](../independent-square.limo)
