# Plunge milling

Use **CAM → Toolpaths → New toolpath → Plunge milling** to rough a pocket with
vertical, overlapping cuts along the setup Z axis. Each operation has a single
floor and can protect multiple islands. It leaves scallops around the walls.
Plan a separate finishing operation if the part needs finished walls or a
finished floor.

## Set up a pocket

1. Choose the setup and a center-cutting flat or bull-nose end mill with a
   flat cutting land. Check the tool record, including flute length and any
   maximum axial depth.
2. Set **Loop count including islands**. Use loop 1 for the outer boundary
   and one more loop for each island. For example, a pocket with two bosses
   needs three loops. **Select every island you want to keep.** The planner
   does not infer islands from other model features.
3. For each loop choose model edges, sketch geometry or manual points. Each
   loop must close in a plane parallel to setup XY. Manual point lists close
   automatically. Keep islands strictly inside the outer loop, with no
   touching, crossing or nesting. Up to 63 islands are supported.
4. Set the heights. **Bottom initially refers to the model bottom.** For a
   blind pocket, set it to the intended pocket floor. Selection-based heights
   use the outer loop. Check the feed, retract and clearance planes against
   the incoming stock.
5. Set the plunge feed, maximum step down and step over. Radial stock to
   leave offsets both the outer wall and the islands. Axial stock to leave
   raises the final cutting plane above Bottom. Both default to 0.2 mm.
6. Regenerate and review the location and layer counts. Simulate against the
   target, inspect remaining stock around corners, islands and narrow areas,
   and review the posted moves before machining. Workpiece simulation does
   not check the shank, holder, fixtures or full machine envelope. Verify
   these separately along with the tooling and cutting conditions.

## How the path is built

The shared Rust CAM planner works in setup coordinates. With the
[Limo kernel](DEVELOPMENT.md#the-limo-kernel-experimental), regeneration
resolves each saved model edge on the rebuilt solid. Sketch references also
resolve independently for each loop. A missing or open reference blocks
regeneration. Manual points stay fixed in setup XY.

The planner intersects rows with lines and vertex circles offset by the full
cutter radius plus radial stock. It checks the cutter disk at every proposed
location. Horizontal walls anchor rows, and locations divide each usable
span evenly. Step over limits both row spacing and spacing within a span.
Its maximum is the flat cutting radius times √2, so adjacent cuts overlap
even at the center of a square grid cell. A bull nose or bevel reduces the
flat radius. This spacing rule does not guarantee complete removal around
irregular boundaries.

Each layer starts from the same set of locations. The layer depths run from
the higher of incoming stock and Top down to Bottom plus axial stock. Every
stroke feeds vertically from the feed plane, retracts along the same axis,
and returns to clearance before moving in XY. The planner uses the existing
stock, approach, travel and program-size checks. It reports an error if no
location fits or if the geometry or motion exceeds the planning limits.

Boundaries are polylines. A full circular island picked as a single analytic
circle uses an enclosing tangent polygon to protect the boss. Other curved
segments use sampled geometry. Check the approximation against the target,
particularly at small allowances. There is no variable-depth floor, tilted
tool axis, stay-down link or automatic feed scheduling.

## CAM document

The operation kind is `plunge2d`. Supply the outer `outline` in setup XY,
`islands` (an array of objects with their own `outline`, or `[]`),
`step_down`, `step_over`, `radial_stock_to_leave` and
`axial_stock_to_leave` alongside the standard operation identity, tool,
height and cutting fields. Each loop can carry an independent `chain_ref`.
Distances in the document are millimeters. The shared cutting record keeps
`feed_xy`, but all cutting moves use `feed_z`. Regenerate after editing
before using the [simulation](CAM_SIM_PLAYBACK.md) or [post](CAM_POSTS.md).
