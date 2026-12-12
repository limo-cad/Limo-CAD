# Adversarial review of Annie’s workshop

For the subsequent content-only rounds see [simulated learner rehearsals](annie-rehearsals.md) and [findings on Synthesis Tutor](annie-synthesis.md). The software checks below predate those revisions.

The first round used separate reviews of learning design, engineering knowledge and native CAD integration. A fourth reviewer challenged the revisions, including attempts to earn a pass without understanding the idea. These were source reviews. The [Windows trials](annie-windows.md) exercised the resulting software. No child participated.

## Round one · Can a learner succeed for the wrong reason?

| Challenge | Change in the workshop | Corresponding check in Limo CAD |
| --- | --- | --- |
| Copy an answer from a prompt or script | Ask what changes before giving the procedure. Remove setup notes that describe the answer. | Require an initial prediction. The axle asks how many gaps and leaves the diameter for the learner to work out. |
| Pass immediately from an old selection or view | Let the learner see a starting view and make a deliberate change. | Reset a preexisting Top view or whole-body pick. Require the current body and a new measurement. |
| Infer understanding from a completed shape | Separate a correct result from a reasoned prediction on a new part. Keep first attempts, retries and adult help distinct. | After each CAD check ask a changed question. Keep first-choice correctness through retries. |
| Call a measured cylinder a good printed fit | Compare drawing allowance with an actual pin, bore and cooled pair. Allow every candidate to fail. | Check the centered through-hole and surrounding stock. A starter script checks radius and center. The native assessor additionally checks the completed feature chain. |
| Give credit for recalling where a button is | Accept a child directing an adult. Invite a sketch or a gesture as evidence. | Score the model and chosen answer separately. A button label no longer decides which action is available. |

## Round two · Try to defeat the revised checks

- **Always switch sides after the first correct answer.** That strategy worked for all six follow-ups. The revised set covers all four combinations of answer positions. Another test uses fresh cases without choices. Example C2 changes both the axle and its allowance. Remembering “add 0.3” now produces the wrong answer.
- **Prove that a square will stay square by showing zero degrees of freedom.** Two fully constrained 25 mm squares look identical. The same edit changes one width alone and both dimensions of the other. This is why the learner must find the relation before editing.
- **Change the angle while deciding.** A1 used to drop the follow-up at Front. The observation now survives a view change. The demonstration uses the real camera, then requires the learner to repeat the move. The next revision clears the observation.
- **Pick a face and take credit for its parent solid.** A2 rejects subentity selections. The report must match the owner, revision and body. A wrong whole-body size cannot pass. During Measure, the report identifies the target even if the viewport selection clears.
- **Break a good model while recovering.** Undo can discard an unrelated edit after hiding a body or rejecting a command. Check visibility and History before reversing anything. B5 distinguishes a refusal, a failed rebuild, deleted dependents and rollback. B4 keeps End practice available on the practice note.
- **Compare unlike coupons.** Moving from a three-bore ladder to a single-hole plate changed several variables. The depth experiment now compares otherwise matching ladders and the same pin. Orientation is a separate trial.
- **Treat a short clearance sample as a motion guarantee.** D1 asks for a stop with a positive gap. Check a second threshold and inspect the start pose. The parked assembly and driven time zero can differ. Sampled sweeps can miss events between frames.

## What changed in the software after dogfooding

The muted handoff left a playback banner over the new activity. Hiding finished playback now works independently of narration. A rejected Hole interrupts the exercise and **Back to lesson** restores the question. A later rejection on the same revision carries its own event. Optional coaching also checks current settings and grid visibility. The extra lesson caption and **Read aloud** use the same shortened coaching text.

Use **Why?** after the changed question to invite an explanation. The worked case stays on screen and the control does not edit the design. The [concept cards](../../assets/annie/learning/concepts.json) have their own references in bundled Help. Review them separately from the [teaching sequence](../../assets/annie/learning/course.json) and [assessment code](../../desktop/src/session_bridge/native_interface/controller/annie_tutor/assessment.rs).

## What would count as improvement for the family?

The adult can operate the mouse, read numbers and hold parts. Record each of those separately from a clue about the engineering decision. Choose one observed difficulty, change one thing, and use a fresh problem with the same underlying rule. Compare the need for conceptual hints, the child’s reason and willingness to continue. A faster click alone is inconclusive. The [blank record](annie-workshop.md#supervised-rounds) is for future supervised use. No date is assumed.
