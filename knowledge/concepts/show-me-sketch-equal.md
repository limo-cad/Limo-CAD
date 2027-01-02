---
type: Concept
title: Equal
description: Link the sizes of two mounting circles without merging their centers.
status: stable
updated: 2026-10-23
topics: show-me, sketch, sketch_equal
keywords: sketch equal, show-me-sketch-constraints
related_recipes: show-me-sketch-constraints
---

1. The circle at (16,20) has radius 2; the circle at (24,28) has radius 3.

2. Select the two circular boundaries, not their centers.

3. Choose Equal. The solver adjusts their radii to a shared size.

4. The circles remain separate but have equal radii. A later size change can drive both through this relation.

Try this if you get stuck
If only one circle responds, inspect the equality relation and competing dimensions.

Try a change
Will equal radii keep the centers together when you drag one?

Compare your reasoning
Equal controls size. Use Concentric to share a center, then move one center and check the other.
