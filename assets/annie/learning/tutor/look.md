# Look before you change anything

[Choose a question](README.md) · [Workshop and CAD checks](../../../../docs/agentic/annie-workshop.md#a--getting-around)

## A1

[A1 · page 2](../sheets/A1.svg) · Give only the top drawing first. Invite a second possible front picture before showing the two deliveries. A hand held higher can answer the same question.

**A missing side.** Put a closed book flat on the table with its spine toward the learner. Touch the spine with one finger. “Can you make the spine disappear from sight while I keep touching it?” Let the learner move their head, the book, or both. Then try again with the book still. Put a second copy or another book directly underneath. Ask for a place to look that could reveal the trick.

**Why bother?** “I sent a builder just the top drawing. I wanted a thin tile. They made me a doorstep. Can you find a mistake in their drawing?” Give them two identical rectangles on paper. If they say the builder could be right, ask them to add the missing information. Accept a height label or a second view with height. No need to name the view first.

**Back to the tile.** Choose Top. Trace a long edge from above. In Front find the same **length**, then point along the height. The unmarked tile has several look-alike corners. From Top, two corners at different heights can land on the same point. If a learner says “I can’t tell which corner,” agree. Imagine a dot on one top corner, sketch its location and rotate slowly to trace it. For a flat XY tile, Top shows 30 by 20 and Front shows 30 by 8 in millimeters. Two images at different zooms need a shared scale or measurements.

| The learner interrupts | Answer first | Offer a test |
|---|---|---|
| “You squished it!” | “The picture went flat. The book still has its side under my finger.” | Let them find the side in Front. Predict the result of measuring before and after a view change. |
| “I turned the tile. I did change it.” | “You changed which side faces you. That’s a real change of pose. The distance through the book stayed the same.” | Turn the book on edge. Its height **above the table** changes while the thickness between covers stays fixed. Contrast moving just the eyes. |
| “Zoom made it bigger.” | “Bigger on the screen, yes. I need to know whether it takes up more room on the bench.” | Let them zoom way in, predict a new measurement, then check the same edge. Accept “more pixels, same length.” |
| “Can I look from the side instead?” | “Yes. Either upright view shows height. Front happens to be one we can choose here.” | Pick a view that would show **depth** as well as height. A side view gives 20 and 8. |

**Where CAD came from.** Give two builders a top and a front drawing. Whisper a change of height to the front builder. Which drawing must change? Now change the shared width and see what happens if just one builder hears. “This is why I like keeping one model behind the drawings. A change to the model can update every view that needs it.” For the curious, [Sketchpad](../../../../knowledge/machine-design/concepts/cad-from-views-to-features.md) let people draw with a light pen and keep rules such as a right angle while moving points. Let the child be the computer. Keep two pencils at a right angle while rotating the pair. Save the rule idea for B2.

**Give away less.** “Same front, same scale. One box sticks farther back on the shelf. Can Front tell which? Where would you look?” A front elevation alone leaves the depth open. Top or a side can settle it for simple solid boxes at the same scale. A child who learned “always Front” now needs another plan. If they ask about room **inside**, outside views alone may be insufficient. Ask for inside measurements.

**“What if I send every outside view?”** Imagine a solid block and a sealed box with the same outside. Their silhouettes can all agree. A child who asks what is inside has found a real limit. Sketch a slice through each. Ask what the builder would need to know about the wall. This is the idea behind [the two openings](../sheets/B3.svg).

## A2

[A2 · page 3](../sheets/A2.svg) · [P1 · page 17](../sheets/P1.svg) · Start with the picture facing the opening. Let the child rotate the paper end only after a prediction for the flat parcel.

**Deliver a tile.** “Pretend we’re standing behind the parcel. The striped end faces us. What will the door have to let through?” Stand a book on the table. Look straight at one end. The loose piece represents that whole end, viewed squarely. Lay it **flat on** a door drawing. Sliding the paper edge-first would test the thickness of the paper instead. Pinch from the bottom to the top. Give that distance the name *height in this pose*. A flat sketch can describe that book’s footprint. A body can have both a footprint and thickness.

**First tool choice.** “Would you like to find the piece, find out how it was made, or see how big it is?” Browser for the piece, Design History for the steps, Inspect for the size. Use the names after the child names the job. If a face lights up, ask what lies behind it. A side face may indeed tell the height. Picking Body1 gives all three outside sizes together. Ask the learner which number they would leave out for a straight trip through a thin wall.

### Two gates, one delivery

**Straight along X.** In A2 choose **Read steps**. Put the end card from P1 against an imaginary tall doorway. Let one person make the opening with both hands. The other can turn the card, disagree or ask for a size. “Which edge would bump first?” Place the parcel in its chosen pose before starting through. A roll halfway through needs its own space.

**Check a real body.** Open FitCoupon from this page and use **Body1 → Measure → Gate**. Leave X selected. Predict what changes if the 9 × 21 mm opening turns into 21 × 9 instead. The end has Y = 20 and Z = 8 mm. Rolled in the tall gate, each spare millimeter is shared between two sides. Centered, there is half a millimeter on each side. Against one side there is none there. Move the camera and try again. What moved in the design?

**Let the learner object.** “The square has more room, so I want that one.” Use **New problem** before revealing the result. With Strip7, compare 12 × 5 and 8 × 8 mm along X. Let someone name two sizes that matter before doing any arithmetic. A 60 mm² gate can work when a 64 mm² gate fails. If they suggest a diagonal approach, accept the question. These checks cover only two poses. A different pose needs another check.

**Would you cut it yet?** After a straight pass, try a strip you must keep 8 mm wide. Open a copy of [OtherEnd](../../../../examples/annie/print/OtherEnd.limo). Change Extrude1 to 1 mm. Send the 25 mm length through a 7 × 6 mm frame. “I'd like to keep all eight. Can you show me a way?” Hold a pencil at either end, point to the corners you expect to snag or draw a pose before touching the controls. Let a partner argue that all six ways fail. What angles have they checked?

**If stuck**, hold the strip like a ladder. At 45° it reaches too high. Which end would you lower? If the learner suggests turning in the doorway, ask where the long edge starts. **Show me** on Body1 in Measure → Gate. Travel along X with Y across. Check 7 wide by 6 high. Choose Six ways → Tilt along X → −5°. Read both gaps. Keep it still and slide. Best 1° step finds 39°, about 0.154 mm spare across and 0.188 mm vertically in total. The corners move farther out during a turn inside. Show me counts as a demonstration.

**Let the dial be wrong.** Try 7.05 × 5.58 mm. Invite a challenge to the best whole degree. At 36° the strip is too wide and at 37° too high. Try +0.5° from 36°. Read the numbers together. A tiny positive CAD gap gives no promise about a printed pair. Record a hint or a shared calculation as supported practice.

**Independent follow-up.** Without the dial, would you keep the same strip for a 5 × 5 mm square? Let the learner disagree or lay it over a drawing. Even a line across opposite corners of the frame measures only about 7.07 mm. Ask for a different proposal and the reason it works before checking. Keep a separate record of what they chose and explained alone.

**Now make the other answer work.** On a separate [plain board](../../../../examples/annie/independent-square.limo) open the first sketch in Design History. Keep X at 25 mm and change its Y dimension from 25 to 8 mm. Finish. Can a board with a 10 mm extrusion go through the tall gate? Ask someone to argue against your idea before checking. A learner can hold two fingers for the short span, sketch both ends or calculate the limits.

Choose the body in the Browser, open Measure and read all three spans. Leave Measure open and go to **Help → Annie’s workshop → A2 → Read steps → My part**. Along X the end is now 8 × 10 mm. In the 9 × 21 gate the board clears flat. The rolled board is 1 mm too wide. **Kit part** reverses the answer. For a ready copy of the edited board choose [OtherEnd](../../../../examples/annie/print/OtherEnd.limo). After **My part**, choosing a pose offers **Try in Gate**. This carries the opening and the chosen pose into Measure. If a Gate trial is already open, use Back in Gate to leave it before starting another. A learner who guessed “always roll” gets a chance to revise the rule.

For a separate challenge choose **New problem → My part → Square gate**. “If I make the extrusion shorter, will that do it?” Let them try 7 mm on a copy. The 8 mm side still touches. Leave the square opening alone and ask what else they could change. One possible repair is 7 mm for Y too. That leaves 1 mm total both ways. Ask which part of the original job a smaller board might no longer do. For a worked comparison open [HeightOnly](../../../../examples/annie/print/HeightOnly.limo) and [TwoChanges](../../../../examples/annie/print/TwoChanges.limo) from the kit answer. Record a shown repair separately. For an independent check, give them a fresh part and the new limits. Cover the results until they have predicted and explained a pose.

**Which end first?** Pick a [sliding guide](../../../../examples/annie/rounding/Inlet.limo) on a copy. Hold a small box end first. Point along the direction it will travel. Ask “Which two lengths do you still see?” Now turn the box so the long edge has to fit across the gate. Keep the opening the same. Let two people defend different choices.

- Before **Six ways**, mark every pose you think can pass a 9 × 21 mm opening. For a hint, cover the dimension pointing through the gate. For **Show me**, pick X with Z across and Y up. The 8 and 20 mm spans each leave 1 mm total. Check which span blocks the other five. Leave the body still and change the camera. Should that alter your answer?
- On a fresh order keep the same 30 × 20 × 8 mm part. Make the opening 21 × 31 mm. Require the part to travel along its shortest edge. Is there a way? Predict first, then compare. With Z going through and Y across, X goes up. A Z pass is possible even though most of the part faces you. Ask about space on the far side.
- For independent transfer use a different rectangular part. Put the narrow side exactly at one limit. Ask for a recommendation and a reason. A zero gap in CAD leaves no room for variation. Count answers after opening the table as supported work. An angled approach, a turn inside and other obstructions each need a separate check.

**Make the result change.** On a separate Strip7 copy, try making Extrude1 5 mm thick. Recheck the two outside spans and the holes after rebuilding. The wide gate now has zero height to spare. What would a 5.5 mm gate do? Record predictions before touching the controls. A revealed diagram is supported practice. Use a fresh object for an independent transfer attempt.

### The wrong parcel

Take two books with the **same cover size**. Set one aside. Give the partner three jobs, in any order. Say “Pick the smallest thing that answers my question.” Let a finger do the talking. Use one book for the first round.

| Job | Entry by touch | What would settle it in CAD? |
| --- | --- | --- |
| I want a ribbon along this one straight side. | Walk one finger from corner to corner. | Pick the edge. Read Length in mm. |
| I want paper to cover the top. | Sweep a palm across the cover. | Pick the face. Area in square mm tells how much surface to cover. You still need the outline to cut an exact piece. |
| I want to send the parcel through a slot. | Lift the parcel as one piece and turn its leading end toward the slot. | Pick Body1, then Inspect. Choose the two sizes across the opening in this pose. |

**The switch.** Lift the first book and slip the second underneath. “Did I spoil your ribbon? Your paper? Your delivery?” Let the learner set a gate with their hands that admits one book but stops two. Check that both covers still line up. A child who measures the end face to settle the door question has a valid shortcut when that face shows both relevant sizes.

**Show me in A2.** After the prediction, pick a broad face on the tile. Ask “What did I pick?” Go back to the task and pick a single border. Ask again. In both cases Body1 lights up because it owns that surface or line. Ask the learner to find a clue that actually changed. Look at the highlight on the tile and the word **Face** or **Edge**. Click empty space. Choose Body1 in the Browser and repeat the question. Choose **Back to task → Inspect**. Find the thickness before closing Measure. None of the picks adds a feature.

**Challenge my rule.** “I got the same area, so I can use the very same paper.” Draw a 6 by 4 rectangle and an 8 by 3 rectangle on a square grid. Count 24 squares on each. Try to cover one with the other without folding, stretching, trimming or piecing it. Ask for one more measurement that would have prevented the mistake. For rectangles that are free to turn, one matching side length and equal positive area would determine the other side.

**Take the words away.** In Top view on the [three-hole guide](../../../../examples/annie/pin-fit-ladder.limo), ask “Which bit would you touch to find out if this pin has room?” Accept pointing. The outside of the guide and the flat top cannot give a hole diameter by themselves. Pick a circular edge. If the learner reads Length, lead a finger around the rim, then draw a trip straight through its center. Look for Radius. Try the other end of the row. “I found a radius of 3.3 mm. Will a 6 mm pin fit on the drawing?” Ask where the missing half is. A diameter of 6.6 leaves 0.6 mm across. A real fit remains a separate test.

**If the ruler is the puzzle.** Draw nine equal spaces between ten marks. Use the same unit for the tile and the door. “Walk from zero to one. That little trip counts as one.” Have the learner cover eight spaces, then cover seven starting at the same mark. Let them point to the overhang.

~~~text
marks    0   1   2   3   4   5   6   7   8   9
roof     |---------------------------|
tile     |-------------------------------|
~~~

- “I count nine!” → “Nine marks, yes. Your finger made eight trips.” Start instead at 2 and end at 7. Count five spaces. A millimeter is a unit of length. This diagram shows the count of spaces. Its size on the page can vary.
- “But I can draw three lines on paper.” → “You can. I meant across, back and up from the paper. Try to stack the pencil outlines.” Point out that the sheet itself has thickness. The mathematical outline has none.
- “Thirty is bigger than seven.” → “Yes. Show me which way the thirty points when we push.” Aim it through the opening. Only 20 across and 8 up face the frame. A shallow box on the other side could make 30 matter again.

**Three doors.** Use doors A, B and C in any order. Cover D for now. If drawing your own, use one large square per millimeter throughout. Align bottoms, center horizontally, and keep the tile flat. For a measuring challenge give only the sizes. Use a thin wall with clear space beyond. Slide straight in, short edge leading. Shuffle the doors. Ask “Show me a place it will bump, or a little light where it gets through.”

| Door width × height in mm | What settles it | If the learner wants to change the rules |
|---|---|---|
| 21 × 7 | Top catches by 1 | Turning onto a different face cannot make the shortest extent smaller than 8. Raise the roof or thin the tile. |
| 19 × 9 | Height clears, width is short by 1 overall | Even sliding against one side leaves 1 sticking out on the other. Change the width or the opening. |
| 21 × 9 | 1 spare across and 1 above | Lead with the 30 edge and the same door now fails. Celebrate a successful turn back. |

**“I’ll turn it sideways.”** “Let’s find a door where your idea wins.” Give a 9 wide by 21 high opening. Roll the tile onto the long edge, leading with a face now 8 wide by 20 high. Ask the child to draw which way is up. This move changes the part’s pose. Orbiting the camera leaves that job undone.

**“What about exactly 20 by 8?”** The ideal rectangles match edge to edge. There is zero spare room. If “fits” means positive clearance, it fails. If it means no overlap in an exact drawing, it meets that test. Agree on the meaning before scoring. Save the physical question for C1.

## A2i

**The corner that got away.** Follow A2 or start with the [two cases](../output/pdf/the-corner-that-got-away.pdf). Let an adult trace or cut the rectangles. Keep each case flat. First hold the paper frame and the case side by side. Can you get it through if you turn it **before** you enter? Now the delivery says “Turn it while you’re **inside**.” Ask what has changed.

**Point or act.** “Will you be my stop sign? Tap the corner when you want me to stop.” Keep the centers together. Turn A through a right angle, slowly. The small dot marks a corner to follow. Accept a gesture, a traced path or “too close to tell.” The protrusion at each wall is about one millimeter on this enlarged paper. Cutting and centering errors can hide it. Use that doubt as a reason to try CAD.

**Predict first.** Let the learner choose any three places to look. If they pick flat, halfway and upright, all three clear. If they already suspect trouble, ask them to mark the first wall they expect the case to cross. Resist revealing the angle. If they are stuck, trace a corner with a finger. Next, hold a strip from one corner to the opposite one. Finally, ask when it lies straight across the frame. Record the first hint used.

**Show me.** On FitCoupon select Body1 in Browser. Measure → Gate → X. Enter 21 for each side. Check → Turn inside. A 20 by 8 case needs about 19.799 mm in each direction at 45°. Choose Widest. At about 21.8° the opposite corners stretch 21.540659 mm across. Tallest finds the same span at about 68.2°. The diagonal is fixed. When it points across, moving away from one wall makes the other end stick out farther. Back to the gate. Try 22 wide by 21 high. What still catches? With 22 both ways there is about 0.459 mm total at the tightest angle, half that per side if centered.

**Different delivery.** Before offering another hint, give the partner case B and its opening. Let them choose what to check on Strip7 along X. At 12.5 mm the 11.6 by 4 end clears throughout. At 12 mm it fits at both ends but its 12.270289 mm diagonal prevents the turn. “It’s smaller so it fits” misses the change in the gate. Ask what information a delivery note needs. Record a supported attempt separately from an independent one.

**Push back.** A circular disk inside a square case could turn after unpacking. A failed box check can be inconclusive about the solid itself. Trace the real corners, allow for the packaging thickness and variation, then check the approach outside the gate. The preview checks a centered rigid rectangle with the dimensions of the selected body's box. It cannot prove a route for an assembly.

## A2e

[Did the hole shrink?](../output/pdf/did-the-hole-shrink.pdf) · [Editable card](../sheets/A2e.svg) · [Latch](../../../../examples/annie/print/Latch.limo) · [Corner](../../../../examples/annie/print/Corner.limo)

**Let the view fool you first.** In Measure, pick a round rim on Latch. Open the book by the orientation dial. Ask “Can you make the Narrow bar disappear while the diameter stays put?” Point to a view before choosing **Try Top** or **Try Front**. Ask what a pin would feel. Close the guide. Choose a different angle in Measure, then go back to **My view**. For a fresh challenge, find two separated faces. If the ends of the shortest line line up on paper, is there room between the faces? Let the learner choose another view to settle it. Check Minimum. A pair of holes needs a separate centre reading.

**Decision.** Should we change a hole because it looks narrow? Try this after A1 or with a partner who can pick the rim. “I saw it get skinny too. What would convince us the part changed?” Leave room for “it depends what goes in there.”

**At five.** Hold the card still. Let a partner move until the dots nearly meet in the picture. Swap jobs. A learner can answer by moving their head, pointing to both dots or stopping the partner from folding the card. Try a ring made with fingers if you have no paper. What if the fingers really do squeeze together?

**At eight.** A maker used a picture to order a narrower pin. Open Latch and choose Top. In Measure set Pick to Edges and click the circular edge. Choose Face on. Cover the number while the learner predicts what Tilt 60° will do to the width on the screen and to Diameter. Let them disagree about which direction gets shorter. Record the first prediction before offering help.

**If they are unsure.** Ask what moved. Next let them hold a finger against the rim of a round lid while a partner looks from one side. For a wrong pick, ask what Area measures. Clear the face and try Edges. If a point is highlighted, try Use whole rim. Could a radius reading be half the number they expected?

**Show me.** Alternate Face on and Tilt 60° without changing the pick. The model reads Ø8 mm both ways. Choose Back. A learner who says “the number never changes” has a reasonable explanation to test. It matters whether we changed the view, the selected edge or the actual part.

**Different order.** In New problem compare the top rims on Corner and Latch. Zoom until the pictures look alike. Ask which entrance is wider than a 7 mm pin before helping with Measure. Corner reads Ø6 mm and Latch Ø8 mm. Latch has 1 mm extra across the diameter. A centered pin gets half on each side. Try an 8 mm pin with a requirement for positive space. Neither works. A clear entrance alone says nothing about a floor farther in, a bent pin or a real print. Ask how to check the other end.

**Try a different job.** Hand over the same two plates. “The shop has one strip that goes all the way around Corner. Can we reuse it on Latch?” Let a partner ask where the strip goes. Trace the outside with string. In Measure choose Geometry and click the flat top. Hover over Outside. Both need 200 mm. Now the customer wants to line the hole too. Compare Inner rims. The extra 18.85 mm for Corner falls about 6.28 mm short on Latch. A learner who disagrees may be allowing for a seam. Ask them to mark it.

Use R1 to separate watching a demonstration, repeating with a hint and independently asking to measure a different part. If you named the row to read, give a fresh challenge before recording independent transfer.

## A2b

### Whose number is it?

Try this after A2 or with a partner who can drive Measure. Bring a scrap of string, a paper disk and a copy of the [coupon](../../../../examples/annie/print-fit.limo). The disk can be any size. The screen has its own numbers. Start in Top with Annie on and Creative off. Use the everyday workbench. Leave the guided lesson closed.

**First promise.** “I want a strip around a circle and a rod that goes across it. Can I use the same number for both?” Let the learner choose one job first. Invite them to point before touching a control.

**Show me.** Put one end of the string at the center of the disk. Reach the rim. Walk the same distance again on the other side of the center. Put a second piece around the edge. Now choose the circle around the opening on the coupon. In **Ask here** try **My pick**, then **Measure pick**. Show the radius beside the full length. Which trip did each number describe? Close Measure.

**Switch the target without changing the part.** Pick the broad flat face beside the opening. Choose **Ask here** again. The learner may expect every number on the screen to describe the face now. “Could we have two true answers about two different things?” Toggle **My pick** and **Last measure**. Have the learner point to the target of each answer. Only the earlier rim reading used Measure. Hand control back before choosing what to measure next.

| If the learner says | Try this next | Look for |
|---|---|---|
| “It says Body1 so it’s all of it.” | Touch just one edge. Ask whether the name belongs to the edge or its owner. | A border traced with string, a patch covered with paper, a whole solid picked in the Browser. |
| “The big number is the rod.” | Unwrap the string. “Can I fit this straight across the circle?” | The learner chooses two opposite ends with the center on the way. |
| “The flat face is 3.15.” | Ask them to place the start and finish of the 3.15 mm trip. Choose Measure pick on the face. | They attach the old radius to the rim. A flat face has an area in square units. |
| “I changed the size but I know the old number.” | Change Hole1 to 6 mm on a copy. Try Last measure before doing anything else. | They ask to measure again and predict a smaller radius. |

**Try it without reading.** The learner can hold a loop, stretch a line or cover the paper disk. The adult names the units and clicks only where directed. Let the learner correct a deliberate mix-up of the loop and line.

**Stretch.** Inspect [a 6 mm pin](../../../../examples/annie/print/FitPin.limo) and [a wheel with a 6 mm opening](../../../../examples/annie/print/LowWheel.limo) from above. At the same radius, which side of the line has material? What else would you need to know before promising a slide? Try the [second wheel](../../../../examples/annie/print/CartWheel.limo). Ask locally about a 6 mm pin, then change the pin size in the question alone. Find a question the entrance cannot settle.

**Try to fool me.** Draw a circle and let the learner decide if it’s a tunnel, a cup or the end of a post. Accept “turn it over.” Open copies of [B](../../../../examples/annie/guide-ends/GuideB.limo) and [C](../../../../examples/annie/guide-ends/GuideC.limo) from underneath with **−Z**. Have them draw what a slice through the middle might show. On each one choose the lower rim and use **Ask here → Type a question**. “Would an 8 mm axle fit?” Give them two jobs. Point to the sentence that stays true on both parts. Find the clue that changes the answer for a long axle. Check with **+Z** and a section through the center. If they say “Annie says so,” offer to draw the slice incorrectly and let them correct it.

<details>
<summary>Partner check after the learner points</summary>

On the original coupon the rim radius is 3.15 mm, the diameter is 6.3 mm and the length around it is about 19.792 mm. A 6.1 mm pin would leave 0.1 mm per side when centered at this entrance. A 6 mm opening is 0.1 mm too small across for that same pin. An exterior rim on a post gives no evidence of a hole. The low wheel leaves no nominal space around the 6 mm pin. The larger wheel gives 0.15 mm per side at the mouth. An 8 mm axle has the same 0.15 mm of space on either side in B and C when centered. A [capped guide](../../../../examples/annie/guide-ends/GuideB.limo) can still stop a pin. Check the other end, the route and the cooled pair with an adult.

</details>

### A2b · The rim looks squeezed

**A choice before editing.** On a [coupon copy](../../../../examples/annie/print-fit.limo) choose Top. Let the learner pick the circular edge. “If I make this look thinner, should we stop and change the hole?” Wait for their reason. A five-year-old can hold up a paper ring and look at it from two sides. An eight-year-old can draw the shape they expect and write down a diameter before anyone moves the camera.

**Try it.** With Annie on, use **Ask here → Turn this rim**. Let the learner choose **Look straight** and **Tilt 60°** in either order. Point to the pieces of the far wall you can see. **Back to pick** restores the starting angle. Use **Measure pick** on the same edge. The original coupon has a 6.3 mm diameter in both views. Turning the camera does not edit Hole1. A circle on the end of a post can look just as thin.

**If they still want a bigger hole**, ask “Which way did the pin change?” Let them argue for a real reason to enlarge it. If they say the width always stays the same, change Hole1 to 6.5 mm on the copy, then return to Top. The picture can look nearly the same while the number changes. A learner who picked the face can point to the line where it ends before trying again.

**Show me, by request.** Hold the paper ring still. Look through it, then move your head to one side. Point to the angled picture and check the selected edge with Measure together. Record that as a demonstration. Let the learner drive on a second edge for supported practice.

**A different decision.** Give the learner a [pin](../../../../examples/annie/print/FitPin.limo) with the controls handed back. “Can you make the wide end look narrow enough to enter? How could you convince me?” The 24 mm handle can look thin edge-on. Measuring its outer rim rules out a straight entry into the 6.3 mm hole. The 6 mm shaft changes the answer. Ask which end they would try first and what CAD still cannot promise. Count an independent transfer only if they choose the evidence before a hint. Accept a gesture that identifies both rims and the entering end.

### A2c

#### The gap that went missing

**Start after A2 or with a partner who can pick a rim.** Use copies of the [coupon](../../../../examples/annie/print-fit.limo) and [pin](../../../../examples/annie/print/FitPin.limo) in ordinary tabs. In **Help → Annie’s workshop → A2c · Both say six**, use **Print sheet** for the number line and choose **OpeningA**, **OpeningB** or **FitPin** for a fresh editable tab. **Help → Annie’s workshop** returns to the sheet. **Save 3D kit** keeps all the parts together in Annie Cart Shop. The job is to decide whether the pin has any room at the entrance. A rounded number can hide the very difference you are looking for. This is a partner check. Leave the guided CAD job closed.

**Ask before showing the second reading.** “Both of these say six. Would you send them to the printer yet? What else would you want to see?” Give the learner time to disagree. Ask them to point to the two places that must pass each other.

**Try.** In Top view, open Measure. Pick the rim of the coupon away from the seam. Find Diameter. Change Precision to zero decimal places. Repeat for the pin in its tab. Write one number for each. Leave the hole and the pin features alone.

- **If the learner says they are the same size**, cover the digits after the decimal on two paper labels reading 6.000 and 6.300. “What could I be hiding?” Uncover just one more digit on each.
- **If the learner uses Length**, walk a finger around the rim. “That’s the walk around. Which trip would the pin have to fit across?” Wait for them to pick the reading.
- **If they say three places makes the hole wider**, point to the last feature in Design History. Ask which feature owns the hole and how to check its diameter after a real edit. Editing an existing hole can leave the feature count unchanged. Switch Precision back and forth without changing the selection.

**Show me.** With Annie off, use **Help → Find a tool** and search for `secondary units`. Open **Measure precision and units**. Choose **Show me**, then **Check result**. Two marks stay put as the scale gains divisions. Return to the coupon. With Annie on before your own measurement, close Measure and choose **Ask here → Last measure → Explain the digits**. Pick a different face and ask again. Which earlier reading is Annie talking about?

**Check in CAD.** At three places, Diameter should be 6.300 mm on the hole and 6.000 mm on the pin. Selecting Inches as a second unit adds 0.248 in and 0.236 in. A change of display leaves the two model histories alone. Ask which pair of readings the learner would subtract and why. Use the values in the same units and keep extra digits through the subtraction.

**When inches say zero.** On the coupon, choose Inches under Secondary units with Precision at zero. “I see 6 mm and 0 in. Is the hole gone?” Ask which unit is larger. One inch is 25.4 mm. The opening is less than half an inch, so to the nearest whole inch the reading is zero. Let the learner find the first setting where it stops looking like zero. At three places the same rim shows 6.300 mm and 0.248 in. After closing Measure, ask Annie “Why does it say zero inches?” Try a second example on the pin. A 6.000 mm shaft is 0.236 in to three places. Even an exact whole number in one unit can round to zero in another.

**Easier start.** Hide and reveal the labels. Let the learner operate Precision while a partner manages the two tabs. Accept “I need another digit” with a demonstration. No subtraction is required.

**Stretch.** Slide a paper pin all the way to one side of a drawn opening. Where is the whole 0.300 mm now? Centre the pin again. Each side has 0.150 mm of nominal room. Why could a real pair still stick? A physical verdict needs a cooled pair checked with an adult and a record of the print settings.

**Transfer without a hint.** Hand over copies of [Opening A](../../../../examples/annie/rounding/OpeningA.limo) and [Opening B](../../../../examples/annie/rounding/OpeningB.limo) in either order. Leave the pin alone. At zero places both holes read 6 mm. Ask the learner to pick a test, identify the one that can admit the rigid pin on diameter alone, and show both rounded readings again by changing only Precision.

<details>
<summary>What counts as independent evidence?</summary>

To make a fresh pair, edit Hole1 on two separate copies of the coupon. Pick diameters on opposite sides of 6 mm that both round to 6 mm, for example 5.8 mm and 6.2 mm. Swap their order. Ask the learner to show you a way to reverse the decision by changing just one part.

The learner requests a finer reading or checks the two driving dimensions before declaring a fit. They identify 5.900 mm as 0.100 mm too small and 6.100 mm as having 0.100 mm of room across. A child can point to the bigger opening and explain which digit gave it away. Record which hint or action a partner supplied. Finding the answer after seeing **Compare** is supported practice. Use a new pair for an independent check.

</details>

### A2d

#### Which way is X?

**Decide.** A straight link connects two marks on a cart. The order is for the distance between their centres, with no extra length at either end. A partner reads different X and Y steps. Should we ask for a different length? “I’m glad you stopped me. Show me where you started and which way you called forward.”

**Set up.** After a corner pick in A2, or with a partner at the controls, open [QuarterTurn](../../../../examples/annie/frames/QuarterTurn.limo) from **Help → Annie’s workshop → A2d → QuarterTurn**. Choose **Top**, then **Fit**. Put [the sheet](../sheets/A2d.svg) next to the model. A is the upper left corner of the lower plate. B is the lower right corner of the upper plate. Both are on top. Ask for a prediction before opening Measure. A learner who asks “Which two dots?” or “Which arrows?” has identified missing information.

**Try with your hands.** At five, hold two fingertips still on the marks. Let a partner turn a paper arrow a quarter turn. Has either fingertip moved? Accept pointing to the same piece of string, or ask for a way to prove the string is now too short. At eight, mark the two steps in each set of arrows, including any step that goes backwards. Let the learner choose a check that could overturn their answer.

**Try in CAD.** Choose **Measure → Vertices**. Pick A, then B. In **XYZ delta**, try **Global**, then **Selection 2**. Record Minimum distance and both signed changes. Selection 2 uses the second part’s own arrows. A drawing for someone setting stops on that part needs those directions. Someone cutting a straight link needs the span. Which question was the customer asking?

- **If a corner misses**, ask which dot is still marked. Keep the first good corner. If it was the wrong one, choose Clear and start with A.
- **If they add the steps**, run a finger along the dotted path. “Could the link take a shortcut?” Lay the same string straight between the marks.
- **If they just swap the numbers**, point along the upper plate’s positive Y arrow. From A towards B, does the sideways step go with that arrow or against it?
- **If they say it always stays the same**, move a fingertip farther away. Ask which change actually moved an endpoint. Let them disagree about whether a camera turn would count.

**Show me, only on request.** Go back to Global. Trace right, then up. Keeping both marks fixed, turn the paper arrows so positive X points up. In Measure switch to Selection 2. Say “I still need to get to the right, but your Y arrow points left.” Give back the controls. Record the demonstration separately.

<details>
<summary>Partner check, stretch and transfer</summary>

A = (0, 20, 8) and B = (20, 35, 8) mm. Global and Selection 1 give (+20, +15, 0). Selection 2 gives (+15, −20, 0). In both, 20² + 15² = 625, so the straight link is 25 mm. A 35 mm path takes a bend. This checks a distance, without establishing strength, clearance during motion or what fasteners will need.

**Stretch.** Clear, then pick B before A. In Global expect (−20, −15, 0). To keep the upper part’s axes, now choose **Selection 1**. Expect (−15, +20, 0). Does reversing the order always flip both signs if you leave the menu on Selection 2? Explain by pointing at the part that supplies the arrows.

**Independent job.** Close the first study. Give a fresh [TwoStops](../../../../examples/annie/frames/TwoStops.limo) and just the order. “The marks are the bottom right of the left block and the bottom left of the right block, on top in Top view. Does a 20 mm straight link match exactly? Give the steps in the right block’s arrows, too.” Accept “I need a check.” Ask for the prediction first. The second block turns clockwise. From (27, 0, 10) to (36, 12, 10) mm, the global steps are (+9, +12, 0), the second block’s steps (−12, +9, 0). The span is 15 mm. The offered link is 5 mm too long.

Record the prediction, the marks and arrows actually used, any help, the check and the learner’s explanation. Watching earns no credit. Correct after a hint is supported practice. An independent result needs a fresh case, the right endpoints and an explanation or gesture that distinguishes turning arrows from moving a mark. If a partner supplied the method, change the placement on a new copy and retry another time.

</details>

### A2j

#### Which copy will follow?

[Cutout page](../output/pdf/hold-the-mark.pdf) · [Editable cards](../sheets/A2j.svg) · [QuarterTurn](../../../../examples/annie/frames/QuarterTurn.limo) · [TwoStops](../../../../examples/annie/frames/TwoStops.limo)

Start once the learner can point to the same corner after turning the paper. A2d is one way to get there. One grid interval represents 2 mm. The inset dot and square stand for the old and new origins. Their offset is what matters. Keep the arrows parallel to the ones on the page. A partner can hold the marks while the learner directs each move.

**Try a move after the arrow game.** Use a separate QuarterTurn copy. One order asks you to move just the upper plate right by 2 mm. Another asks you to put the reusable part’s origin 2 mm to the right on the part. Will both orders put that plate in the same place? Wait for the prediction. “Hold one finger on the dot. I’ll move the paper. Tell me if I move the wrong thing.” A younger partner can point or slide the paper. An older partner can mark the two corners on a tracing and give a direction for each.

In **Assembly → Structure**, select **Quarter turn**. In **Instance placement**, change X from 20 to 22. Choose **Who moves?** and **Next**. The upper plate shifts right 2 mm. Its sibling stays still. **Reset**. Under **Component coordinate system**, change X from 0 to 2. Try again. The same number in two boxes can be a different instruction. A copy puts the marked point at its placement. Holding the new mark there sends the lower plate left and the upper one down.

If stuck, ask “Where is the dot on the paper?” Then “Whose arrow points up?” To demonstrate, slide the mark on a strip to the right by two squares. Hold the new mark where the old one was. Rotate the setup and repeat. Record a demonstration separately. To check in CAD, apply only the origin edit on the copy. The upper plate’s bottom right top corner B goes from (20, 35, 8) to (20, 33, 8) mm. Measure it and Undo. A trial alone gives no credit.

**Fresh challenge.** On TwoStops, move the shared origin 3 mm along X. Where will the lower left corner of the right block go? Let the learner choose how to check, then ask what would have to be true for “it always moves down” to work. That copy turns clockwise. Its corner goes from (36, 12, 10) to (36, 15, 10) mm. Keep this check separate from the earlier link order. Use a fresh copy for each. For independent transfer record a prediction made before the trial, the corner checked, what actually changed and any help. A correct guess after tracing together is supported practice. Another order for a fresh attempt is to change Y instead of X on the turned copy. Ask which mark would disprove the prediction.

### A2k

#### Can I send the right stop?

[Map and order slip](../output/pdf/send-the-right-stop.pdf) · [Editable sheet](../sheets/A2k.svg) · [TwoStops](../../../../examples/annie/frames/TwoStops.limo) · [QuarterTurn](../../../../examples/annie/frames/QuarterTurn.limo)

**Decision.** Which placed copy belongs in this file? Start once you can match a corner on a top view to a point in the model. Cover the right column and the new order first. “You’re the designer. I asked for a stop with a 27 mm edge. Do you have enough to go on?” Welcome a refusal. If the first answer is A, lay another finger along the highlighted edge on B. If the first answer is B because it looks tall, turn the page. Ask what stayed the same.

At five, let a partner be the picker. Trace two different answers with a finger. Give the extra clue only when asked or after a pause. At eight, ask for a question that would settle it. Accept “which way does it run?” on this map. Ask whether it would still work for two upright copies. A child can ask to see the other drawing, or offer the two endpoints instead.

**Try the order.** Start with both visible in TwoStops. Choose **Top**, **Fit** and **Assembly**. Select Body1. Under **File → Export Selected Body as STEP** the long edge runs from (27, 25, 10) to (0, 25, 10) mm. If the learner thinks the length proves a match, ask which number stays at 61. Cancel and choose Clockwise instead. Either endpoint order works.

**Show me.** Walk a finger from (61, 12, 10) to (61, 39, 10) on the top of the right stop. Only Y changes. The difference is 27 mm. Ask your partner to catch you if you choose All Bodies for a one-piece order. Next copy looks through the list. It never narrows it. Cancel is a complete exercise. No file has to leave this computer.

**A return trip with an adult.** For a new order ask for both pieces. Export both to a new STEP file and import into a blank tab. A single Browser row can contain two shapes. Check both positions and try **Next sample → Measure edge**. Ask what might still be wrong. Removing a hole far from this edge could leave both endpoints in place. One matching sample cannot certify the file. Close Measure, then Undo the import on the practice tab.

**Try to fool the check.** If you exchange QuarterTurn, look through **Next sample** for a closed rim. The two openings have the same diameter. Ask which rim belongs to the plate your partner wanted. **Measure rim** gives an independent reading from the imported edge. In **Ask here**, try **One row?** and **Enough?** A circular edge might also be the end of a post. A section through the middle can distinguish solid from empty space. On a different file, compare to the partner’s drawing. The app has no matching export to rely on.

**Another design.** Withhold the answer in QuarterTurn. Request X 15, Y 10. The lower plate has the requested hole. The upper plate has centre (10, 50) in Top. The diameter is 6.3 mm on both. A correct pick based only on diameter is unresolved. Ask for a way to disprove it. For a stretch, ask whether two holes with the same centre and diameter must be equally deep. What would a section tell you?

Record a demonstration as shown. If you supplied the axis or the copy, record supported practice. For independent transfer keep the new request, first choice, evidence, repair and any hints separate. An adult walkthrough and an automatic match earn no learner credit.

### A2l

#### Can a pin get through?

[Fold and cut out](../output/pdf/can-a-pin-get-through.pdf) · [Editable sheet](../sheets/A2l.svg) · [Dune](../../../../examples/annie/rounding/Dune.limo) · [Cove](../../../../examples/annie/rounding/Cove.limo)

**Before you show the slice.** Start when the learner can follow a circle from one view to another. Fold the lower half of the page behind the top. Both circles are 6.3 mm across. A maker wants a straight 6 mm pin to pass all the way through. “I'd love to say yes. What could we have missed?” Wait. Accept a point, a drawing, a refusal or a different way to check. A yes about the width might be right even if a yes about the journey is wrong. Ask which question they answered.

**Try it together.** Point two fingers towards each other. Stop them a little apart. “What’s between us?” If the learner assumes matching circles prove a tunnel, sketch two cups with their bottoms touching. If they expect the pin to stick because it looks tight, trace just the path of its centre. Unfold. An adult can cut out the pin. Use it only on the enlarged slices. Slide it in from either end. The paper margin is tiny. Listen for a reason rather than judging how neatly someone cut.

**Show me.** Open a practice copy of Dune. Under Check choose Section Analysis. Use XZ, Offset Y 10 mm and the diagram. Ask the learner to point to the first thing a pin coming down would touch. Hole1 starts at Z 8 and cuts down 3. Hole2 starts at Z 0 and cuts up 3. Slice 1 has material from 3 to 5 mm. Check in Design History. Cove is slice 2. Change the slice to Y 2. Both now look solid. “What did we move?” Bring it back to Y 10. Closing the section leaves both holes alone.

**Try the exchange.** With a partner, export one plate as STEP to a fresh name. Import it in a new design. Choose Next sample, Measure rim, Close, then Section. At X 15 both read Ø6.3 mm. Only Dune has a bar across the centre line. Close and use Ask here → In the cut if Annie is on. A second piece on that line also counts. The sampled line cannot certify the entire opening. For a tilted rim check the cut direction before inferring a depth.

**New order.** Hide the answers. “Let the pin go at least 2 mm in. Stop it before 4 mm. Which plate do you want?” Name the entry face. Dune now works in ideal geometry, Cove gives no stop. If the learner reused the earlier choice, ask where the end rests. For a fresh check with no hints, open [Shoal](../../../../examples/annie/rounding/Shoal.limo) or draw an 11 mm thick block with 2 mm and 5 mm pockets on the same axis. A partner needs a stop between 4 and 6 mm. Which end goes first? Only the 5 mm end works. A 4 mm web remains. In the returned STEP, try **Trace wall** on each opening. Start at Z 0 to reach the floor at Z 5. From Z 11 the other floor is at Z 9. **Section** measures the 4 mm between the floors. Ask which of 2, 4 or 5 tells us how far this end of the pin can travel. Reverse the block to disprove the rule that either end will do.

**Record it.** Separate watching, trying with a hint and independently choosing an entry on the new block. Record the first prediction, reason, help needed and the check that changed a mind. Neither a revealed answer nor a correct guess establishes transfer. A printed fit needs a separate supervised trial with material, printer, setup, orientation and result.

### A2m

#### Which one do we send?

[Fold and cut out](../output/pdf/which-one-do-we-send.pdf) · [Editable sheet](../sheets/A2m.svg) · [Cove](../../../../examples/annie/rounding/Cove.limo) · [Lagoon](../../../../examples/annie/rounding/Lagoon.limo) · [Dune](../../../../examples/annie/rounding/Dune.limo)

**The decision.** Start when a learner can point to a round edge. Fold the new order out of sight and keep the strips handy. “I changed the hole. That tells us which is newer. Does it tell us which to send?” Wait for a question. Offer the 6 mm rod and ask for the sliding plate with less sideways movement. Assume straight, round, smooth parts at the sizes drawn. A learner who objects that a print might stick has spotted a real uncertainty. Ask what we could decide today in CAD.

**Point or act.** Move a pencil inside a loosely cupped hand. Can it still move sideways if the hand closes a little? An adult cuts the strips. Rest the top edge of the 6 mm strip on the green line. A corner sticking out of the circle is fine. We only compare widths along the line. Slide the strip from touching the left end to touching the right. A partner may move it where the learner points. Reverse the sheets or swap the tab order if “left one” seems to be doing all the work.

**Make a prediction.** Keep the strips hidden this time. If “either” means the rod passes, agree and ask about wiggle. If “biggest is best” means motion, ask which motion we want. If someone picks the smallest hole, ask whether a 5.9 mm hole would be even better. When a learner wants to send neither, ask what promise they are unwilling to make. Let them propose another size and a check.

**On the workbook.** Read steps offers the plates, then **Tightest** keeps the same choice and changes the two sizes. Ask the learner which way each size should move before trying it. New problem pairs [Reef](../../../../examples/annie/rounding/Reef.limo) with Lagoon on a 7 mm rod. The gap is across the full width. Ask what happens to the two side gaps when the rod slides to one wall. The page checks only the widths from the example files. An edit in another tab needs a fresh check in Measure.

**Move the same rod on the part.** In a copy of Reef, pick the inside rim in Measure. Choose Pin gap. Enter 7 mm and leave both ± values at zero. A partner can point to the two slivers of space. Before **Check gaps**, predict one side. Before **Touch wall**, predict the opposite side. The pink outline moves 0.1 mm and leaves 0.2 mm opposite contact. If someone says the hole grew, choose **Centre pin** and ask them to track the gold edge. A larger pin, a smaller hole and an off-center pin all shrink one gap. Which ones change the total? Set the hole variation to 0.15 mm and the pin variation to 0.1 mm. One drawing cannot show every possible pair. Read the limits instead.

**A third offer.** Give a partner three slips marked File, Work and Trial. Save a disposable Cove at 6.3 mm. Apply 7.5 mm in the working tab. Without saving again, choose File → Duplicate current. Predict the two readings before touching Trial. Change only Trial to 7.2 mm. “Which one would you keep for a 7 mm rod if you wanted the least play?” Let a partner point, sketch or change the order. Keep all three slips face down until you have a reason. Use the number beside + to find the working tab by its file and unsaved mark. Open saved copy there. The original may now be out of sight. “Would moving back one tab always find it?” Let the learner pick a slip first, then use Open documents to check. Measure each opening. Ask what would happen if you saved the working tab over the original now. Use fresh names for the alternatives.

**A challenge.** A 7.2 mm through hole leaves just 0.1 mm per side around a centered 7 mm rod. Suppose the hole can be 0.15 mm small and the rod 0.1 mm large. Does the order still work? At those limits the 7.05 mm opening is 0.05 mm smaller than the 7.1 mm rod. If someone suggests pushing it to one side, slide the strip until that side lines up. What sticks out at the other edge? Try the same limits on 7.5 mm. There is now 0.25 mm total clearance at the tightest pair. Decide whether that much play is acceptable. These limits are a proposal. They do not establish what a printer will make.

**A third size.** Choose **See answer**. A guide should slide without rattling too much. For this order the total gap must be at least 0.10 mm and at most 0.60 mm, including both ends. Keep the 7 mm rod. Assume the hole can vary by ±0.15 mm and the rod by ±0.10 mm. Let the learner choose a hole before checking. “Show me which end worries you.” A partner can move the proposed size in 0.05 mm steps. Point to the space between the two marks. Does the whole colored bar fit inside? Ask what the bar means before interpreting the result.

- If the proposal is Reef, pair a small hole with a big rod. At 7.05 against 7.10 the opening lacks 0.05 mm even before allowing room to slide.
- If it is Lagoon, try a big hole and a small rod. 7.65 minus 6.90 gives 0.75 mm of play. Passing the tight check alone can mislead.
- If someone picks the middle by eye, ask for one check that could disprove the choice. With [Inlet](../../../../examples/annie/rounding/Inlet.limo) at 7.35 mm, 7.20 minus 7.10 gives 0.10 and 7.50 minus 6.90 gives 0.60. Open its copy and use **Measure → Pin gap** to verify. A proposal that changes another dimension deserves a separate check.

**Change the promise.** No one has promised the printer holds those limits. What if the hole varies by ±0.20 mm? Try it on Inlet without changing the rod. The range now runs from 0.05 to 0.65 mm. Enlarging the hole helps one end and hurts the other. The total spread is 0.60 mm, wider than the allowed 0.50. Moving that whole range cannot make it fit. Listen for a request to control variation, change the job or measure some samples. Record a supported solution if the learner saw the bar or this calculation before predicting.

**Try a different job before sharing the answer.** A 7 mm pin still varies by ±0.10 mm. A new guide has to leave 0.20 to 0.70 mm across, including both ends. The shop can now hold the hole to ±0.10 mm. Is the 7.35 mm opening on Inlet still a good choice? Would changing the diameter help this time? A partner can slide a strip of paper between two marks or argue for checking the process first.

- In **Pin gap** check the 7 mm pin with both ± values at 0.10. Choose **Gap rule** and enter the new limits. Ask for a prediction before **Compare**. The 0.15 mm tight end misses. Keep the same pin and choose **Size hole**. Try a diameter, then change just one assumption. **History** goes to the measured part. The trial leaves the hole alone.
- Any nominal diameter from 7.40 through 7.50 mm works on paper. At 7.45, subtract 7.10 from 7.35 and 6.90 from 7.55. You get 0.25 and 0.65 mm. 7.50 also passes. Ask what would happen at 7.55 before giving a hint. Can you make a case for leaving some room at both limits?
- **Challenge the edit.** Keep the 7.45 plan. In History compare the setting with the plan. Try a rebuild at 7.55 on purpose. “The computer says it rebuilt. Would you send it?” Let the learner point to the 0.75 end or demonstrate wobble. Hide the trial and try a change they choose. If they choose the planned width, **Use Ø7.45 mm from Measure** fills it in. Ask what changed on the part. Only the field and preview have changed. Choose **Try rebuild** to check the completed opening. After OK on a copy, measure the finished rim and check the gap again. Ask which assumption is still untested.
- **Switch roles.** “I want to make the hole as wide as I can, so the pin always fits. What might I be missing?” Let a partner hold a pencil and move a paper ring sideways, or choose which end of the gap range to check. If the learner agrees with the wide hole, ask what job might allow that much play. Try that job by raising only the largest allowed gap to 0.80 mm. Predict again. The very same Ø7.55 rebuild now meets both limits. The drawing stayed the same and the job changed.
- For an independent attempt, hide these notes and the tool result until the learner has made a choice and a check. Record the prediction separately from a revision after **Try hole**. A successful trial on screen says nothing about a particular printer’s ability to repeat those sizes.

**Show me.** In A2m open a practice copy of Cove. With a partner, save it under a fresh practice name. Keep the example untouched. In Design History edit Hole1 from 6.3 to 7.5 mm and Apply. Before saving again, choose File → Open saved copy. The other tab keeps the larger hole. Choose Compare near the history arrows and Find step. Both histories still have three steps. Measure the same circular edge in both. If file work would interrupt the conversation, open Cove and Lagoon directly from the sheet. These are two ready-made alternatives. Compare appears only for a matching setting that differs when you open a saved copy.

**Explain the gap.** For a 6 mm rod, Cove has 0.3 mm total sideways travel in the model. With centres aligned, half is on each side. Lagoon gives 1.5 mm total and 0.75 mm each side. Ask someone to show both meanings of “space.” If the old version has already been overwritten, the file command can only read what is on disk now. Keep any surviving tab open. Use Save As with a different name before experimenting.

**Change the order.** Unfold. Now the rod is 7 mm. Only Lagoon gives a passage, with 0.5 mm total room. A recommendation that never changes deserves a second look. To try the idea independently, offer a different part. A cable end is 6 mm across. Someone sends a top view of Dune and says the cable will go through. Ask for a decision and a way to settle it. Accept “need more evidence” from one view. In the model a section at Y 10 through X 15 shows a 2 mm web, so neither entrance leads through. Let the learner propose a fix on a separate copy and check from both sides.

**Record separately.** Mark demonstration when the answer was visible, supported practice when someone gave a hint and independent transfer only for a new prediction with a reason and a check before help. Record exact words or gestures, the first wrong turn, what changed the choice and what still needs testing. For a physical claim, record material, printer, setup, orientation and supervised result separately.

### A2n

[Which arm can we use?](../sheets/A2n.svg) · [Order cards](../output/pdf/which-arm-can-we-use.pdf) · [Original crank](../../../../examples/annie/frames/BellCrank.limo)

**Decision.** Start after A2g or a paper turn. A flag has to travel 15 to 16 mm along a curve. Agree on the order before opening any proposed design. “What did the shop ask us to keep?” A new hole can give a lovely arc and miss the pin it needs to fit.

**Point or act.** At five, hold a thumb on P. Trace from one yellow dot to the other. Have a partner hold two fingertips still for fixed pins, or make a square corner with their hands for the fixed stop. Invite a thumbs down for both. A rough thread check is enough to question the drawing.

**Predict on your own.** At eight, hide the other cards and cover the names above the diagrams. Pick one, both or neither. Say which measurement might change your mind. Keep a separate R1 row for the prediction. If the answer is “both go far enough”, ask whether both arms can go on the same pins. If they compare straight lengths, bend thread around each trail. If they disagree about which arc is longer, ask how small a difference their method could settle.

**Show me.** The first order needs A. The second needs B. Both proposed paths fit the travel band. In A, 9.87 × π/2 gives 15.504 mm. In B, 12.5 × 71π/180 gives 15.490 mm. The difference of about 0.014 mm is too small to rank by hand here. Reject both for order 3. The original spacing with the full turn gives 19.635 mm. The upper hole on BellCrank plays the flag. On the two proposed layouts the right hole plays it. Pivot at the left end or the elbow. A wide hole has the same center.

**Build and question it.** In a copy of BellCrank use Top → Measure → Circular rims. Pick elbow then upper hole. In Turn choose 90°, then Target. Enter 15 and 16 mm. After Check, Ask here → Plan arms → Build both proposes two editable studies. Close Measure to see Ideas. Save each separately. With Annie off, choose Show me in the A2n reading steps and open [KeepTurn](../../../../examples/annie/frames/KeepTurn.limo) and [KeepSpacing](../../../../examples/annie/frames/KeepSpacing.limo). Use Top. Pick the left and right rims on the same face. Repeat the calculation or use Turn. Both proposed bores are 1 mm wide. The original holes are 3 mm. Can a 3 mm pin enter either draft? Ask for a new bore and a wall check if that is required. The angle is a proposed operating condition. Neither file installs a stop. The L needs room for the extra drive pin. For a wrong pick check the radius first. The original right pin is 25 mm away. Back out and reselect if needed.

**Two jobs in one turn.** In the new L, before **Check travel**, have a partner put one finger on the flag and one on the drive pin. Move them around the elbow together. “Same turn. Same trip?” Listen for a reason before checking. If they expect equal distances, ask which fingertip stays closer to the elbow. If they expect the big hole to travel farther, repeat with two equal holes. Try **Check travel**. The flag passes. Choose **Both jobs** to keep the flag’s order and give a copy to Hole 3 and choose **Check**. Ask whether missing the flag’s target rules out using that pin to drive the arm.

**Give the drive its own order.** It must travel 7 to 8 mm while the flag still goes 15 to 16. Take a fresh prediction first. The 6.25 mm arm is half as long so the drive travels half as far, about 7.745 mm at 71°. Change the two limits and check it. Now require 8.1 to 9 mm from the drive. Could a longer turn alone rescue both jobs? Even at 16 mm the drive travels only 8. Invite a different drive position. Checking both centers still leaves pin fit and room to swing open.

**A second chance.** “What could we change to make room for the pin without changing the trip?” At five, keep a fingertip on the dot and draw a bigger circle around it. At eight, say which distance will shrink. In **Plan arms → Use rim sizes**, keep the original 3 mm holes. **Build both** now makes new parts. Save them apart from the 1 mm studies. In Top check the two diameters and the spacing. The strip between rims on the bar is 9.87 − 1.5 − 1.5 = 6.87 mm. The L’s extra hole is a proposal. It leaves 6.25 − 3 = 3.25 mm to the elbow rim. Ask whether a nominal 3 mm hole gives a 3 mm pin any room to wiggle. It gives zero nominal side clearance. Try a different pin in Measure before claiming a fit.

**A trip that works and a hole that fails.** On BellCrank use the elbow and upper hole again. Ask for just 3 to 4 mm in a quarter turn. Before trying it, ask “Can we make the trip short enough? Where will the hole go?” Let a child cover one dot with a finger and move the other finger toward it. In **Target → Check → Try radius**, the 2.23 mm spacing gives about 3.503 mm of travel. The two 3 mm holes overlap by 0.77 mm. Point to the missing strip. Would a shorter turn let us keep the original holes? Choose **Original holes**, then **Try 16°**. At 12.5 mm, 16° gives 3.491 mm. Check the second arm’s job before accepting.

**Try a wrong edit.** In a separate copy, change Hole1 to 6.5 mm. Return to the 15 to 16 mm job. A 6.5 mm drive hole at 6.25 mm from that pivot would overlap it by 0.25 mm. **Use rim sizes** explains why it cannot offer both drafts together. **Back to plan** restores the earlier suggestion. That suggestion still needs a pin check. You can ask for a longer drive arm instead.

**Challenge the rule.** Use [WideFlag](../../../../examples/annie/frames/WideFlag.limo). Its top hole is 4 mm across. Keep the elbow as pivot. The center still travels the same distance, but now the bar would have 9.87 − 1.5 − 2 = 6.37 mm between rims. “Subtract one diameter” only worked when both holes were the same size. Ask for a rule that works on both parts. Leave strength and real fit open.

**New order.** Keep the original pins and 90° but ask for 19 to 20 mm. Give only the order and an unmarked copy. A prediction that the original arm works, followed by the upper-hole check, is evidence for this task only. Record a shown plan as a demonstration, a hint or a suggested dimension as supported practice, and only a fresh unaided choice with a check as independent transfer. For a stretch, give the other pin a separate job. Does a shorter turn still work for it?

### A2h

[Stop the flag](../sheets/A2h.svg) · [Printable page](../output/pdf/stop-the-flag.pdf) · [BellCrank](../../../../examples/annie/frames/BellCrank.limo) · [WideFlag](../../../../examples/annie/frames/WideFlag.limo) · [ShortFlag](../../../../examples/annie/frames/ShortFlag.limo)

**Decision.** Start after a learner can keep a pivot still and distinguish a curved path from a shortcut. A flag at the upper hole’s center travels too far. Its trip must be 15 to 16 mm for a quarter turn. Keep the elbow and the right hole fixed. The pin stays centered. This is a question about the point’s path. A loose pin or an arm that strikes a stop is a different problem.

**Point or act.** “I could make the hole bigger. Would that bring the flag closer to my finger?” Let the learner disagree or propose another way. Hold the elbow on the page. Trace each curve with a finger and have a partner lay thread on it. Mark its ends before straightening it against the printed band. Both drawings and the gauge use eight points per millimeter. Paper gives an estimate. A tight call deserves a CAD check.

**Predict before opening the copies.** Draw a dot for the center after widening. If the rim moves, must the dot move? If the learner wants a shorter arm, ask which end they would trim. Removing material beyond the hole can leave its center in the same place. Slowing the turn changes the time. Changing the stopping angle works only if the job permits it.

**Show me.** Take a copy of BellCrank. Look from Top. In Measure choose Circular rims. Pick the elbow and then the upper hole. Try Turn and 90°. Compare Arc with Chord. Under History choose 2. Look for **Rim match · step 7 · Hole3**. The number you picked follows your clicks. The feature name follows the build. Choose Measure to return without editing.

**Hold one thing still.** Let one partner hold a finger on the elbow. The other can change either the stop or the flag position. Before using Target, ask which rule the customer cares about. “Can we stop sooner?” is a good objection. Give the right end a job too. It needs to travel 39 to 40 mm. Can a shorter turn solve both jobs? Use Target with 15 and 16 mm, check the upper hole and try 71°. Switch to the right end and check its own limits. It falls short. Restore 90°. What could you change just for the flag? Leave room for another link or a different layout. Record any use of the suggested angle or radius as support.

**A fresh brief.** Give the flag a 15 to 16 mm order. “The shop can change the angle or make a new arm. What must I ask before picking?” A partner can hold the pins still or hold a paper corner to insist on a quarter turn. After the prediction, try **Ask here → Plan arms → Build both** on the failed 90° check. Save both studies separately. The bar places the second center at 9.87 mm. The L keeps the 12.5 mm spacing and assumes a 71° stop. Each right-hand center travels about 15.5 mm. Neither drawing adds a physical stop or proves a fit on the original mount. What job could the third hole do? If the two pins are already installed 12.5 mm apart and the stop cannot change, reject both. Ask for a different arrangement. Seeing the proposals counts as help.

**If the trial stops.** In that trace choose Edit. Scroll to Position V. On this support zero is at Y 4.5 mm and positive V points toward negative Y. Leave U at −12.5 mm. Try V of +10 mm and choose Try rebuild. The proposed center at Y −5.5 misses the solid. Hide trial, try −10 mm and verify Y 14.5 before applying. If the surface or axis differs, stop and read its own zero and directions. If the wrong hole changed, undo and locate the intended rim again.

<details>
<summary>Check both ends and change the job</summary>

In WideFlag only the upper diameter grew from 3 to 4 mm. The nearest gap shrank from 9.5 to 9 mm. Its center still travels 19.635 mm. In ShortFlag both ends of the 3 mm opening moved from Y 17 to Y 14.5 at X 4.5. Recheck both other holes. The radius from the elbow fell from 12.5 to 10 mm. A quarter turn now gives an arc of 5π mm, about 15.708 mm. The chord of about 14.142 mm would reject a working choice.

**Change the rule.** For 19 to 20 mm of travel, both BellCrank and WideFlag work because the centers match. If the flag also needs a 3 mm opening, only BellCrank of these three meets both CAD dimensions. A fit claim needs physical evidence.

**Fresh challenge.** Cover the copies. Specify 17 to 18 mm of travel at 90°. Ask for a new center and a reason. A radius of 11 mm gives 17.279 mm. Try V of −11 on this same face, then check both ends and measure the turn. Accept any checked alternative that meets the job.

**R1 record.** Keep a partner trace, an edit after hints, and an independent new design separate. Note the first prediction and what evidence changed it. Watching a trial or opening a finished example earns no independent credit.

</details>

### A2g

[Which dot goes farther?](../sheets/A2g.svg) · [Printable crank](../output/pdf/which-dot-goes-farther.pdf) · [BellCrank](../../../../examples/annie/frames/BellCrank.limo) · [Link25](../../../../examples/annie/frames/Link25.limo)

**The job.** A flag needs to travel as far as possible on one quarter turn. Choose a hole for the flag. Start when the learner can keep one point still and follow another. A2f helps with finding centers. Nothing needs to be printed to use the CAD examples.

**Point or act.** “Both dots turn together. I think they go just as far. What do you think?” Invite a tie, an objection or a mark for each stop. A partner can hold the paper elbow while the learner traces. Without paper, turn one outstretched arm while pointing to a wrist and a fingertip. Which took the longer trip?

**Wait for a reason.** If the learner picks A because it points right, turn the whole page. If they say both turn equally, ask what is equal. A quarter turn really is the same angle. Touch the two starting dots, then sweep both paths. If the pivot slips, put it back on P and try again. A straight line between start and finish measures a chord. Our flag follows the curve.

**Show me.** Put the enlarged cutout over the three starting dots. Hold P and turn clockwise until A is below P and B is to its right. In Top on BellCrank, P is the elbow, A the right hole and B the upper hole. Choose Measure → Circular rims. Move the panel left with the arrow in its heading. Pick P then A on the top face. Read Center distance. If you get only a minimum with Edges, you may have picked the seam. Click that edge again and aim a quarter turn along the rim. Switching filters clears both picks. Choose Turn, then pick B. The numbers 1, 2 and 3 follow your picks P, A and B. Ask for a prediction before you press 90°. Reverse puts the turn on the other side. A is 25 mm from P and B is 12.5 mm away. Both turn 90°. A traces twice as much arc. Turning more slowly takes longer along the same path.

**Fresh order.** Choose Pivot to fix A instead. Put the flag at P or B. Ask for a choice and a way to test it before showing the key. Try Link25 too. Can it offer the same choices without another feature? If someone says the longer trip always ends farther from the start, try a full turn with +30°. Both chords are zero. Neither trail is zero. These paths assume a free turn. They cannot tell us if the arm hits anything.

<details>
<summary>Check the new pivot and design a different crank</summary>

From A, P is 25 mm away. B is about 27.951 mm away on the diagonal. B travels farther this time. Measuring the two arm lengths along the L would give 37.5 mm. Ask where a straight thread from A to B would go. For a different decision, move the flag to the hole that travels **less** when there is little room. The arm itself still swings. A shorter flag path alone cannot prove clearance.

**Design from your own points.** With Annie on, choose two vertices in Measure and close it. Choose Ask here → Last measure → Compare links → Build in Creative. The current offer is for straight spans from 4 through 500 mm. Open each idea, save it separately and return with Back to source. Try the A2f gap on StepStand. Its 5 mm spacing produces a 2.5 mm short arm. Pin diameter, mounting, strength and swept clearance need their own decisions. Check the printed part only with adult supervision and record the actual setup and result.

**Record on R1.** Separate a partner’s demonstration from a prompted trace. Save an independent result only for a new pivot or design when the learner predicts, chooses a check and explains the outcome without that help. A generated draft is a proposal.

</details>

### A2f

[Will the link reach?](../sheets/A2f.svg) · [Print one sheet](../output/pdf/will-the-link-reach.pdf) · [StepStand](../../../../examples/annie/StepStand.limo) · [PostEast](../../../../examples/annie/frames/PostEast.limo) · [PostWest](../../../../examples/annie/frames/PostWest.limo)

**What to order.** The link is stiff. Its two end dots must meet two marked corners at once. Order by distance between the dots. Leave space for its ends and any mounting hardware as a separate design question. Start when the learner can find the same corner in two views. A1 or A2e can help. A2d can come before or after.

**Point or act.** Cover the front picture. “I can join the dots with this short strip. Would you send it?” Let the learner point, move a finger or say that something is missing. An adult can cut the strips and open the two peepholes. Use one sheet so both pieces and pictures have the same enlargement. A finger span works too. Reveal the second view. Try the same strip on both. Which end would miss?

**Wait for a prediction.** Ask for an order and a reason before opening Measure. “If I slide the strip up to reach the higher dot, what happens at the other end?” If they choose 7, let them trace four across and three up. Ask where a stiff strip can bend. If they choose 5 because the longer one always works, save that rule for the next order. If they measure the paper in millimeters, compare the dots with a paper link instead. The sheet is enlarged.

**Show me.** On a copy of StepStand use Top → Measure → Vertices. At the front of the gap pick (13, 0, 5) and (17, 0, 8) mm. Plan shows 4 mm in global XY. Link shows 5 mm from point to point. Rise is 3 mm. Back restores the earlier view. A missed second pick keeps the first. Click a wrong corner again to remove it. The line checks the distance only. A strip with real thickness might hit the stand.

**Disagree with the first order.** Hide the strips. Open [Pier](../../../../examples/annie/Pier.limo) beside StepStand. They’re both 30 × 18 × 8 mm. “Can we use the same link? What would make it miss?” Let the learner choose a view and two points before helping. On Pier the inner corners are (13, 0, 8) and (17, 0, 8) mm. The 5 mm link overshoots. A 4 mm link now reaches. Let them try swapping the parts without changing the order. If they trust the overall height, ask which pad sets it. To make this change on a fresh StepStand, edit Extrude2 from 5 to 8 mm. Keep the original file and use Open saved copy to check which step changed. Return to your edit and Undo. Record a first prediction separately from a choice made after seeing the other stand.

**Turn the same piece.** In Read steps, choose Side, then a link. Try Flat, Aim and Up. Start with a prediction. Ask the learner to show the gap between the hole and the dot. Turning can fix a bad direction. A short link still misses when aimed directly at the dot.

**New order.** Hide this key. Both plans say 20 mm. “Can we use one order for both? What do you want to see?” A request for another view is a useful decision. In Top on each post assembly use Fit. Find the bottom right of the left top and the bottom left of the right top. Let the learner look from the side before deciding between 20, 25 or neither. Ask for a separate reason for each. Reopen Measure to check.

<details>
<summary>Partner check and a harder order</summary>

PostEast goes from (27, 0, 10) to (39, 16, 10) mm. Its 12 and 16 mm steps give 20 mm with no rise. PostWest ends at (39, 16, 25). Its equal plan span and 15 mm rise give 25 mm. A 25 mm link overshoots on East. A 20 mm link falls short on West. A rotated block can change the signed local steps without changing either order.

**Stretch.** Raise just the second mark by another 1 mm on paper. Can either stock link still join the dots exactly? Raising both marks by the same amount leaves both orders alone. Now try [HighPad](../../../../examples/annie/HighPad.limo). Does either paper link still work? With 4 across and 5 up, the link must exceed 5 mm. Measure gives about 6.403 mm. A learner can reject both pieces without calculating the length.

**Record on R1.** Keep the first gesture, the missing information requested, the view and the decision after checking. A partner showing the slant is a demonstration. Repeating after a prompt is supported practice. Count independent transfer only on a fresh order when the learner chooses the evidence, predicts, checks and explains without the partner supplying the method. Keep any objection about mounting or clearance alongside the distance result.

</details>
