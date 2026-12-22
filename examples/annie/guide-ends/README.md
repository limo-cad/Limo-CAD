# Which guide would you send?

A cart maker needs an **8 mm thick guide**. An 8 mm axle must go all the way through. Leave 0.15 mm of space on **each side** when the axle is centered. The maker sends three parts back and says, “I measured the circle. They all match.”

**Pick a part to defend.** Open local copies of [Guide A](GuideA.limo), [Guide B](GuideB.limo) and [Guide C](GuideC.limo) in Limo CAD. Keep a tab for each. These editable examples have no saved lesson score. For Annie’s guided version, turn her on and open **Help → Annie’s workshop → C2 → Open CAD job → Run in new design**.

## Two matching repairs

[Maple](Maple.limo) and [Cedar](Cedar.limo) are independent edits of Guide B. Both are 10.5 mm thick with a centred Ø8.3 mm passage. Their names are just labels. Put one more millimeter on top by changing Extrude1 to 11.5 mm. Does it matter which file you start from? Inspect the **saved start** on Hole1 before deciding.

Open fresh copies and add the millimeter to the bottom instead. In Extrude1 choose **Two sides**. Keep the first distance at 10.5 mm and set the second to 1 mm. Check the top and bottom and the wall between them. [Try the paper version](../../../assets/annie/learning/output/pdf/which-face-stays-put.pdf).

## What stops the pin?

Use [StraightPin](StraightPin.limo) and [ShoulderPin](ShoulderPin.limo) unchanged on all three guides. Both have 8 mm shafts. StraightPin is 10 mm long. ShoulderPin’s 10.3 × 2 mm head leaves a 7.5 mm projection from a 9.5 mm total. These are the two Creative proposals from the inner rim of GuideC. Starting over on GuideB makes slightly different pins because its floor measures 8.0001 mm from the mouth. Keep the original pair for a fair comparison.

The matching [straight](StraightPin.3mf) and [shoulder](ShoulderPin.3mf) meshes are for preview. Use the [paper pieces](../../../assets/annie/learning/output/pdf/what-stops-the-pin.pdf) for the activity.

## Same pin, different decision

Open [ShoulderPin](ShoulderPin.limo) and [FixedShoulder](FixedShoulder.limo) on separate tabs. Choose one for a handle that can get thicker while its tip still reaches the far side of a 7.5 mm plate. Both fit the same paper outline today. Mark your choice before looking at their steps.

1. Measure a circular edge. Choose **History**. Read the start and end of the join. Follow **Needs** to Extrude1. In which direction does the head grow?
2. On copies edit just Extrude1 from 2 to 3 mm. Measure a face again. Check both stem and overall. Undo before trying a different edit.
3. Add a rule that the whole pin must fit a 9.5 mm deep box. Can the same solution work? Try drawing a seat that changes the problem.

<details>
<summary>Compare after predicting</summary>

ShoulderPin builds both lengths from the back. The tip stays at Z 9.5 while the shoulder moves to Z 3. That leaves 6.5 mm to enter the plate. FixedShoulder puts zero at the meeting plane. It grows the head to Z −3 and the stem to Z 7.5. The 7.5 mm reach survives but the pin now needs 10.5 mm of box depth. Neither meets both rules with the thicker head and a flat seat.

</details>

## One clue at a time

1. Start underneath each part with **−Z**. Measure a circular edge. Which files can you rule out so far? Show where one tip of a compass would go and where the other one would go.
2. Before turning the model over, put a finger where the axle should come out. Use **+Z**. If a circle disappears, which view should you trust? Try a side view or a section through the center to settle the argument.
3. Find the thickness between the two broad faces. One order asks for a path **and** a particular length of path. Put a check in each column you can defend. Keep your first guess.
4. Choose a rejected copy. Predict which feature you could change without widening the circle. Edit it, check both ends, and measure again. Save under a new name.

| Copy | Width across center | Way through? What convinced you? | Thickness | Send, repair or hold? |
| --- | --- | --- | --- | --- |
| A | | | | |
| B | | | | |
| C | | | | |

**Ask Annie after your prediction.** These files also work outside a lesson. Turn Annie on. Choose the lower circular edge in **−Z**, then **Ask here → Type a question**. Try “Would an 8 mm axle fit?” Find one sentence you can check with a ruler. Ask “Does it go all the way through?” Check with a section through the center. Try the other guides in a different order. A learner can point to where an imaginary axle would stop while a partner drives. A verified path on one part leaves two open questions. Will anything else get in the way in the assembly? What happens on the real print?

**Start with your hands.** An adult holds a cardboard tube. Cover one end with a card. Look at the open end. “I can see a circle. Can my pretend axle get out?” Let the learner turn the tube around. Take away the card. Compare a long open tube with a short open one. Which test did we forget?

**Challenge the order.** Suppose the maker needs **10.5 mm** of guidance instead. Is picking the longest guide enough? Keep the diameter fixed. Sketch the starting face and an arrow showing where the cutter travels. Choose a face that will stay put when material is added on top. Compare with the [three-hole guide](../deep-pin-fit-ladder.limo) before opening the key.

<details>
<summary>Parent key · ask for evidence before reading</summary>

Every lower opening measures Ø8.3 mm. A compass needs 4.15 mm. A through path and the correct thickness are two additional tests. Look inside if you suspect a hidden obstruction. Two openings alone cannot rule out a step or a plug in the middle.

| Guide | Finished part | Decision |
| --- | --- | --- |
| A | 7.25 mm thick, open | The axle has a way through. The guide is 0.75 mm short. |
| B | 10.5 mm thick, closed on top | The lower opening ends inside. About 2.5 mm of material remains above it. A wider hole starting at the same place and cutting down would leave that material. |
| C | 8 mm thick, open | Meets the drawing. Test the printed pair separately before promising a slide. |

In this saved history **Hole1** starts at the old top, 8 mm from the bottom. **Through All** describes how far the cut goes in its direction. Changing **Extrude1** to 8 mm on A or B restores the order. Changing C to 10.5 mm reproduces B. For the longer order, keep B at 10.5 mm. In Hole1 compare **Start of cut → Saved** at Z = 8 with **Face** at Z = 10.5. Choose Face and check the new path. Add another millimeter on top and test that repair again. The C3 design starts from the fixed bottom and cuts upward. Which choice tolerates a changing top?

**Check the interior.** For an XY slice half a millimeter below each top, use offsets 6.75, 10 and 7.5 mm for A, B and C respectively. Along Y = 10 the section of B is solid across the entire 30 mm. The other two have a gap around X = 15. Use the circular edge for an accurate diameter. A sampled slice can round the boundary.

**One more puzzle.** If the maker only needs 7 mm or more and removes the upper limit, which previously rejected drawing also qualifies? A does. B still has no way through. Ask what *new* problem a longer guide might create for a slightly tilted axle.

</details>

[Lesson and another axle](../../../docs/agentic/annie-workshop.md#c2--a-different-axle) · [Windows edits and section results](../../../docs/agentic/annie-rim-windows.md#test-both-ends) · [Physical test record](../print/README.md)

These are puzzles for inspection in CAD. Use the matched kit for a supervised print comparison.
