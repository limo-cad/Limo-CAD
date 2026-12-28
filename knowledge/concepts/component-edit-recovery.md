---
type: Concept
title: Edit a shared component and repair a failed sketch rebuild
description: Undo a wrong dimension or recover a missing profile after sketch_finish reports rebuild_errors or model_error.
status: draft
updated: 2026-12-26
topics: assembly, sketch, dimensions, undo, mcp
keywords: in place editing, selected occurrence, shared definition, driving dimension, wrong dimension, sketch undo, sketch_finish, rebuild_errors, model_error, broken history reference, profile 0 was not found, missing profile, sketch_profiles, solid_edit_extrude
related_recipes: component-edit-recovery, repeated-bracket-assembly
---

# Edit a shared component and repair a failed sketch rebuild

## Finish applied the edit but the solid disappeared

If `sketch_finish` returns a nonempty `rebuild_errors` list or a `model_error`
message, the sketch is already closed. Stop before measuring, exporting or
making another dependent edit. Do not repeat Finish. The edit is in memory.
Save a separate copy if you need to keep the broken state for diagnosis.

For **Broken history reference** or **profile 0 was not found** on an extrusion,
use the failed feature ID from `rebuild_errors` or inspect `cad_document`.

1. Reopen the sketch by name with `sketch_edit`. Omit `occurrence_id` if the
   missing solid prevents picking the occurrence.
2. Close the gap and finish the edit. A replacement edge can give the closed
   profile a new index. If the same extrusion still fails, inspect
   `sketch_profiles` and identify the intended region by its shape and size.
3. In the existing extrusion, select the repaired profile. With
   `solid_edit_extrude`, preserve the original extent, operation and targets
   and pass the current profile index. Recomputing the obsolete selection
   alone cannot repair it.
4. Check `solid_scene` for the expected body and no errors. For a shared part,
   check the placements in `assembly_solution` before continuing.

## Correct a dimension while editing

Open **Scripts**, select **Edit a shared part in place and recover a wrong
dimension**, and choose **Run in new design**. Pause or Step at the chapter notes
to inspect the sketch, the rotated repeat and the changed dimension. Maximum
rate executes the same source and final checks without presentation waits.

An occurrence is a placed reference to a component definition. Select the part
occurrence, then edit its driving sketch. Other occurrences fade while that
part remains opaque. The camera, picking and dimension annotations use the
selected placement; the sketch solver and saved sources keep definition-local
coordinates. Finish rebuilds the solid shared by the occurrences.

If an entered driving value is valid but wrong, use sketch **Undo** before
finishing. It restores the previous solved geometry and dimension values.
Enter the intended expression and finish. Correct any expression or constraint
error before leaving the sketch.
Undo during an active sketch applies to that sketch. Document history outside
the sketch remains a separate control.

The lesson grounds the rotated occurrence. Grounding selects one root occurrence;
the original remains free at its authored placement. The final checks require
that specific warning. Use the repeated bracket assembly lesson to practice
constrained mating references; a solved display alone does not establish that
every component is constrained.

Save the `.limo` project, reopen it, select the repeated occurrence and re-enter
the sketch. Its local driving dimension and shared placements remain editable.
Keep the `.limo.jsonc` source to explain and reproduce the construction.

With MCP, pass the sketch name and optional occurrence ID to `sketch_edit`.
Use `sketch_edit_dimension` with `constraint_id` and `text`, or `sketch_undo`
to undo the last sketch command. Finish before changing assembly placement.
