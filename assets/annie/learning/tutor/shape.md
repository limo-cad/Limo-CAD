# Make a promise about the shape

[Choose a question](README.md) · [Workshop and CAD checks](../../../../docs/agentic/annie-workshop.md#b--designing-parts)

## B1

[B1 · page 4](../sheets/B1.svg) · Keep the same edge on the floor. If the learner draws 16 but widens the foot, lay a finger on the first edge that crossed the tracing.

**Start from a blank tab.** Try **Help → Find a tool → first sketch** with Annie off. A child can trace the foot in the air, then lift a palm to show the missing size. An independent designer can build the block. In a blank millimetre tab choose **Create Sketch → XY · Top → Rectangle**. Click the origin and move up and right. Set Width to 30 and Height to 20. Finish the rectangle, then Finish sketch. Point to Bodies. Why is it empty? Choose Extrude and pick inside. If the panel covers the outline, use Move left. Choose Create Body, scroll to Distance, enter 8 mm and choose OK. Check that the top is above the start. A closed boundary marks out an area. The pull makes a solid.

**Try the second stop in the lesson.** When Annie asks about FrontFoot, the tall tile is still on screen. Let the learner point to a dimension or make a prediction. Choose **Open a copy** to put the second stop in a new tab. Compare the front edges, then try the change. Return to the tile’s tab for the question. If you showed them which step to edit, record that help.

**Try to catch my mistake.** “I can make any block taller by making its pull longer.” Compare [FlatFoot](../../../../examples/annie/first-block/FlatFoot.limo) with [FrontFoot](../../../../examples/annie/first-block/FrontFoot.limo). Both have a corner at the origin and reach X 30, Y 20, Z 8 mm. Hide the names. Pick a face to put on a table, then agree that Z points up. Offer one file at a time. Count a move you supplied as a demonstration. After a hint, record supported practice. Keep the second file for an independent prediction if you have not given away its rule.

**Ask on a block you made.** In a finished, visible block with one origin sketch and one pull, turn on Annie and choose **Ask here → History → Make taller?** Let the learner point before picking **The sketch** or **The pull**. If they pick the other step, trace where it would move a face before trying again. **Open sketch** or **Open Extrude** brings up the real editor. To look without changing anything, use **Cancel** in Extrude or **Finish sketch** without editing. To try an edit on a copy, first mark the bottom and top levels. A taller solid can grow down through the table. Recheck both levels and the entire footprint after the edit. Count a retry after Annie’s hint as supported practice.

**Check the footprint as well as the height.** On FrontFoot, try a pull of 16 mm. The perfectly valid solid now measures 30 × 16 × 8. Where is the uncovered strip? Undo, edit Sketch1 and change its vertical 8 to 16. Finish and verify one 30 × 20 × 16 solid. If you build this from scratch, draw the 30 × 8 front on XZ. Flip the 20 mm pull toward positive Y. A reversed pull can give the right three lengths while missing the traced floor entirely. Use the origin and Top view to check which side was filled.

**A different commission.** Return to a fresh FrontFoot. A shelf needs 24 mm of depth with its front unchanged. Ask which input covers the extra 4 mm and which two dimensions must stay put. Check the full X, Y and Z spans of 30, 24 and 8 mm. If someone proposes sketching the side instead, let them show exactly where the 24 belongs. Record the explanation before showing either solution.

**The bridge builder.** Trace one rectangular block on a sheet. “My bridge needs a taller support. The foot has to stay inside this line.” Give the learner two matching blocks. Try putting them beside each other yourself. “I used two. What did I break?” Let them correct you. If they stand the block on end, try it. “Taller and inside my line. You solved it. The builder just brought two more measurements.” Draw a roof line exactly two flat blocks high. “Now the foot must cover my whole tracing, and the top must just touch this roof.” Test the upright block against the new job. Draw the end of the stack. On the CAD tile ask them to point along the pull before editing. Call the flat drawing a *sketch* and the straight pull an *extrusion*.

**If they ask for the whole move.** “Eight high, then another eight on top. My finger is at sixteen. I’d change Extrude1 to 16 mm.” Trace the first block again under the stack. Invite them to check a size you could accidentally have changed. The goal is one 30 × 20 × 16 solid. A stack with a seam models the size. Two loose parts could still slip apart. A single solid has no such joint.

| Learner | Annie | Next decision |
|---|---|---|
| “Double means type a two.” | “Two tells us how many copies of the height. Each is eight. Let's count the jumps.” | Draw 0 → 8 → 16. Ask where two jumps of **five** would end. If they find 10, let them return to 8. |
| “I made 16. Done.” | “I once made the right height and covered the bolt holes beside it. Can we check the feet?” | Compare an imagined 60 × 40 × 16 enlargement with the traced footprint. It meets one requirement and fails two. |
| “Can I pull the other way?” | “Yes, if there’s room on that side. Two blocks can have the same height and start on opposite sides of the table.” | On paper shade above the start line, then below it. Ask which would run into a floor beneath the line. |
| “Twice as tall needs twice as much plastic?” | “A solid block with the same base has twice the volume. A printer may leave spaces inside.” | In CAD the base is 600 mm² and 8→16 gives 4,800→9,600 mm³. A slicer estimate needs walls, top, bottom, infill and supports. |

**“Twice as big means two blocks, right?”** “Twice as **high**, yes. Let’s try twice as long and wide as well.” Make two rows of two blocks. That floor has four copies of the original area. Add a second layer. Eight blocks fill the new volume. Compare a ruler along one edge (mm), paper over the base (mm²) and blocks filling space (mm³). A learner who asks which size to double has spotted the ambiguity.

**New job, new evidence.** On the B1 sheet, cover the answer and mark X 0 and X 34. Open [BridgeEnd](../../../../examples/annie/first-block/BridgeEnd.limo) from the last step. “This time I want to reach across. My bridge must start here and just reach that mark. What would you keep?” A younger builder can cup one hand around the end while moving the other along X. An independent builder can try the edit in a copy. Wait for a prediction before offering **Ask here → Reach across?** If that choice is absent, type “How do I make this longer?” locally. Record any help.

**Check after they try.** The YZ sketch draws the end. Changing the pull from 30 to 34 should give one solid from (0, 0, 0) to (34, 20, 8) mm. A 34 mm pull in the opposite direction still leaves the gap. Use Top view and the origin to catch that. Then try the same job on FlatFoot. Can the same pull solve it? Neither model tells us how much weight a real bridge can carry.

**Reverse the job.** Draw two bridge supports whose far edges are 34 mm apart. The old deck covers 30 mm along X. “Cover both outer marks. Keep the deck 8 mm thick and 20 mm from front to back.” On a new sketch let the child choose the rectangle length. 34 reaches both if aligned, more gives overhang if allowed. Pull 8. Check both marks and the thickness. A longer pull from the same horizontal outline cannot reach the marks.

**If they invent a different route.** Drawing the end face 20 by 8 on a vertical plane and pulling 34 along the span also works. Ask what that changes about the next length edit. “Always edit Sketch for width” is as brittle as “always edit Extrude.” Identify the starting plane and the pull direction.

## B2

[B2 · page 5](../sheets/B2.svg) · Cover the rules until the child asks how the twins were made. A change to the rule is a design decision worth explaining.

**Test the second lid.** At the follow-up choose **Open a copy** for Sample 1. Predict before opening the sketch. Change the front from 25 to 27 mm and finish the sketch. Compare the 27 × 25 top with the 27 × 27 top on the lesson tab. Ask which one you would put in a cupboard with only 26 mm of room from front to back. Check where the front sits before promising the door will shut.

**Who told the second side to move?** Offer two identical paper squares. “I need one square lid and one shelf. Next month both get wider. My cupboard door still has to close.” Fold a sheet upright behind the shelf. Mark the front line and hinge a paper door there. Give the shelf 26 units of room between the two. If they pull the shelf forward, try shutting the door. Accept “I can't tell them apart.” The shapes tell us about today. The job tells us what rule to choose.

**Act it out.** One hand points along the front edge, the other along the side. The child gives one strip of paper to the first hand. Under the first rule the other hand copies that length. Under the second rule each hand keeps its own strip. Make the first strip longer and freeze before moving the second hand. Let the child direct. Now inspect the two 25 mm sketches for an **Equal** relation or two separate driving dimensions. Name a *constraint* as a promise the sketch tries to keep during an edit.

**A conversation worth having**

> “Both say twenty-five. That means equal.”
>
> “They are equal today. I’m asking who gets tomorrow’s message when we change this one.”
>
> “But it says zero left to move.”
>
> “Right. The sketch can’t wiggle freely now. We can still edit a number that holds it there.”
>
> “Then how do I know?”
>
> “Find the rule between the two edges, or find two separate orders. I’ll change one on a copy when you’re ready.”

With Equal, changing 25 to 27 gives a 27 × 27 lid. Separate drivers give a 27 × 25 shelf, 10 high in both cases. A depth stop at 26 rejects the lid as a shelf. If they ask why anyone would want a loose sketch, let them move a side while choosing a size, then set the chosen size and check it. Zero free motion tells us nothing about whether we picked a useful rule.

**“Would four equal sticks have to make a square?”** Hold four equal strips together at the ends. Let a corner lean. Test it against the corner of a page. Nothing changed length. The sketch already had a rectangle’s right angles before we asked adjacent edges to match. Equal alone also permits a slanted rhombus. Return to the geometry when the learner says all the sizes look right but the corners look wrong.

**If a rule refuses.** A square with adjacent sides linked cannot satisfy both 27 and 25. Sketch the corner. Let the child decide which promise to retire. For a square, keep Equal and one size. For this shelf remove the link before setting independent depth. A measurement that only reports length cannot drive the other side. If the actual error names another relation, follow it.

**New job.** “A photo frame has to fit a picture twice as wide as it is tall. Should both sides copy each other?” A learner can arrange two identical strips end to end across and one up. If the height goes from 10 to 12, width should go from 20 to 24. Neither Equal nor two forgotten numbers keeps the ratio. Express the rule in words or a drawing. Check both sizes after editing. A proposed link must actually be present before claiming automatic updates.

### Try it without a lesson running

**The two shelves.** After a builder can change one dimension, try [Alder and Willow](../../../../examples/annie/cupboard/README.md#two-shelves-that-look-the-same) without a forecast. “If I can stack them perfectly today, can I promise they’ll still match tomorrow?” A five-year-old can hold a finger at the door while a partner plays the moving shelf. An eight-year-old can mark two guesses on paper and say what would change their mind. Accept “I need to see the sketch.” Ask which measurement fails to tell us enough.

If stuck, cover the door column and test book support first. Then bring the door back. For **Show me**, open Alder’s Box stock sketch and trace the side’s rule from 50 back to the width. Let the learner direct the change. With width 29, Alder reaches 21 and Willow stays at 23. Only Willow carries the atlas with room to spare. Only Alder clears the pocket cupboard. Both winners leave 1 mm. If someone says “always keep the formula,” let them try the atlas again.

Keep that demonstration separate from a fresh prediction at width 28. Alder now reaches 22. It can carry the atlas and just touches the pocket door. Willow still reaches 23. Both work for Atlas and neither for Pocket. Ask for a change that would let the pocket door close. Record the first reason and any help used. These are checks of the sketch and closed position. They leave hinge travel and strength open.

**Repair without a recipe.** Leave the width at 28. Can a builder who disagrees with both plans make a third? “You can move one edge. Tell me when to stop.” Try [one folded strip](../output/pdf/where-will-you-stop.pdf) against both side views or act it out. Hold a paper book against the back, use a finger for the door and let the builder mark the edge. For an independent attempt, ask for a depth and a reason before opening **My fix**. Make the change on a new copy of Willow. Return through **Help → Annie’s workshop**. Check the two readings against Measure.

If the edge hits, move the door finger out of the way for a moment. Ask where the book ends, then put the finger back. If someone suggests “anything shorter,” try 19. For **Show me**, try 22, then 20 mm. A book can end flush with the shelf. A door that just touches has no gap. At 20 the book is flush and the Pocket door has 2 mm free. Ask for another working depth, including one between marks. If somebody proposes one rigid shelf for both cupboards, invite a demonstration. What does the 22 mm mark have to do in each? Take an adjustable stop or a sliding shelf seriously. Ask for a separate design and what could jam.

For fresh transfer, put the workbook aside. A game box needs 23 mm under it. A lid stops at 23 mm. Can any fixed depth do the job? Have the builder choose what to change and sketch it. Moving the stop to 24 allows a flush 23 mm shelf. Making the shelf shorter alone cannot work. Record the first idea, evidence, revisions and any cue. Count a shown example as demonstration, a prompted fix as supported practice and only an unprompted new order with a reason as independent transfer.

**One invisible millimetre.** Before opening the sketch in any of the four sample squares, give the back edge a stop. Put a spare strip of paper 1 mm behind it and pin the front corner under a finger. “Could I have two more millimetres across? Mind that wall.” Let a younger builder slide a second finger where they expect the back to finish. Let an older builder name a change that would prove their idea wrong. “I need the rule first” is a good answer.

With Annie off, try **Help → Find a tool → will both sides grow**. In **Driving and reference dimensions**, leave the question open until the learner has chosen. **Show me** gives a forecast. Record that help. Each time you open the guide the example stop is 1 mm behind the current back edge. Keep your paper mark fixed if you are testing the original order. Choose **Check result → Try on a copy**. In the trial tab, edit the real front size in the sketch and finish it. Reopen **Help → Find a tool**. Read across one row together. “Here’s what we wanted. Here’s what we made. Can you show me the difference?” Let the learner point to either bar, use a ruler or disagree with the plan. **Back to part** leaves the order in place for another try.

**A useful mistake.** On Sample 4 start at 26 across and 24 deep. Ask for 28 across, then offer to be the builder. Deliberately type 29. “I got it past the wall. Shall I keep it?” Stop for a decision. At 21 deep the shelf supports less than the planned 22. What else went wrong? Let the learner direct the repair. Undo should bring back the solid at 26 × 24. A direct repair to 28 × 22 is fine too. Ask which edge they would measure first. Record any revealed plan or coaching as support.

**Make it fail the other way.** Take away the wall. Give the shelf a book that needs 24 mm of support from front to back. Reconsider the same edit. Sample 4 clears the wall yet loses a millimetre of support. Samples 2 and 3, which hit the wall, now both work. Offer both constraints together on a fresh copy. Ask for a solution you have not shown. A different front length is fair only if the customer can give up some width.

**Can I trust a square?** In **Help → Annie’s workshop → B2b → Save shelves** choose a parent folder. Use **Sample 1** and **Sample 2** under fresh names. Keep the other files out of sight for now. If you are preparing directly from this guide, give a partner a blank card to cover the filenames. Make separate working copies of [one block](../../../../examples/annie/square-lid.limo) and [the other](../../../../examples/annie/independent-square.limo). Open just one. Let the learner decide which edge counts as the front on the drawing. In this experiment front means the horizontal edge of the sketch. Point to the other direction on the same flat face. Save the upward pull for last.

1. **Give the learner the decision.** “I can make the front reach the new hooks. I have just one worry. Will the back still fit?” Use a 26 mm space between a fixed back and a closed door. Mark the side at 25 mm. Give the learner a strip 27 mm long. On [the enlarged paper version](../output/pdf/turn-the-shelf.pdf) count squares instead of millimeters. Ask them to place a fingertip where the back will end up. Accept two places if they want a clue first. The adult can hold the ruler or do every click.
2. **Find a clue.** In an ordinary document, turn on Annie and choose the body in the Browser. Use **Ask here → Predict edit**. A choice stores a guess. Choose **Edit sketch** in the answer to open the sketch that made the block. No dimension has changed yet. Keep its corner on the origin. Inspect what controls the two directions. Change just the horizontal driving length from 25 to 27. Finish. Pick the body, choose **Ask here** again and compare the checked lengths with the fingertip. If both lengths changed, ask which number the learner typed. That distinction matters.
3. **Trade jobs.** Give the other block to the partner. Have the learner direct the edit without using “bigger” or “smaller.” If the two choose the same part for every job, trade the fence for a square recess 27 mm on both sides. A 25 mm side would leave a visible strip. Which rule helps now? These are drawing targets. The paper test says nothing about a printed lid sliding in.
4. **Try to fool the check.** On the two-driver copy, have the partner set *only the side* to 27. “I got the number you wanted. Can we ship it?” Give the learner time to rotate the view. If they point to screen left, turn the view once more and ask them to find the same edge. Restore the side to 25 and set the front to 27. If both people agree which edge was wrong, let them finish without another hint.

**When a learner wants to set the test.** A width of 29 mm makes the difference easier to see. Ask “What if I change the width to 29 mm?” Choose **Track width** if they want a comparison after the next edit. Choose **Edit sketch** and make the edit on the open copy. If someone changed the height instead, **Edit pull** reopens that feature. Restore its height before retrying the width. With two independent driving lengths the side stays at its previous value. With Equal it follows to 29. The third length stays 10. **Forget** clears the comparison. Opening a lesson or switching documents also ends this test.

**“Do the sides always move separately when there are two rulers?”** Give both helpers a length card. Write “whatever the other helper says” on the second. They have two cards, yet only one choice. A formula can do that. Annie needs plain driving lengths for this experiment. If she cannot read the link, inspect the rules and test the edit on a copy. If all a learner sees is “square,” their best answer is “show me the sketch.”

**One more mystery, after the paper slips.** Open a copy of [Sample 3](../../../../examples/annie/cupboard/Sample3.limo) from **B2b → Read steps → New problem** or the saved shelf kit. Keep it aside until you want to try a new case. Ask the learner to try to catch the builder who says “I see two numbers. There’s no Equal. Only the front can change.” First let them ask for another clue. Choose a new front length together. Keep the door still. Test it by changing the *front* only. Let the younger learner show which edge came along. Ask the older learner to find the other order hidden inside the second size.

<details>
<summary>Partner evidence for Sample 3</summary>

The two driving lengths start at 25. The second uses the first parameter, **d1**, as its formula. A 31 mm front gives 31 × 31 × 10, without an Equal relation. A child who predicted both could still have guessed. Ask what to change if the customer wants the depth to stay 25. Click the width and look for **d1 · used by d2**. Click the side to see the formula. On another copy type the literal 25 over the second expression. Choose **Try size**. “Nothing moved. Would you sign off that nothing changed?” A younger partner can hold the end of a paper chain, then put it down without moving it. Let the learner try Esc and find the old rule again. Repeat and keep the number with Enter. Now change the front to 28. The side should stay 25. Pick the finished body and ask Annie “What if I change the width to 31 mm?” She can compare the formula with the rebuilt solid. Try your own answer first.

</details>

**Keep the same strip of edging.** On the last card open [Sample 4](../../../../examples/annie/cupboard/Sample4.limo). A strip just reaches around all four sides of the old shelf. The customer needs a front 31 mm wide. Will the same strip still reach? A younger partner can keep a loop around a paper square, pull two corners wider and point to the edge that has to move. An older partner can predict the side length and compare the 26 mm door line. Accept a different prediction and ask what could settle it.

If needed, point to the side’s formula, then cover the second half of the loop. “How far along one front and one side?” A demonstration can mark 50 mm on a strip, then fold it at 31. Change only the front dimension in Box stock. Check 31 × 19 × 10 mm. With the back held still the door line has 7 mm of room. Both this shelf and Sample 3 have two changing lengths. That alone cannot tell which way the side moves. If the side grew, check whether its rule is **d1** instead of **50 − d1**. If a number replaced the rule, undo and try again from the front.

**Two identical squares.** On a spare Sample 4 type 25 over the side rule. Pause. “If I press Enter, what will change? What will stay the same?” Pointing at the line, the formula or both counts as a prediction. Let partners disagree. Try Esc on one copy and Enter on another. Before anyone types 29 on the fronts, cover the answers and record both guesses. Check the formula result, then measure each finished shelf. If the depths differ, can you make the two designs agree again just by editing one side? Give the clue “Find the rule we took away” only if needed. Repeating a shown repair counts as practice.

**The right answer for a different reason.** Track a 29 mm front on a new copy of Sample 4. On the side, enter 21 instead of its formula. Set the front to 29. Now the strip, door and CAD dimensions may all agree. Is the old rule still working? Pick Body1 and Ask here. Let the learner defend keeping the new independent size. Try a 27 mm front to settle the disagreement. With the old rule the book would have room. With the fixed side it still sticks out. To keep separate sizes use Forget. To restore the rule choose Edit sketch and enter 50 - d1 on the side. Measure again. Ask what the customer might prefer.

**Turn the job around.** In Sample 4, choose **Try size → ? → Test a shelf**. Hold the edge of a book against a pretend back wall. The book needs 22 mm and the door must clear the board at 26 mm. Choose a direction by pointing or turning a rectangle before **Compare**. Call touching a miss, just like a door that catches.

- A 25 mm front and a 25 mm side can each be the depth. At 26 × 24, only the 24 mm direction clears. At 29 × 21, one direction crosses the door by 3 mm and the other leaves 1 mm of book hanging out. A quarter turn cannot fix that shelf.
- For a hint, line up the back edge first. For **Show me**, compare one 26 mm strip against the door mark. Let the learner test the other edge. Keep that result with supported practice.
- For an independent transfer, try an unfamiliar order on Sample 1. Keep a 25 mm side. Set a 20 mm front. Which way works now? What changes if the cabinet has only 19 mm of width? Choose **Narrow case** after the prediction. Make a separate copy and check both spans after finishing the sketch. With 25 mm of depth, the 20 mm width misses the cabinet by 1 mm. Give the learner a chance to reject the order. Does changing the front to 19 fix it? Try the same change on Sample 4. Ask which part of the board actually supports the book. A hole through the middle could matter.

**Ask the finished board.** On a separate copy, finish the sketch. Select the whole plain block in the Browser. With Annie on, use **Ask here → Type a question** and try “Book 22 mm, door 26 mm, width 19 mm”. With a 19 × 25 board, Y works as depth. A flush width leaves no margin. Would you send it to a real cabinetmaker without measuring the case? Try a door at 22 instead. Can any board fully support the same book and avoid touching that door? Changing the constraints can be a better proposal than trimming the board.

**Can a ruler replace a rule?** On a fresh copy of Sample 4, one partner holds a pretend tape and the other decides where the edge goes. Switch roles. Ask “If I just read the tape aloud, who gets to choose the size?” Let the learner point or act it out. Predict what happens to the side before choosing **Make reference** on the front.

- The refusal names the formula that still needs the front. Open **… → ?** for a clue. Close Help. Use **Follow d2** to see the side rule and **Follow d1** from its menu to get back. If you typed first, finish or cancel the change before following a link.
- To demonstrate on a separate copy, make the side a reference. Make it driving again. Does it still know how to share 50 mm? Try 29 at the front and check the side before finishing. Keep a copy of the rule if you want to restore it. Demonstration and repeating the repair are supported work.
- Independently, ask which way the side of Sample 3 would move. Does changing the front from 25 to 27 settle whether it uses Equal or a copy formula? Find a way to tell from the sketch.

**A rule that cannot run.** On a copy of Sample 4, point to the front and the side. The side gets what remains of 50 mm. Ask “Could I choose the front by asking the side first?” Let two people each wait for the other to name a length. Break the wait by offering a length, or let the learner suggest another rule.

In **Edit sketch**, click the front dimension. Enter `50 - d2` as a trial only if the side is named d2. **Try size** should show the loop. Open **?** for a clue or, if enabled, use **Ask here**. Close the explanation and try `60 / 0`. The same outline stays on screen. Is this still the same problem? Have the learner split a strip between two people and predict a replacement for zero. Use **Try size** with `60 / 2` on a millimetre copy. Expect a 30 mm front and a 20 mm side. The 22 mm book hangs over by 2 mm. A calculation that works can still give a poor shelf.

For **Show me**, fold a strip marked 60 mm into two 30 mm lengths. For a fresh independent choice, put away the strips and the sizes. Keep the rule. A customer needs a 26 mm front. Does the shelf hold the book and clear a 26 mm door? Ask for the reason before checking the 24 mm side. Finish the sketch on a copy and check the finished 26 × 24 × 10 mm solid. Record any clue or demonstration separately.

**Another order without hints.** A 29 mm front must be at least 22 mm deep and clear the door at 26. Which of Samples 1, 3 and 4 can fill it with just a front edit? Check the other two even if one works. Only Sample 1 works at 25 deep. Sample 3 reaches 29. Sample 4 is only 21 deep. A new rule may be a good separate design. Record a demonstration, a prompted check and an independent new order separately. Stretch by comparing the shelf areas while the loop stays the same length.

**Watch for a new idea.** Put away the rulers. Ask the learner to describe the next change that would prove their story wrong. Accept a gesture that leaves the second edge still when they think it will follow. Naming Equal after hearing it earns no independent evidence.

## B2b

**Try a size without accepting it.** Put a book 22 mm deep on a paper shelf. Leave 26 mm from the back to the door. Ask for a 31 mm front. Before clicking Try size, mark where the back might land. In the sketch, click a driving number, type 31 and pause before Enter. Try size solves the current sketch on a copy. Compare X and Y in the plane of the sketch. Equal gives a 31 mm depth that blocks the door. A side set to 50 minus the front gives 19 and leaves the book sticking out. Independent 25 meets both depth requirements. Which change would make you choose a different rule? Try a 29 mm front with a 20 mm book. The formula now leaves 21 mm. An independent side still works. Let the designer defend either choice.

Press Esc to keep the old value or Enter to keep the new one. Finish sketch and measure both directions on the part. A trial checks the sketch alone. Other features can still fail. Keep the first prediction apart from a result someone showed you.

**A square that needs to forget a rule.** Start with the [shelf on a copy](../../../../examples/annie/independent-square.limo) or **Next lesson** from the guided lid. Give one person the front order and another the door. Only the front order changes. “Make my shelf wider. Can you do it without asking the person at the door to move?”

**Use the same shelf twice.** Take [the sheet](../sheets/B2b.svg) or open **B2b** in **Help → Annie’s workshop**. **Print sheet** prints just that supplement. An adult can cut or trace. One square stands for 1 mm in CAD. Keep the entire back edge against the dark line. Ask for a prediction, then turn the shelf and ask again. An A edge against the back gives one empty square in front. A B edge against the back covers one square of the door. Draw the door one square nearer. A now touches. Give a learner a pencil tip for the thickness of paint. Does touching leave any space for it?

**A size you can let go of.** On a spare copy of Sample 1, have a partner hold two books a hand span apart. Lay a ruler beside them. “If I take my hands away, what still tells us the distance? What keeps the books from moving?” In Design History, right-click **Box stock → Edit sketch**. Click the bottom number and try **… → Make reference**. Ask for a prediction before opening the number again. A reading can stay the same even when it stops holding the edge. Restore **Make driving**.

**If they say both numbers will change.** “I saw a square too. Can you find a promise to keep it square?” On Sample 2, click the width and trace the other edge highlighted by Equal. A partner can point, gesture or disagree. On Sample 1 the same starting size is a coincidence. Try 27 on the front of each and check the sides in Measure. Offer a new job without showing the controls. A photo mount has to fit a 28 mm square picture. A bookcase shelf must be 28 wide and stay 25 deep. Give the learner the parts in a new order. On R1 note who found the rule and whether you showed an edit first.

**[One strip, two orders](../output/pdf/one-strip-two-orders.pdf).** Use the [editable sheet](../sheets/B2b-strip.svg) or the extra page in Save shelves. One tick space stands for a millimetre in the model. The print is enlarged. An adult can cut, or a partner can cover the front with a hand. With the front standing up, slide the bend to zero. The tip needs to reach the book mark and stay before the door. If someone says “the longer one always works”, try the 25 mm front with the door moved to 24. For a fresh check, hide the strips. A 28 mm front leaves exactly 22 for the book. A 22.5 mm book sticks out half a millimetre and still clears the door. Invite a reason to accept or reject that. Record who made the prediction before uncovering the gauge.

**Change one thing or swap the whole shelf?** Keep the two orders visible. Let your partner draw a third way or use hands to act it out first. “If I make it longer for Atlas, what happens at home in Pocket?” With Annie on and the finished block selected, ask **Will this fit Pocket?** Go to **Both cupboards?** then **Build in Creative**. The two ideas use the width and thickness of your pick. Open them in separate tabs and give each its own file. Showing either is supported work.

- **Swap the shelves** has two solid boards. At the back line the 21 mm board leaves 1 mm at the Pocket door. The 23 mm board also leaves 1 mm at the Atlas door. Exchange them. Which book sticks out and which door hits? Is there somewhere to keep a spare?
- **Lift-off edge** shows a loose strip set aside. Point to the ledge in side view. The top ends at 20 mm. The bottom continues to 21. Imagine putting the 3 mm strip at 20, level with the top. Trace what is actually underneath it. Only the first millimetre has support. Where might a push tip it? It has no fastening. A closed-door check alone cannot tell us it will hold a book.
- **Try a different order without the drafts.** Keep both books. Move the Pocket door to 23 mm. Is a changeable shelf still worth making? A fixed 22 mm shelf works if a flush book is acceptable. Ask who might still prefer a removable edge, and why. Record who noticed the changed limit before showing an example.

**A hand for a door.** Before touching Front 29, hold a hand at the door line and point where the book will end. On the last card the dashed line marks the book’s front. The solid line marks the door. Numbers below the shelves give the sample and its predicted depth in mm. Try Front 27 too. Can two different designs now do the job? Open a fresh Sample 4 and check both orders in CAD. Ask **Book depth 22 mm** and **Cupboard depth 26 mm** on the same Body1 after each edit. At 27 wide the shelf supports the book with 1 mm to spare. At 29 wide it leaves 1 mm sticking out. The empty shelf clears the door both times. What if a little overhang is fine? Ask the customer.

**Two questions for one part.** On Sample 1 edit just the front to 27. Pick Body1 in the Browser. Ask **Cupboard depth 26 mm**. Then ask **What if I change the width to 29 mm?** and repeat the first question. Which answer did you expect to change? Ask the customer to repeat the 27 mm order. A 29 mm front can leave the correct space at the door and still miss that order. Ask for an example the other way round. On Sample 2 try the same 27 mm width. This time the order for the front is met and the side sticks out. If there is time for one more test, try a 27 mm limit. Decide whether just touching is good enough for the customer.

**When the child asks if it really closes.** The room in this question comes from the person asking. Annie compares the side of the current block with that one limit. Bring out the two-body cupboard files next. Inspect the two solids in the closed position. If the child asks for the hinges or a motion test, ask what could be in the path at the halfway point. They have found a good reason to ask for more evidence.

Have a learner lay a paper rectangle between a back line and a folded door. Leave plenty of room left to right. Label one edge **front** before any turn. Put a little mark on the *cupboard* for the closed position of the door. Keep the mark still.

| A tempting answer | The next move |
|---|---|
| “I’ll type 27 here.” | Ask them to touch the two ends of the dimension before they type. If it was the side, fold the door against the new drawing. Restore the depth. Let the learner choose the next driver. |
| “I made it 29. It works.” | Close the door together. Then invite the person who ordered a 27 mm front to inspect it. Which customer did we satisfy? |
| “There’s just as much wood.” | Compare 27 × 25 and 25 × 27 rectangles. Lay one over the other. Keep the cupboard still when turning a shelf. Which edge sticks out now? |
| “I turned the view and it broke.” | Watch one end of the dimension while orbiting. Which part moved relative to the door? Test that claim by turning only the paper shelf. |
| “Now the door won’t ever close.” | Keep the turned shelf and move the door mark to 28. Invite a new judgment without resizing the shelf. |

**Partner key.** Start at 25 × 25 × 10 mm. Keep 25 front to back and change the independent width to 27. In the first cupboard 26 − 25 leaves 1 mm. Turned, the shelf needs 27 mm, so 1 mm sticks out. The deeper cupboard leaves 28 − 27 or 1 mm after the turn. The guided question changes the orientation in words. The child can test it in paper. The CAD check is on the unturned solid. After the lesson open [the four cupboards and the printable shelf](../../../../examples/annie/cupboard/README.md). Try choosing Body1 and using **Ask here → Measure pick**. Ask the learner which two spans you would swap on a drawing of the turned shelf. Offer no answer card unless they request one.

**“There’s nothing there.”** On the changed copy of D let the learner decide what an empty inspection list means. Ask for a prediction before changing the clearance threshold from 2 to 4 mm. If they expect the shelf to move, let them put a finger beside its front edge. Ask which size changed. Then ask where to set the threshold to look for a 5 mm gap. A value greater than 5 includes it. Ask for a measurement before accepting a particular gap as fact.

### Which way could it tip?

**Decide whether to change the ledge.** Use this after a learner can find Right view and follow a step in Design History. Start with [the paper strip](../output/pdf/where-does-the-push-land.pdf). Keep the second ledge covered. A strip just touches a shelf. Someone wants to set a book on it. “I can see them touching. Can you show me what’s under my finger?” Let your partner move your finger or disagree with the proposed push.

**Point or act.** A grown-up can cut the dashed rectangle. Place its left edge at 20 on A. Put one finger at the arrow and the other at the end of the dark ledge. Follow the arrow straight down. A younger learner can show where a hand would have to go to catch the strip. Try moving the finger without moving the strip. Did the touching part change? The drawing shows positions. Leave any real loading experiment for a supervised setup.

**Predict and check.** Before uncovering B, tell the builder the new ledge ends at 22 and the strip is still 3 deep. Ask for a drawing, a gesture or a number. Keep their prediction visible. With the strip at 20, how far is its middle from the back? How much of its underside touches in each design? Is a wider strip always better? Use a fresh copy of [Seated](../../../../examples/annie/cupboard/Seated.limo) or [ShortRail](../../../../examples/annie/cupboard/ShortRail.limo) from **B2b → Save shelves**. The strip starts at 30 before the last move. The Y field is a change from there. A value of −10 brings it to 20.

- If they point to the outside edge, ask them to walk two fingertips in from the ends until they meet.
- If they say “zero gap means the whole thing sits flat”, keep the short ledge. Slide the strip to 21. Is there any flat area left under it? Compare the two **Horizontal contact** readings.
- If they multiply by three, cover the part that hangs out. How many rows touch across the width?
- **Show me** only on request. Double-click **MoveCopy1**. Choose **Try rebuild → Trial solid → Top**. Trace the orange rectangle. **Original solid** removes the trial mark. **Hide trial** lets you try another number. **Cancel** leaves the original move in place. With Annie on, **Ask here → Contact → Middle?** gives the coordinate before **What next?** offers a judgment.

**Partner key.** At −10, both bottom faces run from Y 20 to 23. Their middles are at 21.5. A stops at 21 so the arrow misses its 25 × 1 mm patch. B stops at 22 so the arrow lands inside its 18 × 2 mm patch. The narrower strip has more contact because its ledge reaches farther. Challenge that explanation. At −9 on B the depth in contact is just 1 mm again. Compare 18 mm² with A’s 25 mm² at −10. Now the wider strip has more. On B at −9.5 the arrow sits on the rim. A small shift matters there. A valid rebuild at −11 puts material inside the shelf. Back out of that trial.

**A new decision, away from the shelf.** Draw a 4 mm deep sign foot on a 3 mm wide step. Line up the backs. A person presses straight down 1 mm from the front of the foot. Is the push inside, on the rim or past it? Decide before drawing a line through the push. Move it 1 mm closer to the back. The first is on the rim at 3. The second is inside at 2. No dimensions changed. Ask what a screw, a side stop or a sideways push would change. The vertical line checks only where a proposed force acts. It does not locate the center of mass or prove the assembly will stay put.

**Record the help.** On the [partner record](../output/pdf/partner-record.pdf), keep the first prediction, the reason given after checking and the unfamiliar sign answer separate. An adult trace or revealed verdict is a demonstration. A second try with a prompt is supported practice. Save independent transfer for an unprompted decision and explanation on the new example. A gesture can show the line and the rim. Leave the space blank if the learner didn’t try.

## B2c

**Would you send it?** After A2, use a top view and two checks on a copy. Show [the order slip](../output/pdf/would-you-send-it.pdf). Ask “The door shuts. Can I wrap it up?” Let a partner disagree. A younger learner can be the door and walk two fingers toward the back. Another hand holds the shelf in place. An older learner can predict two verdicts before seeing a measurement. First, can the door sit there? Second, is it the shelf we asked for?

**Two fingers at different heights.** Cut through both bodies of Door B in Section Analysis. Choose both under Bodies, then YZ and Offset X 10 mm. Point to the shelf with one finger and the door with the other. Hold your hands where one would have to pass through the other. “If we look above the shelf, will we still see the trouble?” Predict first. At Probe Z 5 mm choose Compare and Keep line. Go back to Controls. Try Z 11 mm. Only the door reaches this high. Restore the first line. If someone says the parts are clear now, ask what moved. An older partner can explain why 27 mm of shelf and 4 mm of door occupy only 30 mm here. Check in Assembly Inspect. Try the same coordinates on D independently. The shelf is unchanged. Which part moved?

**Show me which end.** At X 10 and Z 5, choose Compare → Ends. “My shelf ends at 27. Can the door start at 26?” Slide one finger to 27 on a ruler, the other back to 26. Ask which finger could move. Let the learner choose the part before trying **History**. The last pull on the shelf says 10 mm. Would making that 9 mm help this line at Z 5? Both heights still cross it. Follow **Needs** to Box stock. Return via **Section** and trace the other bar to Closed door. A 25 mm shelf would leave a 1 mm gap. If a 27 mm shelf is required, which part must change instead? **Try the wrong repair on a copy.** “I’ll make it wider. Will that free the door?” Let them point, act it out or disagree. From the shelf’s History follow Needs to Box stock and choose Edit. Change 25 across to 27. Finish sketch, open Section Analysis and choose Recheck. Keep a finger at 26. Where did the shelf end this time? Try 25 deep next. Check all three dimensions and the whole pair. “Can two very different shelves leave the same gap?” Compare the repaired copy with D. Which fits the neighbor’s order? Record this guided trace separately from a first attempt on another cupboard.

**A different job without a hint.** On the last step of Read steps, choose **End tab**. “Our supplier added a little lip. Can we still shut the door?” Cover the numbers. Accept a finger sliding from one end to the other, a sketch, or a prediction of where to cut. Note the first choice before offering a probe location. A child who asks to check the whole part has a useful plan. Ask what they expect to see.

If stuck, trace the front edge. Then offer a top view. For Show me, compare YZ sections at X 10 and X 21 with Z 5 in both. At 10 there is 1 mm of air. At 21 the shelf reaches 29 and the door starts at 28. Use **Whole pair**. Six millimetres across, one into the door and eight high gives 48 mm³ shared. “Can I make the warning go away by looking above it?” Try Z 9. The tab ends at Z 8. Stay open to a different repair if the lip has to stay. Make a separate copy and check the closed position again. On a fresh copy ask how far the door would have to move to leave 1 mm for the lip. Only after the prediction, offer the sketch name Closed door. Changing 28 to 30 keeps the lip, but the outside is now at 34. If the door has to stay, try the 5 mm leg of End tab on a different copy. At 4 the gap vanishes. At 3.5 there’s half a millimetre of lip and half a millimetre of space. “Does the card stay put?” CAD hasn’t tested that. Which requirement could the maker change?

## B2e

**Keep the post still.** This can follow B2d or stand alone with [the sliding ruler](../output/pdf/keep-the-post-still.pdf). The new plate must stay rectangular. The stop and post are fixed. We can change the next plate’s hole. We have room for an outside span of 37 mm. “Which hand is the bench? Keep that hand still.” Trace the strip or have an adult cut it out. A younger partner can point, slide and mark. An older one can predict the direction and distance away from zero, then choose what would disprove the prediction. Swap jobs. Accept a different design if it still meets the order.

**Before helping.** Ask which zero moves. If they say “15 on both,” let them find 15 on each ruler. The strip only shows the neighborhood around the middle of the face. Put its 0 under bench 15 and mark where the old hole was. If the sign goes the wrong way, hold the post fixed as they slide. If they want to slide the plate back, put a finger where the stop sits. Ask which problem that brings back. Count eleven quarter steps together only if needed. Record that support.

**Show me.** In Shifted the rim is at X 12.25, Y 10. The 6 mm post at X 15, Y 10 misses the Ø6.3 opening by 2.60 mm. In Post XY the little ring represents all positions where the center would just touch at the stated sizes. The dot is the proposed center. The large outline on the model shows the post itself. Choose History. MoveCopy1 moved the plate left by 2.75. Follow Needs to Hole1. Position U and V are measured on its face. The saved start at U 0, V 0 is X 15, Y 10 before the move. Here U increases toward X. Another face can have a different origin and directions.

**Repair on a copy.** In History choose Edit on Hole1. Scroll to Position U. A preview of this step comes before the move. Let a partner try a direction first. Try U −2.75 and V 0. Click Try rebuild before pressing Enter. Compare Original solid and Trial solid. Point to the pink post in both. The offset grows from 2.75 to 5.50 mm even though the plate clears the stop. Why? Use Hide trial to change one thing. Try U 2.75. Look for two different gaps. The post is an outline. The block and plate are solids. Choose OK from Trial solid only if you want this change. After rebuilding, Top → Measure should give X 15 at the rim, with 0.15 mm per side at nominal sizes. In Section Analysis try XZ, Y 6 and Probe Z 5. Whole pair must still give 0.75 mm across the stop gap. Compare with New mount only after trying. It is a worked example. Opening it earns no independent credit. If the available span drops to 35 mm the 36.75 mm assembly fails even with a perfect hole. What design choice can change?

**Different bench.** Start from Shifted again. Name only the new post, X 14, Y 10. The learner can disagree about whether a new part is worth making. Record their first choice and requested check before revealing any numbers. U 1.75 puts the hole at X 16.75 before the move and 14 after. If the learner repeats 2.75, the resulting 1 mm offset is 0.85 too far. A new order at X 12 calls for U −0.25. A correct answer with “always add 2.75” needs another trial. If the distance moved changes, what has to be measured again? Keep supported work, demonstrations and independent follow-ups separate.

## B2d

**Move it or cut it?** Use [the paper doors](../output/pdf/move-it-or-cut-it.pdf) after B2c, or start here with a partner who can read the ruler. “We need space for the card. What else needs to fit?” Keep the bottom on the floor and the letters upright. If the reading is tricky, hold the top left corner directly over 28. Slide the door one square at a time. A hand or a traced edge works. An adult can cut the two shapes. A notch at the bottom leaves room beside the lip. There must also be room over it. The top of the lip is at height 8. The recess ends at 9.

**The new order.** Start with the unmodified End tab pair. Keep the entire lip, ask for 1 mm clear and hold the outside to 32 mm. “Could we scoot the door over? Hold your hand where the wall goes.” A partner can slide a card up to their hand. Ask which rule is in danger. Accept a drawing or “neither” with a reason. For an independent attempt, hide the two options and predict the farthest face before opening Help.

If they count only the overlap, ask “What would be left between the parts after we moved it that far?” If they propose cutting, ask where the back of the cut would be. **Show me** is a demonstration. Find **Move a part or cut a recess?** or, with Annie on, choose **Whole pair → Gap ideas** on this source pair, leave body 1 alone and try 1 mm. Inspect both drafts from the original. At X 21 and Z 5, both doors begin at 30. The move leaves 4 mm of door and needs 34 mm outside. The cut leaves 2 mm here and fits the 32 mm space. Ask for a check above the cut and at its sides. A gap says nothing about the remaining wall’s strength, the swing or a printed fit.

**New decision, no hints.** “We can go out to 35 now, but there is a picture on the inside of the door. No cuts. What would you order?” Ask what evidence changed their choice. On a different copy, try 1.5 mm. Predict which parts of the shelf now need room. At X 10 the main shelf ends at 27. Its old 1 mm space also falls short. A cut around just the lip cannot work. Save the learner’s first idea and the check they requested separately from any copy Annie opened.

**Independent transfer.** Open Plate stop before the two repairs. A post fixed to the bench passes through the plate at X 15, Y 10. Leave the block where it is. It needs at least 0.75 mm from the plate. Ask for a prediction and a way it could be wrong. “Could we just slide it?” Let them put a finger over the hole and move the paper under it. If needed, point to the fixed block. Then ask where the hole went. Only then show either repair. In each copy choose Top, Measure and the round rim. Check its center in model coordinates. A diameter alone cannot decide this.

**Hold the post still.** Use a 6 mm post. Ask “Where will it rub first?” Accept a fingertip on the rim, including “nowhere.” A child can make a ring with one hand and move it over a partner’s pencil eraser. Start off center. If they think 0.30 mm permits a 0.30 mm sideways shift, put the eraser in the middle. Point to the two spaces. Which space gets smaller? If they insist the post should move, let them argue for a different bench.

**Show me on a copy.** Pin gap → 6 → Check gaps → Post XY. Try 15 and 10. Check XY. The pink outline is a proposal over the opening. In Shifted the hole is 2.75 mm away. Subtract the centered allowance of 0.15 mm. It misses by 2.60 mm. Choose History and look for the later move. In Notched the centers coincide. Even here try Hole ±0.20 and Pin ±0.10. The tight pair only touches. Check depth independently and reserve real fit for a supervised trial.

**A new post, alone.** Cover the screen. “Now the post is at X 15.10 and Y 10.12. Does Notched still work?” Let them choose an experiment or ask for a missing size. Use the nominal sizes again. Each step alone fits. Together the straight trip is about 0.1562 mm, beyond the 0.15 mm limit. Try 15.09 and 10.12 for contact, then 15.08 and 10.12 for room. Ask what could make the opposite answer reasonable. If they already saw this in Help, change both distances and leave the decision to them. Record the first prediction and evidence. A shown answer stays a demonstration.

On the starter try XZ, Y 6 and Probe Z 5. The plate runs to X 30. The block begins at 28. Whole pair finds 160 mm³ in common. With Annie on, swap so body 2 stays put. Ask for 0.75 mm. In a new draft choose **Same line**, read the bars and check Whole pair. Both solutions clear at rest. Moving the plate by −2.75 mm moves the bore center to X 12.25. The notch keeps X 15 and the existing Ø6.3 opening. Neither answer settles strength or fit on a real post. If cutting is forbidden and the post can move, how would you decide again?

**Record.** A demonstrated search, a prompted repair and an independent prediction belong in separate notes. Record the first check requested, what they changed their mind about and what remains uncertain. Opening a draft earns no credit.

**If they point to the warning.** “Is that space or two things trying to be in one place?” In B2c open Door A and Door B. In Assembly Inspect choose 2 mm and Check current. Both attract attention. A leaves air. B shares a 25 × 1 × 10 mm strip of space with the door. Ask for a picture of where to take the strip away. Would that alone make B 27 across?

**If they send every shelf with air.** Let them inspect Door C with the order face down. Turn the order over. If needed, give one clue at a time. “What have we checked?” Then “Can you measure the front?” Show me on a fresh copy only if requested. C is 29 × 25 × 10 mm. Edit the horizontal driver in Box stock to 27. The rechecked gap stays at 1 mm. Move a finger along the edge that changed and another along the one that stayed put.

**A different customer.** Put the first order away. Give D first to a learner who has only seen A and C. A 25 × 27 × 10 shelf has 1 mm to spare here. That same shelf overlaps the door in B. Ask what changed in the cupboard. A child who points to the extra 2 mm of room may have a better explanation than someone who says “D is green.” The checks cover the closed position only. Invite a drawing of a hinge that could change the answer during motion. On R1 separate a shown repair, a prompted check and an independent decision. If you already showed D, use another order.

## B3

[B3 · page 6](../sheets/B3.svg) · If “bigger” is ambiguous, invite a finger trip around the opening and a different trip to the edge.

**The wrong circle.** Mark a dot on paper. Draw a circle around it. “Take a walk from the middle to the paint. That's the radius. Keep walking from one wall through the dot to the other. That's the diameter.” Let a finger walk around the boundary too. Call that last trip the *circumference* only if useful. In the model, edit Hole1, keeping the center at (15, 10) in 30 × 20 × 8 stock. A through-hole needs a continuous opening from one side to the other.

> “It's a bigger circle. The rim gets bigger.”
>
> “A longer walk around, yes. I meant this little bridge of material from the hole to the outside. Will that walk get longer too?”
>
> “It loses two.”
>
> “Let's give all two to the left side. Where did our middle dot go?”
>
> “It moved!”
>
> “Our pin has to stay lined up with that dot. Split the extra so it stays there.”

**Give them the drawing.** Along the short direction the center stays 10 mm from each edge. Cover the last row and have them fill it by drawing before calculating.

| Across the plate in mm | Left strip | Opening | Right strip | Check sum |
|---|---|---|---|---|
| Starter | 8 | 4 | 8 | 20 |
| Drawing target | 7 | 6 | 7 | 20 |
| Wider pin | 6 | 8 | 6 | 20 |

- “Measure says three. Did I lose half?” → “If the report says radius, three takes us halfway. The whole trip is six.” Check the label and the round wall before doubling. A measured diameter of three is a different result.
- “How did I add a feature and lose material?” → “History got a new instruction. This one removes a cylinder.” Compare the mass of the same material before and after, or the volume in CAD. At Ø6 the through cut removes π × 3² × 8 = 72π mm³ from the plain block.
- “Can I just use Cut?” → “Yes. A circle cut all the way through can make this opening too. Hole keeps its diameter easy to find. A long slot needs a different outline.” Ask whether a round pin must stay in one place or adjust along a track. A blind pocket may look identical in Top. An unbroken far face rules out the requested through-hole. Matching circles on both faces still leave a mystery. Two 3 mm deep pockets facing one another in an 8 mm plate leave a 2 mm web. Let a fingertip try to cross the two section pictures. Ask for a slice along the bore axis before claiming the path is clear.
- “Six against six will slide perfectly.” → “They match on the drawing. A bump would have nowhere to go.” Move to the [swap test](fit.md#c1) if the child wants evidence.

**New case.** A dot sits 4 mm from the closest outside edge. Predict the strip for Ø6, then Ø8. The first leaves 1. The second touches the edge and leaves zero at that point. Draw it on paper. Do not depend on a CAD kernel accepting a zero-thickness result. If a strip is required, stop before contact.

## B4

[B4 · page 7](../sheets/B4.svg) · Show only the top half for the first order. Keep a pencil tip on the old dot while you read the second order.

**The other half of the joint.** A 10 mm opening has its center 6 mm from the left edge. Put a dot six squares in, then count five back toward the edge. Ask what remains. Give the learner two paper pieces with matching dots. “Now the shop wants three squares of material outside this hole. Which piece can we change?”

**When movement is allowed** keep a solution that moves the center 3 mm inward. Ask the learner to show the 4 mm strip. Does it pass the words *at least*? Now ask for the smallest shift. A 2 mm move is enough. From the left the chain becomes 3 of rim, 5 to center. X = 8 with Y = 20 in the practice plate. Check against the actual side of the hole. A learner who measures to the center has included the radius. Have them cover the five squares inside the opening.

**“Why is the number negative?”** Put a ruler across the 60 mm plate. Mark zero on a paper strip at the halfway point. Write minus signs to its left. The **Position U** box counts from that middle mark on this face. “Start at −24. Walk two ticks right. What does each ruler say now?” A learner who enters 8 in U put the hole 8 mm **past the middle**. Measure from the edge again before deciding how to repair it.

**New order, same picture.** Your partner offers a 4 mm strip. Ask for a thumbs-up or a change under each of three orders. “At least three.” “Exactly three.” “Between three and five, including both ends.” Ask the child to change one word in an order to make a good drawing fail. If reading is hard, show the allowed region on a ruler with blocks. One spare millimeter is allowed in the first and third orders.

**Try to fool the check.** Keep the old center and draw a 6 mm circle. The left strip is exactly 3 mm. Try to trace the old 10 mm pin inside it. This is a reason to check both sizes, even if you already got a number you liked.

**When the pin is fixed** keep the two dots together. “You caught something I missed. Moving the hole alone would make the parts miss.” Allow the child to extend the left edge 2 mm outward, keeping the physical center fixed. If the old edge was X = 0 it becomes X = −2, while the center stays X = 6 in the old coordinates. If the edge, axis and diameter are all fixed, a 3 mm rim is impossible. Ask which promise the customer can change. Do not accept shrinking the hole if the mating pin still needs Ø10.

**“Can I use any pin that fits?”** “What do we want it to do?” On paper, draw a small pin centered in a much larger hole. Let it drift to one side. That space might help when threading the pin through. If this pin has to locate a wheel in exactly the same place every time, ask the child to demonstrate the problem with the same picture. For this order, 10 mm is the required *opening*. We still need a separate decision about the pin and how the pair should move. See [fastener roles](../../../../knowledge/machine-design/concepts/fastener-clearance-counterbore.md).

**“Will three be strong enough?”** “Three is the strip we promised to draw. I need to know what pulls on it, how hard, and what it’s made of.” Have the learner draw a load direction. A different material or layer direction could change the outcome. No load rating follows from the rim check.

**Give away less.** Keep the center 7 mm from the nearest edge. The rim must be **at least** 3. Ask for two holes that meet it, then the largest. For instance Ø6 leaves 4 and Ø8 leaves 3. Larger than Ø8 fails. If a pin needs Ø9, the learner should surface the conflict.

## B5

[B5 · page 8](../sheets/B5.svg) · Cover the sentences to the right. If asked for the warning, read the sentence for that row. “Show me one thing that changed and one thing that didn’t.”

**Play detective with the eye and the arrow.** Use **Read steps** on B5 and open [OpeningB](../../../../examples/annie/rounding/OpeningB.limo). One partner hides the block, folds the list or steps back once while the other looks away. “Which clue would you like first?” A younger builder can cover the whole part with a hand or point to the place where the hole should be. Take a prediction before showing the count or opening Help. A folded list alone leaves the shape alone. The eye can hide the block at 3/3. At 2/3 Hole1 waits. If both things happened, showing the block only solves half the puzzle. Restore 3/3 and check both mouths and the 6.10 mm diameter. The scored CAD job uses a different 6 mm opening.

**Pause at the cut.** On a copy of OpeningB, stop at 2/3. “I see the round mark in the story. Can I put a pencil through the block yet?” Look at the solid from both sides. Choose **Look ahead**. Read the saved size. Can a saved size tell us what exists at this step? If needed, follow **Needs** to find the block. **Back** returns to the cut. For a demonstration choose **Advance**, turn the block over and measure the rim. A 6.10 mm rim at one end alone could also belong to a blind hole. Move back one step to give a partner a turn.

**Try a different kind of failure.** A refused move leaves the marker in place. Compare the two counts before claiming the feature was added. A failed step already behind the marker can offer **First error**. Read the message, then follow **Needs**. The first complaint is a place to start. An earlier change can have removed the face it needed. On a copy, restore the earlier shape or choose a valid input. Check the later features and the actual part again.

**Independent challenge.** Put [Spacer](../../../../examples/annie/LooseCover.limo) and [Fixed lip](../../../../examples/annie/FixedCover.limo) side by side. Ask for a way to see just the 12 × 8 × 2 mm plate on each copy. Accept a disagreement about which trick to use. Only Spacer has a separate body to hide at the end. Both copies allow a check before Extrude2. Restore each eye and marker. Count two solids and one respectively at 4/4. Record the proposed action and the clue cited before a hint. Keep a guided replay separate from that first choice.

**Try it outside a lesson.** Open a copy of the [saved coupon](../../../../examples/annie/print-fit.limo) with Annie on. Ask which part of the story would disappear if you went back one step. Choose **Previous feature**, then **Ask here → History**. “Where did my hole go?” Look at the marker together. Have the learner choose whether to edit the sketch or move the marker. Choose **Next feature**. The hole reappears without a second cut. Ask how a switched-off step would change the diagnosis. Check the suppression setting before changing dimensions.

**One more order.** “I can see just a plate. Does that tell us what the shop gets?” Hide Body2 in Spacer. Choose **File → Export All Bodies as STL**. Predict before each choice. Assembled placement with the current view has one copy. Part coordinates has both source bodies. Cancel. Now hide the plate too. An empty current view cannot supply a copy. Show just the spacer. One copy again, but which one? Use the body number and size to defend the answer. Restore both eyes. No printer is needed.

### What has to come first?

Take the outline, block and hole drawings from the activity below. Add a fourth card showing a different part. “Give me a job I can start while I’m waiting for the block.” Let a young builder act out drawing, growing and making a hole. An older builder can shuffle the cards and defend two possible orders. If someone says the hole can come first because they can draw a circle, keep that idea. A sketch can mark a center before a solid exists. Removing material needs material.

**Show me.** On a copy of [the fitting sample](../../../../examples/annie/print-fit.limo), right-click the body in the Browser. Follow **Needs** from Hole1 to Extrude1 and on to the sketch. **Back** returns one step. **Find step** points to it in Design History. To start from a feature, right-click it and choose **Trace dependencies**. Annie can also take you there from **Ask here → History**.

**Your call.** “If I make the plate thicker, will the opening get wider too?” Put a finger on the step you would edit and another on the step you would check. If stuck, ask which step owns the circle. Then follow **Used by** once. Agree on a prediction before trying the edit. A step can need the block while keeping its own diameter.

**Check a surprising result.** Use the 30 × 20 × 8 mm sample. Record the 6.3 mm mouth and the view from each end. Change only the extrusion to 9 mm. The original entrance still measures 6.3 mm. The cut starts at the old top and leaves a cap above it. Use XY sections at Z = 4 and 8.5 mm with Probe Y = 10 mm. Keep the first line and compare. Should we widen the hole? Ask the learner which measurement would expose the cap. Restore the extrusion to 8 mm, then check both ends and thickness. [Explore a different starting face](fit.md#a-hole-that-lost-its-exit).

**Fresh challenge.** On a separate copy of [the slider stop](../../../../examples/annie/slider-stop.limo), would moving the Slide sketch earlier cross a required input? Ask for a prediction before opening the trace. Check for a route between the neighbors. Try **Move earlier** on the copy, check the order and use Undo only after a successful move. A refused move adds nothing to undo. A missing direct link alone cannot guarantee success. Ask the learner to show a second legal order or explain what would prevent it. Record help separately from an independent prediction.

### B5b · Where did the axle stop?

After B3 and one rim reading, use [the sheet](../output/pdf/where-did-the-axle-stop.pdf) and **Help → Annie’s workshop → B5b**. A cart maker wants an 8 mm thick guide for an 8 mm axle, with 0.15 mm of room on each side when centred. The axle has to come out the other end. Decide which guide to send and what single edit could rescue another. Accept a sketch or a reason to reject the order.

**Point or act.** Hold a cardboard tube. A partner hides one end with a card. “I can see a circle. Show me where the axle will come out.” Let the learner turn the tube. Slide the card away. Can a very short tube still fail the order? At the screen a learner can point to the two faces and ask an adult to run Measure.

**Try before showing.** On GuideB choose Bottom. Pick the entrance in Measure and open Pin gap. If the learner uses the 4.15 mm radius as the whole opening, trace the other half. If they read “Through all” as proof of an exit, ask them to put a finger on the start line on the sheet. Which way does the arrow point? If they want a wider hole, keep their drawing. Shade what the wider cut would remove. Is anything left above the arrow?

**Show me.** In a fresh GuideB, the entrance is 8.3 mm and the floor is about 8 mm in. Right-click Hole1 in Design History and open Trace dependencies. Cover the answer with your hand. “Through all of what?” Mark the cut’s start and direction, then choose Check rim. From the other end a floor can be real even when the setting says Through all. Use Measure for the matched edge. With Annie on, ask **Both ends?** and **Wider?**. Try a sketch before reading her answer. The software found this edge, so save the independent check for a fresh pick. If there’s no single match, pick the inside rim by hand or use a section. Close Measure and open the trace again. Follow Needs to Extrude1 and choose Edit. Change 10.5 to 8 mm and confirm. Compare the new 8 mm through path with the previous floor. Check both views, thickness and the 8.3 mm diameter. Keep the old copy. A wider entrance alone could still leave a cap. Ask whether removing 2.5 mm from the guide would be acceptable to a maker who ordered the thicker one.

**The maker calls back.** “Please keep all 10.5 mm. I need that length to guide the axle.” On a second copy put a finger at the saved start, 8 mm up, then slide it down. Ask who can show the untouched material. Have a partner move the finger before sliding it again. In Hole1, compare **Start of cut → Saved** with **Face**. Let the learner choose. Cancel and try the other start. Confirm the choice, check Ø8.3, the center and both ends. A 10.5 mm passage meets this order. Try 11.5 mm. The new top is again above the start. A cut from the fixed bottom pointing up is a different proposal. Ask which change could break that one.

**New order, different answer.** Let someone else choose between untouched GuideA and GuideC without opening the answer page. Both have a passage. GuideC is 8 mm thick. GuideA is 7.25 mm thick. Now ask for a guide to go under a 7.5 mm cover with at least 7 mm of support. Keep the axle requirement, drop the exact 8 mm thickness. GuideA now works on paper. GuideC is too tall. Ask which requirement reversed the decision. A real printed pair still needs a supervised trial.

Use [separate lines](../output/pdf/partner-record.pdf) for watching the change, trying it with help and defending a new choice independently. Using **Show me** or the partner answer makes that attempt a demonstration. Give another example before recording transfer.

### B5h · Find the rim again

Use the [loose sheet and card](../output/pdf/find-the-rim-again.pdf) or the edge of another page. A closed box works as a prop. Start after B1, when the learner can show which way an extrusion grows. Use the [editable example](../../../../examples/scripts/fillet-basics.limo.jsonc) on its own tab. Keep your own work saved separately.

**Make a promise about the part.** “My hand catches on this top rim. Can we round just these four edges and leave the bottom edges sharp?” Trace one corner and let the learner finish. They can slide a finger across the end view or ask you to move it. When the top rises from 12 to 14, pause with the strip at 12. Ask for a prediction before counting together.

| If they say or show | Try one question, then wait |
| --- | --- |
| “Two. It touches both sides.” | “Can your finger walk all the way along either upright edge without leaving the line?” |
| “One. I can see a line across the top.” | “Turn the box in your hands. What was hidden behind it?” |
| “Four, because it’s a box.” | “Would you still say four halfway up a smooth side? Show where one starts and ends.” |
| “I’d leave the block at 12.” | “That keeps the original promise. What if the customer also needs the taller blank at the first step?” |
| “Just change every 12.” | “Which step chooses the starting height? Which one puts the part back before we send it?” |

**Let the model answer.** Open CAD job, then Dimensions. Choose the first Extrude and Show in source. In the practice draft change just its 12 to 14 and Validate source. The search still asks for Z = 12. Switch Present to Fast if you want to skip the unchanged narration. Run in new design. Look in Design History. There should be a sketch and an extrusion, with no fillet. Review script takes you back to the draft. Ask what the zero counted. If the learner needs a demonstration, trace the first block at 12, slide the card to the taller block without lifting it and ask them to finish. Record that help.

**Keep the taller start.** In Dimensions choose Edge search Z, then Show in source. Change 12 to 14, validate, and run in a new design. Point to the same sketch, extrusion and fillet in history. The example later grows to 18 and deliberately returns to 12. Check one solid, 60 × 30 × 12 mm, four radius 2 rounds on the upper rim and square corners below. A count of four or a radius of two alone cannot locate those rounds. A flat patch on the bottom cannot settle it either.

**Invite disagreement.** On a fresh copy search at zero. Which edges could pass the count? Look from an end before accepting the part. Ask what one more check would distinguish the two solids. Keep the two results under different names. Reopen the original example for a clean start. Discard edits is only for a draft you are ready to lose.

**Partner key.** [EdgeStart](../../../../examples/annie/EdgeStart.limo) is the 14 mm blank at the failed check. [EdgeA](../../../../examples/annie/EdgeA.limo) rounds the lower four edges. [EdgeB](../../../../examples/annie/EdgeB.limo) rounds the upper four. Both finish at 60 × 30 × 12 mm. Look at the curved corners from Front. The axes of the 2 mm rounds sit at Z = 2 on A and Z = 10 on B. Ask the learner to point to the evidence before naming B.

**Ask the part.** If Annie is on, clear the selection and choose Ask here → Check in profile on either finished copy. Or ask “Which rim did I round?” The profile turns the view while keeping Z up. Choose My pick to return. Trace dependencies goes to the fillet and its inputs. Try the same question on EdgeStart. A blank gives us no reason to claim either rim is rounded. Keep the first prediction separate from what Annie showed.

**An unfamiliar job.** Open [Runner](../../../../examples/annie/Runner.limo) on the new challenge. “A sliding foot sits on a shelf. The shelf goes up three. Keep the same foot. Where will your finger meet the little curves now?” Its ends start at Z = 6 and 16 mm. Let the learner mark the new *lower* search line or move a closed hand up without spreading the fingers. Which history step would they change? Wait for a reason. Keep the first prediction, help used and fresh response separate on R1. Only an unprompted new decision with a reason is evidence toward transfer.

**If the top looks right.** “I can get the top to 19 two ways. Can you catch me?” Double-click Extrude1 in Design History. Set Distance to 13 and click Try rebuild before Enter. Switch between Original solid and Trial solid. Point to the end that stayed at 6. Cancel. Now edit Shelf height, the offset plane under Foot outline. Keep XY and type 9. Try rebuild. Both ends move three and the gap stays ten. Trial solid → OK keeps this change. Undo or reopen Runner to try again. If a step stops, Cancel and trace back from Fillet1. Was the sketch still on the moving plane?

**A different order.** Reopen [FootA](../../../../examples/annie/FootA.limo) and [FootB](../../../../examples/annie/FootB.limo) separately. Both are 42 × 22 mm across. Measure between the broad flat ends. A spans 9 to 19, B spans 6 to 19. The four 1.5 mm round axes are at 10.5 on A and 7.5 on B. Ask which foot could instead fill a space from 6 to 19 with the old shelf left in place. B wins that order on paper. Choose **Shelf 8 mm** and keep both tops at 19. Can the learner reject both? A leaves a gap of 1 mm, while B overlaps the shelf by 2 mm. Invite a third solution. After their prediction, open [FootC](../../../../examples/annie/FootC.limo), available when neither fits. An 11 mm pull on a plane at 8 keeps the top at 19. Recheck the lower rounds at 8, with axes at 9.5. A nominal match alone cannot guarantee sliding clearance on a print.

**For a script designer.** Choose **Foot script** on the new problem. You can also use Scripts → Browse examples, search for `raise a part` and open [Move a foot without stretching it](../../../../examples/scripts/lifted-foot.limo.jsonc). Change Plane offset to 9. Leave the search at 6 once. What can that line touch now? Review script → Dimensions → Edge search Z. Change it to 9 and run in a new design. The plane edit in history carried the selected edges with the solid. A literal search in a script asks the question again at a fixed coordinate. Try 19. Four edges can pass the count at the wrong end.

### B5k

**Will it stay in the middle?** Start after a first sketch or B5j. Bring [the two rails and pointer](../output/pdf/will-it-stay-in-the-middle.pdf). A guide needs to mark halfway between two ends. Decide what to keep when somebody tugs the mark. This is a guide drawn in a sketch. It does not cut a hole.

**At five.** “Would you hold my finger in the middle? Now let me slide it, but keep it touching.” Use two thumbs for the rail ends. Take turns giving the rule with a gesture. A child who says both pictures look the same has spotted the problem. Ask for a test that could tell them apart.

**At eight.** Cover the Help answer. Open [Lime](../../../../examples/annie/Lime.limo) and [Plum](../../../../examples/annie/Plum.limo) separately. Each mark touches the 40–52 mm rail at (46, 0). Both are vertical. “If I only send you this drawing, which rule am I asking for?” Accept either design proposal with a stated assumption. Save the prediction before looking at the constraints.

**Hints, one at a time.** If they say “vertical”, keep the pointer upright and slide it. If they drag the far end, put a finger where the two lines meet. If neither moves, cancel Project, check that Index mark is being edited and try Select. A missed pick, a fixed point or another dimension could also stop a drag. Check the relation before naming the cause.

**Show me.** Choose Top and Fit. In Browser expand Sketches and use the pencil on Index mark, the last step. Editing it centers the mark. Under Edit → Project → References choose Review 1. Identify Bottom rail and point 1. Use View sketch to see the joint. Back to list returns to the same link. Choose **Try a slide**. A first attempt at 50% puts the target dot inside the current ring. “Was that a fair test?” Let the learner choose a better spot. At 75% Lime reaches 49 mm in the preview, 9 mm from one end and 3 mm from the other. Its lower point travels too. A real pull can land at 50 mm with grid Snap on. Does this disprove the 49 mm trial? Try with Snap off in a copy and restore it afterward. Plum cannot reach 49 mm. Try 25% to reverse the distances. Cancel keeps the link. On a fresh copy try moving the joint toward (50, 0). Review again. Which distance to an end changed?

**Check.** Lime’s On edge lets the point slide. At 50 the two distances are 10 and 2 mm. Plum’s Midpoint keeps them at 6 and 6. A rejected pull leaves the point at 46. Finish the sketch. Both solids and all seven steps should survive. A second body alone cannot tell you which rule was used. If the mark has moved in Lime, undo the move while editing or reopen a clean copy.

**Ask after the prediction.** With Annie off, the question mark beside Project opens the guide. With Annie on, choose Review 1 and Ask here. Ask what the two distances can tell you before choosing Why. A pair of sixes describes a position. It takes the constraint to explain what will happen on the next pull. Try the other copy. If your own sketch has several constraints on a link, the count covers the direct ones and the panel describes the first.

**A different order.** A sliding stop must touch the rail at 50 today and 42 tomorrow. Before offering a hint ask for a rule, two positions and one impossible move. On edge can reach both. At 42 the distances switch to 2 and 10. Neither relation permits (42, 1) on this rail. For a stretch, move the right end on paper from 52 to 56. A midpoint would follow to 48. A mark fixed at 46 would fail. Ask whether the real stop also needs a way to lock after it slides.

**Try a different part without help.** In Read steps, skip straight to New problem and open [Kite](../../../../examples/annie/Kite.limo) before choosing See answer. A stop at the side of a mount needs to go up 10 mm. Keep the bar level and its left end touching the side. Ask for a prediction, then edit Side stop. “It looks like the middle. What else could be holding it?” Have one partner play the mount. The other holds a pencil sideways with its left tip on the mount. Hold the right end still. Can the left tip go up without tilting the pencil?

**Partner key.** On this copy the 40 mm rail runs upward. The contact starts at (60, 20) mm. A second rule keeps the bar horizontal. Its far end at (72, 20) is fixed. Those two conditions keep both ends at the same height, even though the contact uses On edge. If the right end is a real mounting point, question the order. A pivoting arm could be a better proposal if the bar may tilt. Removing the projection would give up contact.

**After the attempt.** Try releasing only the far point on a copy. Aim at (60, 30). Look for 30 and 10 mm to the ends, the far point at (72, 30) and the same drilled body. [Flag](../../../../examples/annie/Flag.limo) is one saved result. It shows a position that still permits sliding. To make a permanent 30 mm stop you would need a rule that keeps it there. A movable guide mark has not tested a physical mechanism.

**Turn the job sideways.** Start from a fresh Lime copy. With Index mark open, fix only the lower tip of the vertical pointer. Ask the partner to place the upper end at 50 mm, keeping contact and keeping the pointer upright. Does On edge still mean it can slide? Try it. Check whether the upper tip and its fixed partner have to share X. If the lower end is a real bolt, propose a separate slider. If it is a temporary hold, release it and try again. Compare the two reasons for a refusal on Lime and Plum. Record whether the explanation came before or after reading the message.

Record the first prediction and the evidence that changed it. Keep a demonstration and a coached attempt separate. Count transfer only for an unprompted choice and explanation on the new order before the reveal.

### B5j

[The line is back. Is the tab?](../output/pdf/the-line-is-back.pdf) follows B5 or any practice opening Design History. The parts are separate copies. Two have real rebuild errors on purpose. Choose a repair that restores the small tab without changing the drilled plate.

**Predict.** Cover the bottom line on the sheet. Ask a partner to lend a pencil to close the rectangle. Trade it for another in the same place. “I can see the line. Why would the tab care whose pencil it is?” Listen for another idea, including a hidden body. Check the eye and the body count before following an error.

**Show me, if needed.** Compare [LinkedTab](../../../../examples/annie/LinkedTab.limo) and [LostEdge](../../../../examples/annie/LostEdge.limo). The replacement edge has the same two endpoints. The projection still asks for the earlier line. Choose First error, follow Needs to Bottom rail and Back to Tab outline. Check the earlier source before changing a link. A red pull can be a consequence of a failed sketch.

**Repair on a copy.** In Tab outline, use Edit → Project → References. Select **Review 1**. Cancel, then open References again. Is the link still there? In this exercise it has no attached constraints. Choose **Review 1 → Remove 1**. Reopen Project. Try a line from Tile outline and then the one from Bottom rail. Before confirming, ask “Can a line point the right way and still be the wrong one?” Look for a 12 mm preview between (40, 0) and (52, 0) in the sketch. Compare the highlight to the two free ends. Confirm only the intended line. Finish sketch. If a link still has constraints, stop and check what depends on it. Compare [NewEdge](../../../../examples/annie/NewEdge.limo) for the same state without doing this step.

**New decision.** Let a partner take over before showing the next step. The outline closes now. Is the tab back? The extrusion still asks for its old region. In First error choose Edit, clear the old profile and select inside the small rectangle. Check Create Body, 4 mm and Try rebuild before OK. Compare [FixedTab](../../../../examples/annie/FixedTab.limo). Look for two bodies, a separate 12 × 8 × 4 mm tab and the unchanged 30 × 20 × 8 mm plate with a 6.3 mm opening. In the trial before OK, use **? → Check a block before you apply**. Cover the front views with a hand. Ask “If you only saw the two tops, what would you need to find out?” Turn the sheet or point to the missing direction. Some people will ask for a side view. That works too.

**Let a wrong answer build.** Try 3 mm. The second body appears just as it does at 4 mm. A top view can hide the wrong height. Compare the part’s three spans, then switch between Original solid and Trial solid. A gap of 10 mm between the bodies is possible at either height. Ask which observation decides whether to keep the edit. Return to 4 mm and check the plate’s opening after OK. If you watched a demonstration, try a new task before recording an independent choice.

**Transfer.** On a different copy hide the small body using its eye. Ask for evidence before any edit. The body is still listed and the build is healthy. Restoring visibility should be enough. Record a demonstration, a supported repair and a fresh diagnosis separately. Returning to FixedTab shows an answer and earns no credit.

### B5i · A cover for two pads

**Decision.** Choose the step under a rigid cover that rests on both pads with the top level. Bring [the two covers](../output/pdf/a-cover-for-two-pads.pdf) or trace them from the same page. The stand and covers have matching enlargement. Start after picking a face in A2. This can come before A2d. It needs no arithmetic.

**At five.** “I want both feet to land together. Point to where yours will touch first.” Match the outer sides. Hold the top level, lower one paper cover and stop at the first touch. A finger at the gap is an answer. If the child tilts the cover, ask what would happen to a marble on top. A tilting lid could be a good design for a different order. Ask what else would have to change.

**One more stand.** On [Pier](../../../../examples/annie/Pier.limo) offer A, B or a drawing of a different cover. Both outer dimensions and step count agree with StepStand. Lower each paper cover on two books of equal height. Ask which end stays up. The longer foot on the left lands first. Neither stepped cover sits level on both pads. A flat underside can. The 4 mm distance across the gap on Pier answers the link question in A2f, while the difference in level is zero. Check the two top faces in Measure before accepting the drawing.

**At eight.** “The computer really does say five. Does that settle it?” Let the learner choose before tapping A or B. If they pick five, let them draw the line the tool found. If they pick three, ask which end floats under the other cover. Someone who always takes the smaller number gets the first one right for the wrong reason.

**Hints, one at a time.** Hold a spare strip against the two outside edges to show the direction of travel. If the learner compares the whole heights, cover the part below the lower pad. If the two lines still seem interchangeable, hold a pencil across the nearest corners. Turn it upright without changing its length. Where does its tip end?

**Show me.** In [StepStand](../../../../examples/annie/StepStand.limo), choose Top → Measure → Faces. Pick the left and right pad tops. Use the Measure arrow to move the panel after the first pick. A wrong side gives a right angle. Pick it again to remove only that face. The upper planes sit at 5 and 8 mm. The gap runs 4 mm across. Min joins the closest corners on a diagonal of 5 mm. History keeps both planes visible beside the last pull. The cover needs the 3 mm rise. With A the left pad stops the cover while the right side still has 2 mm to go.

**Test the explanation.** On a separate copy, change Extrude1 from 2 to 3. Before applying it, ask which of the two pads will rise. Their sketches both start on XY. Remeasure. Only the floor of the gap rises. Compare [ThickerBridge](../../../../examples/annie/ThickerBridge.limo) or build the stand in a fresh tab from [the editable script](../../../../examples/scripts/step-stand.limo.jsonc).

**Try your number.** After measuring both tops and closing Measure, Annie can compare a proposal with the actual rise. Try Ask here → Last measure → Try a cover or type “Would a 2.25 mm step work?” Predict the first contact before choosing. What would you add to the lip? See both faces goes back to the evidence. Treat this as supported practice. A taller rib in the middle could catch the cover even with the right step.

**Try the other end.** On a fresh copy of StepStand, keep the right pad fixed. Can you make cover A touch both sides? Let the learner point to a top before opening History. Try the pick shortcuts. Check Needs to find Left pad. Change its pull at step 4 from 5 to 3 mm. The two tops now sit at 3 and 8 mm. A fits, even though the right pad never moved. Measure again. Why did a shorter pull make the step bigger? If a number matches but the sketch is on the wrong side, stop and look for another cause.

**Can I see the air?** In Measure choose Profile. Before trying the lip, point to where the air should be. Try lip uses the diagonal unless you brought a proposal from Ask here. Match uses the rise. The outline checks just the two chosen planes. Cover the space between the pads with your hand. What might be hiding there? Back restores the view.

**Build a disagreement.** On StepStand, ask for the last measurement, try a cover and use spacing. Compare covers → Build in Creative makes two editable samples. The 2 mm strip and 4 × 8 mm seats are assumptions. Where can you actually put each seat? A loose spacer can change without a new cover. A fixed lip cannot slide away on its own. Choose one for a stand that stays on a desk, then one you carry in a bag. A good reason to reject both is welcome. Save each to a different file. No holding strength or printed fit has been tested.

**Swap one piece.** At the last check, open [FixedCover](../../../../examples/annie/FixedCover.limo) and [LooseCover](../../../../examples/annie/LooseCover.limo). Both start at 3 mm. Choose Front. Change Extrude2 to 5 on separate copies. Check the underside of the first and the height of the loose piece in the second. What could you keep if one stand changes every week? What would you do if the spacer must stay with the strip?

**New order.** Put away the key. The left pad stays at 5 mm and the right rises to 10. Ask for the first contact and the reason before giving a hint. Edit Extrude3 or open [HighPad](../../../../examples/annie/HighPad.limo). A now touches both. B leaves 2 mm of air on the left. Min is about 6.403 mm while the rise is 5. A second change can defeat the rule “choose the bigger step this time.” With the right pad at 9, neither included cover works. Sketch a third with a 4 mm step.

**Record on R1.** Keep the first gesture or explanation, the help used and the new decision separate. Tapping both covers or watching Show me counts as a demonstration. Repeating it with help is supported practice. An independent decision needs an unseen order and a reason given before checking. If either version is familiar, change the two levels first. This checks nominal contact only. Flatness, warp and the behavior of a printed cover still need supervised testing.

### B5g · What stops the pin?

**Decision.** Pick a pin that stops with a graspable end outside and no tip past the other side. Assume a straight centered slide, no friction, an empty path and a flat seat. Accept both, one or neither with a reason. Start after the learner can find the rim and the end of a passage. [Cutouts and three sections](../output/pdf/what-stops-the-pin.pdf) and [editable pins](../../../../examples/annie/guide-ends/README.md#what-stops-the-pin) use the same dimensions.

**Say** “I can see where it starts. Will you put your finger where it stops?” At five, a fist can be the wide head. Let the other hand make a ring. Move the fist and arm together. Or point while a partner slides the paper. At eight, hide the answer and have the learner mark each tip position before sliding. Write their prediction in their own words.

**Wait for a reason.** “It’s longer than the hole, so it can’t fall through” sounds convincing. Ask which two surfaces touch. If they point to the side, compare 8 across with 8.3. If they point to the floor, try C. If they say the wide head always works, keep that pin for A. A child who asks about friction or a rounded seat has found a limit of this model.

**Show me.** Choose Straight → Slide on B and C. In B the floor is 8.0001 mm from the entrance. The 10 mm pin leaves 1.9999 mm to grasp. In C the wall ends at 8 mm. The plain pin can keep going. The picture shows one instant. Try Shoulder. The head is 10.3 mm wide and 2 mm thick. The narrower shaft projects 9.5 − 2 = 7.5 mm. Its tip stops 0.5001 mm short in B and 0.5 mm short in C. Paper cannot resolve their difference.

**Check in the design.** In Bottom view measure each inner circle. Try Pin gap with 8 mm and check the wall in Depth. On ShoulderPin measure from the shoulder to the tip. Changing the head alone changes that distance too. The two extrusions start on the same plane. Extrude2 gives total length. Try changing it to 7.5 mm on a copy. Does that give a 7.5 mm stem? Undo and remeasure.

**Disagree about the head.** “If we make a bigger handle, will the tip reach farther?” Ask whether “bigger” means wider or thicker. Agree to change thickness alone. On the original ShoulderPin use **Measure → History**. Compare the stem and the overall length with the Join distance. Follow **Needs** to Extrude1. What if that 2 mm becomes 3 mm? This pin has two sketches on the same plane. The far end stays at 9.5 mm, so the usable length drops to 6.5 mm. A partner can move a strip over the cutout to cover one extra millimeter. Try the edit on a copy, check the rebuilt solid and undo.

**Try to beat that rule.** On the last card open FixedShoulder too. Its original shape matches ShoulderPin. Put a finger at the meeting place and another on the tip. Can you grow the handle away from both fingers? Let your partner try before showing the arrows. Ask “Where would you put zero?” For a hint, compare the two directions in History. Only then try the same 3 mm head there. The head grows toward negative Z. Measure 7.5 mm of stem and 10.5 mm overall. Undo. “A thicker head always steals some stem” fails here.

**Pick a design for a new job.** One customer needs the tip to stay level with the back of a 7.5 mm plate even if you thicken the handle. Another keeps the whole pin in a closed box exactly 9.5 mm deep. Which design would you start with for each? Can either meet both rules with a 3 mm head? Accept “neither” with a sketch. A full 7.5 mm plus 3 mm needs 10.5 mm. A wider handle or a recessed seat changes a different assumption. Keep each idea on a separate copy and check the seat again. Count an unaided choice and check separately from a slide, hint or demonstration.

**New problem.** Keep the same pins. Guide A has a 7.25 mm open passage. Ask before showing Slide or Trim. The head still lands, yet the tip projects 0.25 mm. Neither pin meets the order. A 9 mm total with the same head leaves a 7 mm stem and 0.25 mm inside. A flush tip also meets “no tip past” in ideal CAD. Ask what uncertainty does to that answer. Stretch by requiring 0.5 mm inside instead. A 6.75 mm stem needs 8.75 mm total.

**Try the handle on a different part.** Give them [FitPin](../../../../examples/annie/print/FitPin.limo) and an imaginary 21 mm deep sleeve with a 6.3 mm opening and room for the wide handle. “The whole pin is 23 mm. Will the tip show at the far end?” Have them point to the start of the part that goes in. Ask for a prediction before **Measure**. Choose the small round edge. The 6 mm shaft leaves 0.3 mm across. The 3 mm handle stays outside, so the shaft reaches 20 mm. In this drawing the tip stays 1 mm inside. If someone uses 23 mm and says the pin is too long, cover the handle with a thumb and ask where the sleeve starts. If they predict the correct result from the width alone, shorten just the sleeve to 19 mm. Now the tip extends 1 mm past it.

**Build that decision from the kit.** Open [FitCoupon](../../../../examples/annie/print/FitCoupon.limo), [CartWheel](../../../../examples/annie/print/CartWheel.limo) and [SlimPlate](../../../../examples/annie/mass/SlimPlate.limo) separately. On paper line up two copies of the coupon and one wheel with the bores centered. The pieces touch. Can a fingertip feel a step at the far end? Measure each thickness between flat faces. The stack is 8 + 8 + 4 = 20 mm. The tip is flush. Swap a coupon for SlimPlate and predict again. Now 8 + 7.8 + 4 = 19.8 mm. The tip sticks out 0.2 mm. Try a 0.3 mm spacer instead of changing the pin. Is the direction of the step the same? Ask what an off-center bore or a real layer of plastic might change. These are nominal distances. They cannot tell us whether the wheel spins.

**Record separately.** Mark an adult move as demonstration. Record the exact clue for supported practice. Independent transfer needs a fresh prediction, a reason about contact and a check before revealing the answer. If A was shown, give a new 6.5 mm sleeve and ask for 0.5 mm inside. Keep the head. No learner credit comes from the paper or Creative demonstration. Any physical claim requires an adult-supervised trial with material, printer, setup, orientation and outcome recorded.

### B5d · Move it or shrink it?

After locating a hole in B3 and reading a rim in A2, choose **Help → Annie’s workshop → By question → Move it or shrink it?** Keep the [sheet](../output/pdf/move-it-or-shrink-it.pdf) and its disks together. Everything on the sheet is enlarged. An adult cuts out both disks. Or use **Read steps** on screen. Try a center, point to the part of the colored strip the disk takes away and compare the suggested Position U on a fresh model. The diagram never changes the model. Cover the new order. Use a fresh [mount](../../../../examples/annie/mount.limo) from the sheet. This file starts 8 mm from the left, farther in than the guided B4 repair.

**First order.** “I promised to leave that whole strip for the clamp. I also promised a hole this big. Can you keep both promises?” Keep the hole inside the plate. Touching the strip boundary is allowed. Ask what the maker is free to change. Let a partner argue for keeping the old position or for moving much farther. Agree on the smallest move that works.

**At five.** Trace the strip with a finger. Place the big disk on the dashed circle. Let the learner direct your hand or move the disk along the line. Let them stop you if you go too far. “Show me the bit that would get cut off.” If they watch the cross, cover it and follow the rim. If they swap disks, ask which promise they want to change.

**At eight.** Mark the first good center and predict whether a scale could tell the two plates apart. In Design History double-click **Hole1**. Keep Diameter at 10 and Position V at 0. Try one change to **Position U**. Choose **Try rebuild** before pressing Enter. Point to the side you think is closest. Check the nearest side and the volume. Switch between **Original solid** and **Trial solid** and trace the measured strip. Use **Hide trial** to return to the field. A smaller U of −23 puts the center at 7 and leaves only 2 mm. “I thought minus meant farther from the edge. What is zero measured from?” Point to the middle of the 60 mm plate. Here the face’s U axis points right. Other faces can have different origins and directions.

**Show me.** Slide the rim to the 4 mm line. Half the diameter reaches 5 mm from the center. The center therefore sits 9 mm from the left. Try U = −21 and compare [Shifted](../../../../examples/annie/print/Shifted.limo). The nearest side goes from 3 to 4 mm, yet both volumes round to 13,928.761 mm³. The same cylinder came out of a different place. A correct volume alone could accept the wrong hole. Cancel or save your own copy. If the cut would consume the plate, the editor keeps the old solid. Check the diameter and retry.

**Change the order.** Start again with mount. The center has to line up at 8 mm. Either disk is allowed. Take a pick and a reason before offering help. If the learner picks the smaller disk just because “small is better,” give the first order again. Ask what a 10 mm pin would do. Compare [Smaller](../../../../examples/annie/print/Smaller.limo) only after trying it. A 6.8 mm hole leaves 8 − 3.4 = 4.6 mm and more material. If both the 10 mm width and the 8 mm location are fixed, neither edit meets all three requirements. Invite a change to the plate or the clamp. A modeled width alone establishes neither strength nor printed fit.

**Fresh challenge.** On a different bracket the hole must be 6 mm across and 7 mm from the left. Its center is also 5 mm from the **top**. Ask first about the left strip alone, then about 4 mm on every side. The left has 4 mm, the top only 2. Which way could you move without breaking the left rule? If the other edges are distant, move down at least 2 mm. A nearest-side reading alone does not name the side. Check the named face with Measure. Record the prediction, pointing or explanation, help used and independent follow-up separately on R1. Watching the example is a demonstration. A prompted retry is supported practice.

### B5e · Which edge counts?

After one rim reading, open **Help → Annie’s workshop → By question → Which edge counts?** or the [sheet](../output/pdf/which-edge-counts.pdf). Start with a question you can disagree about. “I found a place where there’s only 2 mm left. Does that mean we have to move the hole?” Accept “Where is the clamp?” as a good answer. The clamp needs a clear 4 mm strip along whichever edge we choose, including the point nearest the hole.

**At five.** On [Corner](../../../../examples/annie/print/Corner.limo) trace the left edge in the drawing. Lay a strip of scrap paper there. Mark it from the edge to where the circle just starts. That is the 4 mm we need on this enlarged drawing. Turn your paper a quarter turn and try the top edge. Let the learner point to the overlap or push your paper away. Which way could the circle move? If they point to the cross, ask them to show the first place their finger would fall through the hole.

**At eight.** Before touching a control, sketch the smallest move that clears both edges without changing the diameter or the left gap. The center is 7 mm from the left and 5 mm from the top of the drawing. Ask “How much of that is already hole?” If they subtract all 6 mm, trace a diameter with two fingers from the center outwards and lift one finger.

**Show me.** Half of 6 is 3. The left strip is 7 − 3 = 4 mm. The top strip is 5 − 3 = 2 mm. Move down 2 mm. In Design History double-click Hole1. Leave U at −23 and change Position V from 15 to 13. Click **Try rebuild**, then compare **Original solid** and **Trial solid**. On [Lower](../../../../examples/annie/print/Lower.limo) the center is at (7, 33) on a 60 × 40 mm plate. Both strips are 4 mm. The marker can show either one. Ask for another way to check the other side. Use **Hide trial → Cancel** to return to the start. No volume change can tell you which edge is closer.

**A different order.** Cover the first example. Give a fresh [Latch](../../../../examples/annie/print/Latch.limo) with a bottom rail. “Someone says the 2 mm reading means we have to move the hole. Do you agree?” Take a reason before helping. The 8 mm hole has a 4 mm radius. Its center is 6 mm from the right and 8 mm from the bottom. The bottom strip is 4 mm and meets this order. The right strip is only 2 mm. In Top view choose Measure → Pick → Edges. Pick the rim and the bottom edge of the same face. Clear and try the right edge. In Geometry, try picking the leftmost point on the circle. If Vertex appears, ask “Where did this measurement start?” That point is 8 mm from the bottom. Try Use whole rim and watch where the marked line starts now. What did the first number tell us? Moving the rail to the right invalidates the first choice. Ask for a repair if the rail must stay there. A shift of 2 mm to the left leaves both strips 4 mm wide.

**What would change my mind?** A learner who wants more room may be thinking about printing or strength. Ask what must be tested to support the extra requirement. This is a nominal drawing check. Record the prediction and reason on R1. Keep demonstration, hinted work and an independent decision separate. A learner who has already seen Latch can try a mirrored drawing with a different rail. A rehearsed answer to the same order is practice.

### B5f · Which hole will change?

[Step cards and order](../sheets/B5f.svg) · [Print one page](../output/pdf/which-hole-will-change.pdf) · [Robin](../../../../examples/annie/print/Robin.limo) · [Wren](../../../../examples/annie/print/Wren.limo)

**Decision.** Both entrances measure 6.8 mm. Widen only the left one to 8 mm. Try this after measuring a rim or with a partner at the controls. Choose Top together. Agree on which side is left before anyone rotates the plate. “I can see where the circles ended up. Can you tell which came first?”

**At five.** One partner taps each circle in turn. Put the Hole1 card beside the first and Hole2 beside the second. Swap the cards. Can both stories end with this picture? A child can point or cover the opening that must stay small. Let “I can’t tell yet” stand.

**At eight.** Take a prediction for Robin before looking at the step names. If the learner says “Hole1 because we read from the left,” keep that idea to test on Wren. If they choose Hole2 because it was last, ask whether laying a second tile changes the width of the first.

**Offer a clue at a time.** Ask for the center of the chosen rim. Diameter alone leaves two candidates. Try Top and Measure with Edges. If both readings appear together, clear them and pick just the left edge. Look for Center X at 16 mm. Open History to compare that one pick with the saved steps. What would a different center rule out?

**Show me.** In a copy of Robin, History finds a matching Hole1. Follow Used by to Hole2 and return with Back. Hole2 uses the solid left by Hole1. It can keep its own diameter. Choose Edit on Hole1, set Diameter to 8 mm and apply. Measure all four rims. At X 16 both ends should be 8 mm. At X 44 both stay 6.8 mm. Both centers are at Y 20. If the wrong end of the plate changed, undo and verify both originals before trying again.

**Transfer.** Hand over a fresh Wren without naming the step or the tool. Ask for the same result and a reason. Here the left opening belongs to Hole2. Ask how they would check a third design where one sketch makes both holes. Record watching, prompted practice and independent checking separately on R1. If you showed the reversal, use a new part for independent evidence.

**Stretch.** A partner buys trim for every edge on top. How much more after the edit? The outside stays 200 mm. Just one loop grows by π × 1.2 mm, about 3.77 mm. An incorrect edit on the right can give the same total. Ask for a check that would catch it.

### B5c · Which face stays put?

**Decision.** The maker wants a guide that can get thicker without stopping the axle. Start after checking one through hole. [Maple](../../../../examples/annie/guide-ends/Maple.limo) and [Cedar](../../../../examples/annie/guide-ends/Cedar.limo) both begin at 30 × 20 × 10.5 mm. Each has a straight Ø8.3 mm opening at X 15, Y 10. Both fit the first drawing. You can pick neither. Ask which face the maker will move.

**Age five.** An adult cuts out the [two strips](../output/pdf/which-face-stays-put.pdf). “Your finger can travel from the dot along the arrow. Show me where it goes.” Lay a strip above each guide. Have the learner mark a strip only where the finger reaches it. Let them point or act as the moving axle. Let a partner do the clicking.

**Age eight.** Predict what each lower rim will lead to if the top rises 1 mm. Draw the last 1 mm before trying **Top +1**. On each fresh copy follow Hole1 to Extrude1 in Design History. Set Distance to 11.5 mm. Leave Hole1 alone. Before OK choose **Try rebuild**. Read the two end conditions aloud. Does “Floor” say anything about the diameter? Keep Top steady and switch between **Original solid** and **Trial solid**. Ask which end still has a circle before looking underneath. On copies only, apply and compare the lower rims with Measure → Pin gap. Is there a difference even if both diameters are right?

**If they get stuck.** “Both holes say Through all. Where does each one begin?” If they expect the cut to follow a moving face, put a finger on the saved dot and move the strip. If they think the arrow means the axle can only go in one way, ask them to push a pretend axle through an open tube from either end. The arrow describes making the hole.

**Show me.** In Maple the saved start is at Z = 10.5 and the cut goes down. The lower rim leads to a floor about 10.5 mm away. Almost the whole new layer stays above the start. In Cedar the cut runs up from Z = 0 through all 11.5 mm. Both entrances still measure Ø8.3. Ask for a repair that keeps the extra material. Save any proposals separately.

**“I fixed it for good.”** Give that claim a fair try. On a copy of the 11.5 mm Maple, double-click Hole1. In **Start of cut**, switch **Saved** at 10.5 to **Face** at 11.5. Keep the downward direction. Try rebuild, then check the new exit, X 15, Y 10 and Ø8.3. Save the repaired guide. Have a partner order another millimeter on top. Predict before changing Extrude1 to 12.5. The new start stayed at 11.5. What would you change if the maker often asks for a taller guide? Compare a cut from the fixed bottom. Undo to recover your repair.

**New order.** Use fresh copies and turn the strips over. Leave the top at Z = 10.5 and extend the underside to Z = −1. Before reading the key choose **Two sides** on Extrude1, with distances 10.5 and 1 mm. Measure from the top this time. Maple stays open and Cedar has a floor. A learner who always picks Cedar can get the first answer right for the wrong reason.

**Someone spotted 10.5001.** Good catch. The saved start is still 10.5 mm from the rim. Limo CAD starts the cutter 0.0001 mm behind it to clear the face. When that start is inside the part, you can measure the extra sliver. Here, 11.5 − 10.5001 leaves 0.9999 mm of solid. Let a partner round that to “about a millimeter.” Does either reading give the axle an exit?

**Stretch.** Grow both ends at once. Which proposal survives? Choose **Both +1** on the last card after the prediction. Try **Two sides** at 11.5 and 1 mm. Each original start now has material behind it. Both openings have a floor 11.5001 mm in, from the bottom on Maple and the top on Cedar. Invite a change to the process or a different part layout. A credible proposal needs a fresh edit and another check. CAD alone cannot promise that a printed axle will slide.

Use [R1](../output/pdf/partner-record.pdf). Keep a prediction, a prompted attempt and an unfamiliar unaided explanation separate. Opening the diagram or answer provides help. An adult driving the pointer can still record exactly what the learner asked them to do.

### Keep the picture count honest

Use the [paused design](../../../../examples/scripts/annie-history.limo.jsonc) and three drawings. Draw just an outline on the first, a thick block on the next and the block with an opening on the last. Keep one finger beside the last drawing you can use. Take turns hiding an ending.

1. **Cover.** Place a sheet over the last drawing. Ask “Which part could you make so far?” Let the child point instead of saying *extrusion*. Uncover the last drawing. Nothing new was drawn. The picture count stayed three.
2. **Remove.** Close your eyes while a partner takes away the third drawing and hides the loose page. Again the block looks solid. “Will the very same move bring the opening back?” A two-picture stack needs the missing picture. Which clue could you ask for without touching the part?
3. **Refuse.** Offer a replacement with a huge opening that crosses the whole edge. Let the builder refuse it. Put that drawing aside. “If I throw away our last good picture now, what do I lose?” Let the child tell you when to stop.

**Surprise for an older builder.** A part has **three of three** steps and no error. From a side view it looks solid. Name one thing you can change without editing the part. If the learner suggests orbiting, ask what a circle at one end still cannot prove. Try [the guide with a cap](fit.md#did-we-make-a-tunnel-or-a-cup). If they propose measuring, have them specify which edge or face. Credit a different valid test if they can say what it would rule out.

**Change the missing feature.** On paper, replace the last card with rounded corners. At two of three the corners look sharp. Predict whether a cut could help. On a spare CAD copy compare a Fillet placed after a Hole with one before it. Roll back one step in each. Which shape do you expect to lose? A learner who only repeats “the hole comes back” needs another look at the actual last step.

**The vanishing hole.** Use a disposable copy of the known good plate. Record the last good picture, the history through Hole1 and one measurement. “I can't see the hole. What would you like to see before we fix anything?” Hide the answer column. Give the evidence the learner asks for. If they have no idea where to start, draw two clues, a closed eye and a storybook with a bookmark halfway through. “Should I check what’s hidden or where the story stopped?” Read the matching clue aloud. Let them point to the next move. Take the pictures away on a fresh case.

| Evidence they find | Annie can say | Decision and check |
|---|---|---|
| The body is listed and hidden. | “The instruction is still there. Someone turned off the picture.” | Show the body. Check both faces. Leave history alone. |
| They are looking along the flat plate from the side. | “The opening is behind the outside wall from here.” | Look down the hole axis. Inspect a section along the axis to see whether the path continues. |
| A bad entry was refused. Good steps and their values are unchanged. | “That number never became part of the drawing.” | Cancel or correct the entry. Undo could discard a good step. |
| Good Hole1 is beyond the active marker. | “We stopped the story just before the hole.” | Advance through Hole1. Check the rebuilt part. |
| A named support fails before Hole1. | “The hole needs a face that this earlier step used to make.” | Read the first error. Restore a known lost support or repair that reference. Rebuild before blaming later features. |
| The support and its dependent hole are both gone after a confirmed deletion. | “That one change took two steps away.” | If it is still the last action, undo that deletion in the copy. Otherwise return to the known good copy. |

**Two clues at once, on paper.** “The marker was before Hole1. Then I tried a bad number on an earlier step and canceled it. Why is the hole still gone?” Canceling leaves the previous rollback in place. Ask where the marker is. Advance and check one solid, no errors, a continuous Ø6 path through the center. This is a fictional history puzzle. In a real file read the actual messages.

**If they fear breaking it.** “Your original is safe in its own file. I can do the next experiment on my copy.” Demonstrate a view change first. If they want to quit, stop. A blocked edit is enough for today. It gives evidence about what was accepted and leaves rebuild repair for another day.
