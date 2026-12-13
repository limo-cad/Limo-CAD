---
type: Concept
title: Fix/UnFix
description: Lock a circle's position and radius, then release that same geometry.
status: stable
updated: 2026-10-23
topics: show-me, sketch, sketch_fix_unfix
keywords: sketch fix unfix, show-me-sketch-constraints
related_recipes: show-me-sketch-constraints
---

1. The R4 circle at (20,20) is unconstrained. Select its circular boundary.

2. Choose Fix/UnFix once to lock the circle at its current position and size.

3. The fixed snapshot shows fully defined geometry. Select the same circle and choose Fix/UnFix again.

4. The circle stays at its last position but is free to edit again; its Fix relationship has been removed.

Try this if you get stuck
If a circle remains locked after UnFix, inspect its dimensions and other constraints.

Try a change
Which single dimension could replace a full lock while leaving the center movable?

Compare your reasoning
Set the radius to 4 mm or diameter to 8 mm. With no position constraints the center can still move.
