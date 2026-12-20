# What did I pick?

**Try it.** Turn on Annie. In **Help → Annie’s workshop**, choose **A2 · Can the parcel get through? → Open CAD job → Run in new design**. After predicting, click the top surface. Choose **Questions → Type a question** and ask “What did I pick?” Return to the task. Try a straight edge and ask again. Click empty space, select Body1 in the Browser and ask once more.

## The clue that fooled us

**Body1 lights up all three times.** A face or an edge also identifies the solid it belongs to. The earlier tutor correctly withheld credit but used one generic prompt, even when a child picked an edge. The new [lesson](../../assets/annie/learning/course.json) gives a different reason for each pick. Try [the wrong parcel](../../assets/annie/learning/tutor/look.md#the-wrong-parcel) with two books. Does adding a second book spoil your paper, your ribbon or your delivery?

| Pick on the same tile | Annie’s answer | What you can check |
| --- | --- | --- |
| [Face](../qualification/annie/selection/ask-face.png) | Paper to cover a surface | The highlight fills a patch. The readout estimates 600 mm². A second book can change the height without changing its top. |
| [Edge](../qualification/annie/selection/ask-edge.png) | String along a line | The straight edge is 30 mm long. Two different boxes can share that edge length. |
| [Body1](../qualification/annie/selection/ask-whole.png) | Follow three directions from a corner | Return to the task. Use [Inspect](../qualification/annie/selection/measure.png), find 30 × 20 × 8 mm, then close Measure. Which two sizes matter if the 30 points along the trip? |

The test picked a face at (15, 10, 8) mm and then the front top edge at (15, 0, 8) mm. Both picks belonged to one body. Neither qualified for inspection. All three answers used revision 6. Asking changed neither the grade nor the geometry. The Body appearance popup covered part of the tile after clicking Body1. There was no need to apply a material or change the color. Only the whole-body report at that revision could advance the lesson. See the [guided course](annie-learning.md) and the [Rust driver](../../desktop/tests/annie_stage.rs).

## When the learner is working quietly

A separate Rust trial used a private 960 × 680 Windows client in Top view on a copy of the [three-hole guide](../../examples/annie/pin-fit-ladder.limo). No lesson was open. I compared settled frames after native viewport clicks with no changes to the model. The Browser kept identifying Body1. Annie stayed clear of all three openings. The selection panel at the right can overlap the lower corner of the guide.

| Comparison in world mm at Z = 4 | Native result | Changed pixels near the eyes |
| --- | --- | --- |
| [Upper](../qualification/annie/selection/upper.png) (2, 16) and [lower](../qualification/annie/selection/lower.png) (2, 2) | Same face ID, different picked points | 183 |
| [Far edge](../qualification/annie/selection/outer.png) (14, 18) and [near edge](../qualification/annie/selection/inner.png) (14, 0) | Different 48 mm straight edges | 171 |
| [First rim](../qualification/annie/selection/first.png) (8, 12) and [last rim](../qualification/annie/selection/last.png) (40, 12.3) | Different circles. Radii 3 and 3.3 mm | 161 |
| Clear through the first opening, then repeat the upper pick | Recreated the original idle pose, then the first pose | 0 against each corresponding frame |

The comparison counted unequal RGB pixels in the 45 × 20 box starting at (293, 448), measured from the top left of the captured client. For each pair there were **zero** other changed pixels in the 129 × 110 character region starting at (252, 415). [Turning Annie off](../qualification/annie/selection/off.png) removed the character and kept the face selected. The observation shows repeatable eye movement. It cannot tell us if a learner notices or understands that motion. The trial took 20.42 s.

## Build and limits

Windows x64 release application [a2e3d322](https://github.com/limo-cad/Limo-CAD/commit/a2e3d3225203f821d17f70fbd90f43357243b86e), SHA-256 `97cd9e4677044b9cf76235f760d665022852504d11a6d76d024c158f737f9493`. Each window had a new configuration, private sessions and copied design. The original sample and starting copy were checked byte for byte.

The [two Windows trials](annie-character.md#reproduce-on-windows) ran serially against this release executable in 256.61 s. One started B5 from Help, verified that Show me actually went from 3 to 2 and back to 3 and returned to the unchanged, unscored plate. The other exercised eleven lessons, 18 typed local questions, rejected commands, three [Creative designs](annie-cart-windows.md), both [guide depths](annie-ladder-windows.md) and slider motion. The [history exercise](annie-history-windows.md) records the earlier full playback investigation.

The separate Windows desktop library run passed 1,281 tests with 24 ignored. Strict desktop Clippy passed on all targets and features with dependencies excluded. The [earlier dependency audit](annie-questions-windows.md#what-changed-after-testing) remains separate.

The [earlier Grok session](annie-windows.md) is separate. No additional inference, printer job or account operation was requested. No user design or shared installation was changed. [Parent-led observations](annie-workshop.md#supervised-rounds), the [physical fit record](../../examples/annie/print/README.md), changes informed by those observations and retesting remain open without a date.
