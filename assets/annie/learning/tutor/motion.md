# Which way can it escape?

[Choose a question](README.md) · [Workshop and CAD checks](../../../../docs/agentic/annie-workshop.md#c4--replace-a-round-hole-with-a-captive-slide)

## C4

[C4 · page 12](../sheets/C4.svg) · Trace the same stripe in each view. The child can rotate the page to show why the word “up” causes trouble.

**A drawer that falls out.** “When I tip my tray I want it to stay in the track. When I clean it I want to slide it out the end.” Sketch a large letter T on paper. Place two thick card stops beside the stem, edges touching the broad shoulders in the same plane. Keep a slot for the stem and leave the T uncovered. Keep them still. The pieces may touch but may never overlap in this picture. Let the learner pull the T toward the slot in the plane of the paper. The shoulders catch. Now lift it off the page. If the learner says “I can jump over those stops,” ask them to show the direction. A move perpendicular to the sheet goes along the rail. Sliding diagonally across the sheet is a different claim. “Going straight out of this picture takes you along the rail.” The page is an end view. Use a long folded paper track if the change of direction is puzzling.

**Let the child turn the paper upside down.** “Which piece got wider when we turned it?” Use *through the mouth* and *along the track*. The words up and down depend on how the drawing is held. The wide part is the head, the narrow part the neck, and the two shoulders of the socket form a throat. A section is a picture of what you would see if you could slice across the track.

**Make the real comparison.** Find the matching rail and socket among the four bodies in the [coupon design](../../../../examples/scripts/d-screw-vise-fit.limo.jsonc). Use the view across the length. Compare the 12 mm neck to the 12.8 throat. Compare the 28 head both to the cavity around it and to the throat it would have to cross. The head fits **inside** the matching section but cannot translate straight through the mouth. The uniform guide has an open end. The separate screw and nut would need to turn **relative to one another** to advance along the thread. A print layout alone shows no such motion. No twisting is required for this plain rail.

| Objection | Answer Annie can give | Change the problem |
|---|---|---|
| “Twelve fits through twelve point eight. It's coming out.” | “The neck can. Follow it down to the wide part. What has to come through next?” | Draw a 30 wide mouth. A 28 head now has a direct way out if nothing else obstructs it. |
| “I see daylight. It will slide.” | “That's one slice. A bump farther along can still stop us.” | Put a second, pinched paper section farther along. Ask which end they would inspect. |
| “There’s 0.4 everywhere.” | “That’s the room on each side measured sideways at the centered neck. I’d measure straight across a sloping gap separately.” | Point a pencil horizontal, then perpendicular to a sloping wall. The direction of measurement matters. |
| “Seal both ends!” | “That would keep it from sliding out. Walk me through putting it in.” | Allow rigid parts, no bending, no tilting, no split housing. With both ends already closed there is no insertion route. Fit a removable stop after insertion or close one end last. |
| “Could I use a round rod?” | “If turning is useful, yes. If my drawer must stay level, I need something to resist that turn.” | Roll a pencil, then try to roll the T inside the slot. Accept a second parallel rod as a different idea. Check alignment and space. |

**“Both stripes went round. Why didn’t the nut travel?”** Mark a stripe on a paper tube and one on a rolled sheet inside it. Turn them together. Their stripes stay neighbors. Now hold one still and turn the other. The stripes part and meet again. A real thread links this relative twist to travel. Imagine a spiral climbing 4 mm per turn. One quarter turn of one piece relative to the other gives 1 mm of travel along the rod. Tracing the curved path itself covers a longer distance. We invented that lead for the example. The loose paper tubes themselves have no thread. See [pitch, starts and lead](../../../../knowledge/machine-design/concepts/power-screws-lead-screws.md).

**A new customer.** The slide must come out for cleaning without widening the throat. Have the learner draw arrows for assembly, normal motion and removal. An accessible removable end stop can do all three. If a wall blocks the only open end, check room to withdraw the full rail before accepting the proposal. Free travel, retention, assembly and service are four different decisions.

## D1

[D1 · page 13](../sheets/D1.svg) · The front edge of the cart is a pencil tip at zero. On this sheet one little step represents 0.05 s and 0.25 mm. Four little steps make a big step of 1 mm. The section below also uses whole-millimeter floor spaces. Keep the two scales distinct.

**A stop with daylight left.** Give a child a paper slide, a paper wall and four equal spaces between them. Keep half a space shaded beside the wall. “Our parade float has to get as close as it can, but the banner needs that little stripe. Tell me when to stop.” Move one space at a time, then half a space. Let them call an earlier stop. Lay a paper banner in the reserved space. The design requirement is at least half a space. Travel as far as possible while honoring it.

**Where to start.** The [slider study](../../../../examples/annie/slider-stop.limo) has a parked pose and a driven starting pose. If the child points to touching faces in the parked picture, believe that observation. “Let's find the first frame of the trip we were asked about.” Use the 4 mm starting gap from driven time zero. Positive gap means space, zero means touching and negative signed separation represents overlap in this ideal motion.

**Ask Annie after predicting.** Close Motion with **Model**. With Annie on, use **Ask here → Type a question**. “Where is the slider at 0.75 s?” asks about the joint coordinate in the current design. “When does it touch?” needs different evidence. The two blocks in this exercise were set up so the joint zero is where these faces meet. In another model the joint can read zero while the faces are still apart. Ask the learner to draw a joint with a spacer or move the zero on a paper ruler. Which gap changed?

**How fast?** Five millimeters in a second means one millimeter per fifth of a second. Lay five equal time cards across one second. Starting with four spaces, remove a space at each card. Stop before revealing the last card and ask for a prediction.

| Seconds | 0 | 0.2 | 0.4 | 0.6 | 0.7 | 0.75 | 0.8 | 1 |
|---|---|---|---|---|---|---|---|---|
| Signed separation in mm, 4 − 5 × seconds | 4 | 3 | 2 | 1 | 0.50 | 0.25 | 0 | −1 |

> “It hasn't touched at 0.75. Why stop earlier?”
>
> “You're right, there's still a gap. Put the half-space stripe in the quarter-space gap.”
>
> “It won't fit. Then stop at 0.6.”
>
> “That keeps a whole space. Can we travel a little farther and still keep our promise?”

0.70 s is the latest ideal stop with 0.50 mm left. An earlier stop meets the gap requirement too. First contact at 0.80 is a different question. At one second the mathematical overlap is 1 × 10 × 8 = 80 mm³. Real solid blocks cannot pass through each other this way. A geometric sweep alone gives no force or braking distance.

**“I know this one. Stop at 0.70 again.”** Open a copy of [Travel390](../../../../examples/annie/motion/Travel390.limo). The motor starts at 3.90 mm and still closes at 5 mm/s. Keep the half-millimeter stripe. Ask for a choice before touching the playback bar. A younger partner can move the wall a little closer and hold a finger over the stripe. “If I use my old stop mark, what happens to your banner?” An older partner can write a time and a reason. Accept an earlier stop that protects the banner, then ask how much farther the cart could go.

**“The movie never showed it touching.”** Keep this shorter trip on the screen. At 20 pictures per second the frames are 0.05 s apart. The 0.75 picture has 0.15 mm left and the 0.80 picture shows 0.10 mm overlap. Let a child point between the two cards. First contact by calculation is 3.9 ÷ 5 = 0.78 s. Keep two notes. “I saw overlap at 0.80” records a sample. “They first touched at 0.78” uses the assumed steady speed. Try 50 pictures per second. There is now a picture at 0.78. Did we change the motor or where we looked? A finer sweep can still miss an event between samples.

**“Can I press Stop at 0.7?”** “Which trip are we on?” Keep the current starting gap visible while answering. Here are two pretend drives with the same 5 mm/s closing speed and a required 0.50 mm remaining. The delayed story adds travel at that same speed for 0.10 s after the signal. A separate paper round on page 13 uses just **one** little step of delay, or 0.05 s.

| Starting gap | Latest instant stop | Last eligible 20 Hz frame | Latest signal with 0.10 s delay | Last eligible signal frame |
|---|---|---|---|---|
| 4.00 mm | 0.70 s | 0.70 s | 0.60 s | 0.60 s |
| 3.90 mm | 0.68 s | 0.65 s | 0.58 s | 0.55 s |

On the shorter trip the gap at 0.65 s is 0.65 mm. At 0.70 s it is only 0.40. The first bad frame and the last good one answer different questions. At 50 pictures per second, Inspect flags 0.68 s. Is that frame already too late? The gap there is exactly 0.50 mm. The flag means the gap reached the limit. If the rule is “at least half a millimeter,” equality still works in this ideal model. If a child asks whether 0.60 works on the 3.90 trip, ask which delay. With one extra 0.05 s step, it leaves 0.65 mm and works. With a 0.10 s delay it leaves 0.40 and misses. The limit comes from (start − required gap) ÷ closing speed. Subtract the delay **before** choosing a signal frame. Let a child mark the forbidden frames and take the last remaining one. These examples make no claim about real braking.

**Test the prediction in CAD.** Let one person cover the time readout while the other makes the stop sign. In Inspect on Travel390, set 0.50 mm and 20 samples per second. Choose **Swept study** with **Stop at first flagged sample** off. Compare **View before** and **View flag**. The first warning still has a gap. The later peak overlap belongs to a different moment. Use **Return to sweep**. With Annie enabled, try **Ask here → What next?** Let the learner disagree with the warning and say which rule they used. Try 50 samples per second. Change just the words on the order to “more than half a millimeter.” Which answer changes? Keep the first independent prediction, any prompted retry and an adult demonstration separate.

**A fresh decision.** A sliding sign starts 3.90 mm away and needs only 0.30 mm left. There is no delay. “Would 0.70 work this time?” Ask for a drawing or a reason before giving clues. Yes, 0.40 mm is enough. The new ideal limit is 0.72 s. “Always stop earlier with the shorter trip” fails here. Record a shown solution as a demonstration. If you supplied the stripe or the subtraction, mark supported practice. Keep an unprompted prediction with its reason separate, even when the learner changes their mind after testing.

### Can the gate swing?

[D1e plan and loose arm](../output/pdf/can-the-gate-swing.pdf) · [Gate](../../../../examples/annie/motion/Gate.limo) · [Reach](../../../../examples/annie/motion/Reach.limo)

**Decision.** A gate must open a quarter turn without bumping the post. The arm and post are rigid and stand at the same height. The hinge is an ideal pivot. No motor force, flex or real hardware has been tested. Start once a partner can point out something that stays still while something else moves.

**Take turns.** Hold an elbow still and use your forearm as a gate. Ask “Could I park my cup where your hand would knock it over, even if it looks safe at the start and finish?” Use a paper cup or a drawn square. Swap roles. Let the learner move the post and argue for their own spot. A gesture showing a collision is an answer. For a paper turn, an adult cuts out the arm or a partner traces it. Keep the circle on the pivot. The paper picture is enlarged. Read distances in CAD.

**First try.** Cover B. Have each person mark a prediction for A before moving the arm. Open **Help → Annie’s workshop → By question → Can the gate swing? → Predict → D1e → Read steps**. Open Gate in a new tab. In **Assembly → ASSEMBLY → Structure**, use the pencil by Gate. Choose **Offsets** or scroll to Primary rotation. Which single angle would you inspect first? **Check gap** tests the two solids at that one angle. Use the **+Z** view to compare with the sheet.

**If stuck.** If the pivot drifts, hold a finger on the circles. If both stops look safe, ask which part of the paper the far corner passes over. If they say every gate must hit, invite them to move the post beyond their fingertips. If someone changes the limits, ask whether the gate still opens all the way. Keep “I need another angle” as a valid claim and let the learner name it. Record a clue as supported practice.

**Show me.** Choose **Try min** and **Try max**, checking separately. Both ends leave 5 mm. **Halfway** sets 45°. The gate overlaps the post by about 355.216 mm³. One such pose rules out the uninterrupted turn. Type 95°. Keep the 0° and 90° limits. The editor refuses the pose. Choose a stop to recover and **Cancel** to return. In **Inspect**, set 0.50 mm clearance and leave Stop at first off. Run **Swept study** at 1 sample per second, then 2. The one-second study has only two endpoint pictures at 1 Hz. At 2 Hz the new middle picture catches the overlap. A demonstration earns no transfer credit.

**Independent turn.** Uncover B and open Reach from **New problem**. Keep the arm and turn the same. Ask for the first prediction and a way to settle it. Do not give the angle yet. “It clears because the middle was clear” reaches the right answer for the wrong reason. Try a stricter order requiring at least **3.40 mm** throughout. Would they still sign off? Record the first answer, reasoning and any help separately on [R1](../output/pdf/partner-record.pdf). Give credit for independent transfer only before hints or the answer.

**Partner key.** In plan the nearest corner of the post is 18 mm across and 18 mm up from the hinge. It lies √(18² + 18²) ≈ 25.456 mm from the pivot. The arm reaches 22 mm forward and 2 mm sideways. Its farthest corner can only reach √(22² + 2²) ≈ 22.091 mm. Even the widest arc stays about 3.365 mm short. The gate clears, and this bound alone makes no promise of 3.40 mm. At 45° the end face leaves about 3.456 mm. Try 40° or 50°. Each leaves about **3.366 mm**, a counterexample to the stricter promise. The corner points directly at the post near 39.81° and 50.19°. In Inspect compare 2 and 9 samples per second at 3.40 mm. The second grid includes 40° and 50° but skips 45°. A different sampling grid can lose one observation while gaining another.

**Redesign.** Keep the full turn. Try a shorter arm on a copy by editing **Arm outline** in Design History. Move the far end and check where the hinge now sits. Its reference follows the face, so the distance from the hinge to the end may change less than the length you removed. Check the post gap again and ask whether the gate still reaches its latch. A second proposal can keep the arm and move the post. Save the ideas under different names. Ask what should be measured on real hardware before anyone trusts either choice.

### Which hinge will fit?

[D1f · Side views and two orders](../output/pdf/which-hinge-will-fit.pdf) · [SideShift](../../../../examples/annie/motion/SideShift.limo) · [AlongPin](../../../../examples/annie/motion/AlongPin.limo)

**Decision.** Start with a quarter turn, a post and a hand for a lid. Try this after D1e or make the turn with an elbow first. Both proposals must still open 90 degrees. Leave at least 0.50 mm between arm and post and between arm and lid. The first lid sits 12 mm above the base. There is room to move the pin sideways. Cover the second order. “I can get past the post two ways. Will the lid let me?” Take a prediction before moving anything.

**Point or act.** Let a younger partner lower a card to the 12 mm marks while the other swings a hand under it. Try a turn beside a cup and a turn above it. Switch roles. Ask an older partner to mark the smallest lid height each idea needs. Let them disagree with the drawings and suggest a different mounting. Write down the extra assumption that would make their idea work.

**Try it together.** In Help → Annie’s workshop → By question → Which hinge will fit? choose D1f. Open both copies, one at a time. Choose Assembly → ASSEMBLY → Structure, the pencil beside Gate, then Offsets → Halfway → Check gap. Cancel. Look from the side with Front or Right. Try a top view too. A top view can hide a vertical gap. The two solids in each file are the arm and the post. The pin line locates the joint. The hole, pin hardware, catch and lid are requirements to test separately.

**A clue if needed.** If both CAD checks pass, ask “What did we leave out of the model?” If someone points to the larger reading, ask them to trace the *top* of that arm. Offer the card only if needed. If they choose A because it always has the bigger gap, check both at Halfway and ask which gap they mean.

**Show me.** A moves the pin 13 mm away from the post. The arm top stays at 8 mm so there are 4 mm under the lid. AlongPin raises the whole arm 9 mm. Its bottom clears the 8 mm post by 1 mm but its top reaches 17 mm. The 12 mm lid cuts through it. The smallest acceptable lid heights are 8.5 mm and 17.5 mm. These are ideal dimensions. No strength, bearing play or printing allowance has been tested.

**Independent order.** Uncover the second order. A taller lid now sits at 18 mm and the old pin hole must be used. Ask for a pick and a reason without pointing to either plan. B has 1 mm above and at least 1 mm below. A would fit the height but needs a new hole. “B because it had the bigger gap” misses the mounting rule. Offer a counterexample by putting the low lid back while keeping the old hole. Neither of these two works. Welcome a third idea. Record the first prediction, supported practice and independent explanation separately on [R1](../output/pdf/partner-record.pdf). Opening a prepared copy or watching a demonstration earns no credit.

**A third idea, only after a prediction.** Suppose a shorter post is allowed. On a fresh AlongPin copy, point to the two things you expect to move when the post changes. Double-click **Post** in Design History. Set **Distance** to 2 mm. Click **Try rebuild** before pressing Enter. Compare the two ends of the Arm row. They go from 9–17 to 3–11 mm. Did the arm move or get thinner? With Annie on, try **Ask here → This edit**. Choose **Hide trial**, then **OK**. At large text sizes scroll down in Edit Extrude to find the distance field. The pin line still passes through the old hole. Check Halfway. One closest point sits at model Z = 2 mm and another at 3 mm. The arm is still 8 mm thick. Its top is at 11 mm so the low lid leaves 1 mm. The 9 mm lift follows the edited top face. Ask whether the shorter post can still do its job. If it must stand at least 6 mm tall, reject this solution and invite a different design. Undo the edit and check again. Can the same gap appear at a different height?

**Check the whole arc.** On A the nearest corner of the post is 13 + 7√2 mm from the pin. Even the far corner of this rigid rectangular arm can reach only √488 mm. Subtract to bound the gap below by about 0.809 mm. At 45 degrees the gap is about 0.899 mm. At 40 degrees it is about 0.812 mm. Try requiring 0.82 mm instead. A 40 Hz sweep misses the shortfall. At 90 Hz it appears. The bound depends on this particular arm and pivot. It cannot certify a different outline.

**Make your own pair.** In a [Gate](../../../../examples/annie/motion/Gate.limo) copy use Assembly → Inspect with clearance 0.50 mm at 20 samples per second. Run Swept study and choose Ask here → Plan layouts → Build in Creative with Annie on. Open Side shift, read More text and try View motion. Save separately. Return to Gate, choose Back to ideas if Motion stayed open, then Along the pin. Keep both copies. What would happen to a catch that was fixed to the old cabinet? Try [Reach](../../../../examples/annie/motion/Reach.limo) at 3.40 mm and 9 samples per second. The dimensions of the proposals change. Ask what stays the same.

### Room at zero

[D1d printable track and shoe](../output/pdf/room-at-zero.pdf) · In **Help → Annie’s workshop → By question**, choose **Does zero mean touching?** Pick **Read steps** from D1d. Reveal track B after taking a prediction. Use a card if you prefer to leave the page whole.

**After D1, or before timing a motor.** Decide how close a carriage can park while leaving at least 0.50 mm. First find the pencil beside Slide in **Assembly → ASSEMBLY → Structure** on a copy of [Travel390](../../../../examples/annie/motion/Travel390.limo). Leave Motion closed. We are setting one pose. Point to the slider and the fixed stop. Try zero and then +0.50 in **Offsets → Slide offset**. Choose **Check gap** after each change. Cancel. The first pair touches at zero and leaves half a millimeter at +0.50.

**Move the ruler.** Hold two books a finger apart. Let a younger partner keep the books still while you move the zero on a paper strip. “Can I get a new number without making more room?” Switch roles. An older partner can mark where zero and half a space would fall on a second strip. Accept a different zero if they can show how to use it.

**A fresh order.** Open a copy of [Carriage](../../../../examples/annie/motion/Carriage.limo). Ask for a prediction before checking. “The driver wants to park as close as possible. Will the old number do? What could we look at to decide?” Accept a point or gesture. Record the first choice and reason. A child who chooses +0.50 has protected the banner. Ask if there is room to move closer.

**One hint at a time.** First point to the blue and orange marks. “Where do the *surfaces* begin?” If needed, check zero together. “How much room could we give back?” Invite a different proposal before showing one. Ask here can talk through the last check. Save any answer after a hint as supported practice.

**Show me, after their turn.** On Carriage the blue origin sits 1 mm beyond the stop face. Zero leaves 1 mm. +0.50 leaves 1.50 mm. At −0.50, Check gap finds the required 0.50 mm with no overlap. At −1 the solids touch. At −1.25 the offset is within the allowed range, but the solids share 0.25 × 10 × 8 = 20 mm³. At −2 the form rejects the request before measuring. Keep the limits and repair the offset. Cancel discards the draft. Demonstrating these positions earns no independent credit.

**Stretch.** Change the order to *more than* 0.50 mm. Ask for a different setting that works. If settings are whole tenths, −0.4 mm is closest. With continuous choices there is no closest legal position. For a swinging lid, where would you put a post so both endpoints pass but the lid hits it halfway? Separate the pose check, sampled travel and physical testing.

## D1b

[Did the scanner miss it?](../sheets/D1b.svg) · [Record a prediction](../output/pdf/did-the-scanner-miss-it.pdf) · [Editable drives](../../../../examples/annie/motion/Scanner.txt)

**Decide whether to keep the trip.** Start after D1, or ask someone to show a gap with two fingers first. The pretend reader needs the card within 0.80 mm at least once. The card must stay at least 0.50 mm away the entire trip. Touching the reader is one way to fail. Passing the right spot and continuing too far is another. Ask “Can you show me a trip that looks good in both pictures and still goes wrong?”

**Point or act.** Let one person hold a pencil still as the reader. Slide a fingertip across the enlarged scale. Pause it at 1 mm. Have your partner blink while you move it closer and back. “You saw the same place twice. What could my finger have done while your eyes were shut?” Take turns hiding a move. Accept a clear gesture as an explanation of the missing picture. Leave the CAD decision open.

**Make a bet.** On copies of A, B and C use Assembly → Inspect. Choose 0.80 mm, keep Stop at first off and run Swept study at 10 samples per second. All three give a quiet report. Record the first idea, including “we need another picture.” Ask for a time. If someone chooses 0.50 s, find that dot on the sheet. If they only look for overlap, trace the 0.50 mm margin with a pencil. If they want additional pictures, let them choose the rate.

**If the report is quiet.** Before scrolling down, ask “Which times did we actually see?” Point at the two samples around the skipped key. Let a partner move the card one way or the other in between. A key gives you a time to check. It cannot tell you the gap. Take the suggested rate or pick a different one. Would 30 pictures a second catch 0.55 s? Count 16½ spaces. Even a faster setting can miss the turn.

**Show me.** Choose Sweep at 20 Hz on the 10 Hz report, or enter 20 and run Swept study. There’s a new picture at 0.55 s. Use View before and View flag on B, then Return to sweep. The 0.65 mm warning is welcome because the reader has a target range. A reaches the range too, then goes past it to 0.25 mm. It never touches. C still has no flag. Try 1.10 mm with stopping off and read the whole sweep. C stays at least 0.90 mm away. Changing the search range exposes a number without moving the card. “B because it flashed” needs a follow-up. Why reject A if both flashed?

**Use the bars.** In Read steps, tap 10 Hz. Hold a finger over each bar. “What could happen in the empty space?” Try 30, then 20. Accept a finger dipping between the bars. If someone points to 1.00 twice and says the card stood still, let them hide a move between your claps. The bars come from the named copy’s saved slide settings between 0.50 and 0.60 seconds. They stay the same if you edit a separate tab. They describe the drive. Check the body gap on the copy in Inspect.

**A warning can fool us too.** On A, leave the search limit at 0.80 mm and try 30 Hz. There are flags. The closest sample leaves 0.50 mm. Someone says “Just enough!” Ask them to point to the sample at 0.55 s. There isn’t one. Predict what Sweep at 60 Hz might change. View flag now shows 0.75 mm at 0.5167 s. View closest gap shows 0.25 mm at 0.55 s. Try changing only the search limit. Does that repair the drive? Let the learner explain why the first warning, the closest sampled pose and the closest point of a real trip can mean three different things.

**A return ticket.** On a copy of A, treat 0.50 mm as a lower limit. Sweep at 40 Hz. Turn on Annie and choose Ask here → Plan two drives. Before building either idea, act out holding the card and bringing it back. Which can stay within reading distance for a tenth of a second? Which is home again by one second? Open each Creative idea from the original tab, save separately and inspect the last key. The turn at 0.525 s leaves 0.625 mm. The hold buys time but stays away from home. The immediate return starts at 0.525 s and crosses 0.80 mm around 0.596 s. Count the approach too. The card enters near 0.447 s, so even the return spends about 0.149 s in range. A quick return can still work! Try a 0.20 s read instead. Give the return a short pause by adding a second 0.625 mm key at 0.675 s. What else changes when you still need to get home on time?

**Check the assumption.** In Motion, cover the slide values. Predict the turn from the times, or say why you can’t. Uncover one row at a time. Choose View beside each key to compare the placed blocks, then Stop. Which time would your sampling grid miss? Try two keys with the same time. Fix the duplicate before you apply. Changing their order alone won’t break the drive because Apply sorts by time. The two blocks in these files have parallel facing planes and only one translates straight toward the other and back. Their closest approach lies at a turning keyframe. Confirm the gap on the placed solids with Inspect. A rotating arm or a curved drive could come closer between keys. In a real reader we would also need the time required to read, actual placement error and measured response.

**Try a new one without prompts.** Before showing either report, ask how to compare C and D at 20 and 0.80 mm. Record any suggested time or check now. Reading the skipped key or using the suggested rate counts as support. Ask for a check that could make a difference. At 40 the solver catches D’s 0.50 mm gap at 0.525 s. That meets “at least.” It fails “more than.” Now disagree with “60 worked on A, so it will work here.” At 60 Hz the bars on D dip to about 0.63 mm. At 40 one lands right on the 0.50 mm turn. Let a partner change the minimum allowed gap to 0.60 mm and defend a different decision. A last challenge changes both limits. If the closest gap must be from 0.70 through 0.95 mm, C is the only suitable trip. Save a proposed repair separately and check all of its turns.

**Record the help.** Put the initial gesture or prediction and its reason under “My first guess”. Record an adult demonstration, a retry after a clue and an independent decision on D separately. Seeing Annie’s comparison is support. Keep “insufficient information” on the record when it came with a useful next check.

## D1c

[Time strip and record](../output/pdf/did-it-stay-long-enough.pdf) · [Hold](../../../../examples/annie/motion/Hold.limo) · [Back](../../../../examples/annie/motion/Back.limo) · [Two passes](../../../../examples/annie/motion/TwoPasses.limo)

**Choose a drive.** After D1b, or after pointing out a step between pictures, try a label that needs a little time to read. One uninterrupted visit must last at least 0.10 s with a gap of 0.50 to 0.80 mm. Never come closer. Be home at the starting position by 1 s. “I can hold still for the reader. What will happen when the next label comes?”

**Try it with hands.** Hold your palms apart. A fingertip enters the space and waits while your partner says “read it.” If it leaves halfway, start the words again. Try two short visits. Let the other person be the reader and change how slowly they say the words. On the strip, touch adjacent dark dots. If someone multiplies the number of pictures by 0.05, cover all but one. “How much time can you see with just that one picture?” Two dots span one step. Three span two. This strip is a separate example.

**First prediction.** Put a mark beside each idea before trying either. Can the card move while the reader reads? Accept disagreement. If someone says it must stop, ask which part of the order says that. In Inspect choose Clearance 0.80 mm, 200 samples per second and a whole sweep. If stuck, point first to the minimum gap and then to the time of the last key. Ask what each can tell you.

**Show me.** Both proposals reach 0.625 mm at 0.525 s. In Hold short the card stays there. View its last key and its first. Slide back has a shorter sampled span of 0.145 s and is home on time. In these files only one block translates between parallel faces. Its linear approach crosses 0.80 mm at about 0.447 s and the return at 0.596 s. The turn and these two crossings establish one visit of about 0.149 s in the ideal model. A rotating part needs a fresh check. The sampled result alone cannot prove continuous time.

**New order.** Keep Two passes for an independent try. Allow 0.20 s for one read. Ask for a prediction and a reason before opening the answer. At 200 Hz the first and last flags lie 0.77 s apart. Count neither the time away nor two visits added together. The longer run spans 0.120 s. The straight ramps cover 0.90 mm in 0.10 s, so each adds about 0.011 s in range to the 0.10 s pause. Even this visit is too short. The same design passes a 0.10 s read. Can you show a different repair from the one below?

**Repair.** In a copy of Slide back add a key at 0.675 s with the same value, 0.625 mm, as the turning key. Keep the segments linear. Predict what happens to the return speed. Apply, sweep again, and compare the end positions. The return now covers 1.175 mm in 0.325 s instead of 0.475 s. A physical machine also needs time to accelerate, reverse and settle. Record demonstrations, clues and an independent attempt separately. Save the change as a new design.
