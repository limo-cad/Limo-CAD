# F1 · The lid that fits one pin at a time

**What counts as a fit?** A small box has two rigid Ø6 mm pins exactly 24 mm apart. The lid must drop straight down over both together. Its long edge stays parallel to the pin pair. We want a little room on both pins. We also want the lid to stay in line. A design with a huge hole could do one job and fail the other.

Start with the [pin strip in the workbook](../../../assets/annie/learning/sheets/F1.svg) under **Help → Annie’s workshop → F1**. Then open local copies of the studies below in Limo CAD. The letters below identify a new set of six designs. They are independent practice files with no Annie score. An adult can drive the controls while the learner chooses which result to check. Keep all three bodies visible for inspection. These models show the pins **inside** the lid at a particular alignment. Do not print the three bodies as one piece.

## Make a prediction before opening each pair

1. **[A](LidA.limo) and [F](LidF.limo)** both have two 6.3 mm openings. Find the left pin in Top view. Can you keep it centered while fitting the right pin? Measure center to center. Which number would you change first?
2. **[B](LidB.limo) and [C](LidC.limo)** have exactly the same amount of material removed. Each right opening is a 7.3 × 6.3 mm rounded slot. Point where the second pin needs space. Which way should the slot run? Try to make a case for the other one.
3. **[D](LidD.limo) and [E](LidE.limo)** share their spacing error between the two pins. One lid has wider holes. Does it have more room at the tightest point? Predict a winner before opening Inspect.

**First visit.** Use two fingers on one hand. Keep them the same distance apart. Have the adult move the paper under them. “Where should I give your second finger a little extra space?” Let the learner turn a paper slot. A point, gesture or drawing can be the explanation.

**Second visit.** Decide if halving the thickness would rescue a jam. On a copy, open **Extrude1** in Design History, change 4 to 2 mm and apply. Leave Extrude2 and Extrude3 alone. Repeat the check. What changed about the amount of material in the way? What changed about the direction the pin needs to move?

## Inspect a copy

Choose **+Z** for Top. Select the **ASSEMBLY** tool with the blocks icon beside Joint. In the left panel choose **Inspect**, set **Clearance** to **0.4 mm** and choose **Check current**. Look at the two lines separately. Body1 is the lid, Body2 the first pin and Body3 the second. **Clearance** measures the nearest gap in millimeters. **Overlap** measures the volume of solid material trying to occupy the same space in cubic millimeters.

**“It’s red. Did we crash?”** Compare [B](../../../docs/qualification/annie/rim-reading/along.png), [C](../../../docs/qualification/annie/rim-reading/across.png) and [E](../../../docs/qualification/annie/rim-reading/touching.png). Read the word and the units. Which pin, if any, would need to push through solid material? In B change only the clearance setting to **0.1 mm**, then [check again](../../../docs/qualification/annie/rim-reading/narrow.png). What moved? What did the inspector start accepting? Could the same change rescue C?

The 0.4 mm setting asks the inspector to flag even small positive gaps. It does not add room to the part. Ask for the minimum gap a customer wants before deciding to accept one.

| Copy | My prediction | What did the second pin do? | What would I change? |
| --- | --- | --- | --- |
| A or F | | | |
| B or C | | | |
| D or E | | | |

<details>
<summary>Parent key · check the explanation as well as the answer</summary>

The plate is 48 × 20 × 4 mm. Round openings are Ø6.3 mm except on E. The first opening is centered at (12, 10). The second center lies on the same line. Each pin is 4 mm tall. Shift means how far **both** pins have been moved to the right relative to a first pin at (12, 10). The results below are measured in Limo CAD on the supplied files.

| Lid | Center spacing, mm | Shift, mm | First gap, mm | Second gap, mm | Overlap at second pin, mm³ |
| --- | ---: | ---: | ---: | ---: | ---: |
| A · round | 24.4 | 0 | 0.15 | 0 | 4.73858 |
| B · slot along pins | 24.4 | 0 | 0.15 | 0.15 | 0 |
| C · slot across pins | 24.4 | 0 | 0.15 | 0 | 1.86992 |
| D · nearer centers | 24.2 | 0.1 | 0.05 | 0.05 | 0 |
| E · both Ø6.4 | 24.4 | 0.2 | 0 | 0 | 0 |
| F · correct spacing | 24 | 0 | 0.15 | 0.15 | 0 |

**“I’d slide A over a bit.”** A useful idea. Each hole has (6.3 − 6) ÷ 2 = 0.15 mm of room on one side. Even using both allowances, the pair can absorb 0.30 of a 0.40 mm spacing difference. Try that idea on D. Using 0.10 at each hole leaves 0.05 at the closest point.

**“C makes the error smaller.”** Yes, the overlap volume falls. The narrow direction still blocks the pin. An extra half millimeter at each end of B gives the required freedom along the pin line while keeping the original width. A short pin or a thinner lid changes the volume of the clash. At 2 mm thick A overlaps by 2.36929 mm³ and C by 0.93496 mm³. Both still clash.

**“E passed.”** It has no volume in common with the pins. It touches both at the limiting points. There is no margin for a bump there. F offers the same nearest clearance as B for this pair. F locates in both directions, B accommodates more spacing variation. Ask which design they would choose if the next box had a slightly different pin spacing.

**Change the problem.** If the second opening is displaced upward by 0.4 mm instead, with horizontal spacing correct and orientation held fixed, which way would you run the slot? Across the pins. Ask for a new drawing with the direction of the error marked. A physical result would need a separate supervised test.

</details>

## Reproduce the checks

The [Windows Rust trial](../../../desktop/tests/annie_stage.rs) named `annie_two_pins` reopens all six files in private profiles. It identifies the actual cylindrical walls in `solid_scene`, verifies both pin centers and radii and calls `assembly_interference_check` with a reporting distance of 0.4 mm before and after the thickness change. It checks both pairs, saves a separate copy and compares the source bytes. These are static placements. No motion constraint joins the two separate pin bodies. If editing the positions, keep their separation fixed.

[Lesson](../../../docs/agentic/annie-workshop.md#f1--the-lid-with-two-pins) · [Why sharing the error can work](../../../assets/annie/learning/tutor/fit.md#f1) · [Windows trial](../../../docs/agentic/annie-rim-windows.md#two-pins)
