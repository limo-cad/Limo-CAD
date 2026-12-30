---
type: Concept
title: Inspect the bracket with a section
description: Look inside a solid. Reverse the cutaway to check the same wall from the other side.
status: stable
updated: 2026-12-13
topics: show-me, section_analysis
keywords: section analysis, show-me-section-analysis, compare sections, probe line, inspect a wall, gap, chord, look inside
related_recipes: show-me-section-analysis
---

1. Open Section analysis and choose the prepared bracket body.

2. Choose XZ at Y = 20 mm. The capped cutaway exposes the L section halfway across the 40 mm width.

3. Reverse the retained side. A probe at Z = 20 mm crosses 8 mm of upright material in either view.

4. Close Section analysis to restore the complete body. The original geometry and history stay intact.

Try this if you get stuck
In Solid Modeling, open Check → Section Analysis. A plane outside the body gives no section. Move the slider inside and check the plane and probe axes. Close the panel to restore the whole part.

Try a change
On the 30 × 20 × 8 mm fitting sample, choose XY and set Offset Z to 4 mm. The 6.3 mm hole is centered. Predict the material lengths along X at Probe Y = 10 mm. What if you change only Y to 6 mm?

In Compare, choose Keep line. Look straight at the orange face. As you move the probe, the solid stroke shows the new path through material. The dashed stroke marks the path you kept. The end marks show where material starts and stops. When you change depth, the old reading stays in the bars only. Show all selected bodies to see the paths.

The bars show material at the same scale. The space between two bars is the gap along X. Each Y − step lowers the line by a tenth of the section height. On this sample, take one step to 8 mm and another to 6 mm. Predict the next gap before each step. Restore returns to the kept line. Controls returns to the fields and 2D diagram. At 8 mm, would a gap shorter than 5 mm convince you to enlarge the hole?

Compare your reasoning
At 10 mm the line crosses the center. Each wall is (30 − 6.3) ÷ 2 = 11.85 mm by design. The probe follows a sampled contour. A small difference between readings can come from that approximation. Check the diameter and center in the model before moving the hole. At 8 mm the gap is about 4.87 mm by design. This shorter crossing of a circle is a chord. At 6 mm the line misses the opening and crosses 30 mm of material. The hole is still there.

On your own part, try two parallel lines, then a third between them. A narrow opening can hide between matching readings. For a pocket, hold the probe fixed and change the plane offset instead. A gap that ends inside the part calls for a depth check. With several bodies selected, overlapping material counts once. Check each body at the same coordinates before attributing a wall to one part.
