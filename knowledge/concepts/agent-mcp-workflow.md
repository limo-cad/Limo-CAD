---
type: Concept
title: Limo CAD MCP workflow
description: Use Limo CAD through MCP to build or edit parts, check sketch precision and assembly fit, capture native views, or verify projects and exports.
status: draft
updated: 2026-12-27
topics: mcp, workflow, modeling, sessions, sketch, grid snap, circle
keywords: cad_help, solid_scene, cad_list_all_tools, solid_edit, topology id, headless, cad_attach, unit systems, mm, geometry naming, body name, sketch_set_grid_snap, solid_box, solid box, sketch_add_circle, capture
related_recipes: fillet-basics, mounting-plate, angle-bracket
---

# Limo CAD MCP workflow

Identify the document before editing. Inspect the result of each change before
building on it. Keep the editable `.limo` project and its feature history.
If the CAD tools are unavailable, explain what still needs to run in Limo CAD.

## Check sketch placement as well as size

A circle can have the right diameter and the wrong center. A rectangle can
have the right width and height and start at the wrong corner. When a point
jumps to a grid intersection or two picks land together, check Snap in the
active sketch. Hiding the grid leaves snapping unchanged. For exact coordinates,
turn Snap off and verify the resulting points. Restore the previous setting
before finishing the sketch because it also affects future sketches.

For example, in an XY sketch in mm, a center at (1.37, 0) and a rim point at
(2.97, 0) should give a radius of 1.60. A center at (0, 0) and radius 2.97
indicate that the first point moved. A diameter lock alone cannot fix that.
For guided practice open `concepts.show-me-sketch-circle` or
`concepts.show-me-sketch-rectangle` in Help.

## Choose the document and find tools

- A fresh `--headless` worker owns an independent document. A visible desktop's
  stdio connection targets its visible document once ready. Check
  `cad_session_status` and `cad_document` before writing. Preserve existing work,
  including an unfinished sketch. Use a separate blank document for experiments
  and replay.
- For an existing desktop, use `cad_list_sessions` and `cad_attach` with the
  intended session ID. Where supported, `{"scope":"live"}` lists current
  windows. Launching a desktop already binds it. Confirm the active window,
  document and session after tab changes, file opens, Undo or Redo. Stop if
  the owner is ambiguous. Leave session files to the desktop.
- Use `cad_interface` with `{"action":"inspect"}` for live controls and build
  identity. Record the revision and `build_pair.status` for reports. Only
  `matched` establishes a clean pair.
- Search local guidance with `cad_help`, for example
  `{"action":"search","query":"grid snap"}`. Open a result by ID with
  `{"action":"get","id":"concepts.agent-mcp-workflow"}`. For a truncated
  article, read the matching `limo-cad://knowledge/` resource.
- Soft focus narrows the advertised tools. Out-of-focus tools remain callable.
  Check `cad_list_all_tools` for the installed schemas. Use `query` for search
  and `name` for exact lookup when supported, or `{}` for the full catalog.
  `cad_list_focus_areas` and `cad_set_focus` adjust disclosure. Call the named
  tool or use `cad_interface` with `action` set to `execute` and the discovered
  `group`, `operation` and `arguments`.

## Build and inspect

1. Confirm the source revision, units (default mm), axes, origin and sketch
   plane. Convert vendor dimensions once. Name sketches and use driving
   dimensions for values that will change. Reference dimensions report results.
2. After `sketch_begin`, read `sketch_active` and record `grid_snap`. For
   exact input call `sketch_set_grid_snap` with `{"enabled":false}` while the
   sketch is active. Check the returned setting. `ctrl_held` can still allow
   grid rounding. A rejected toggle outside a sketch can change the preference,
   so check the next sketch before drawing.
3. For the circle above, call `sketch_add_circle` with
   `{"mode":"center_diameter","p1":{"x":1.37,"y":0},"p2":{"x":2.97,"y":0}}`.
   Check the entities in `sketch_active`, including the center and radius.
   Restore any temporary snap change while still editing. Use `sketch_finish`
   before creating a solid.
4. Inspect `solid_scene` and `cad_document` between edits. Check feature errors,
   body membership and measured bounds. For `solid_box`, compare the minimum
   corner and extents against the request. If it fails to find the rectangle
   corner, check `sketch_active` before retrying or saving. Resolve any partial
   work you created first. An explicit rectangle with Snap off followed by an
   extrude lets you check placement before making the solid.
5. Use returned body, face and edge IDs from the same body. Re-read topology IDs
   after a rebuild or Boolean. Read definitions before and after `solid_edit_*`
   operations such as `solid_edit_extrude` or `solid_edit_fillet`. For desktop
   Undo or Redo inspect `state.history` and use `cad_interface` with
   `{"action":"history","command":"undo"}` or the corresponding `redo`.

## Resolve incomplete operations

- Check transport errors, MCP `isError` and the action's own status. For live
  UI actions require `status` of `applied`, then check the effect. For a custom
  stdio client, continuously drain piped stderr separately from protocol output.
  Keep a bounded diagnostic tail and record elapsed time per call.
- Attached modeling normally submits and waits for application. For a pending
  `cad_route` request, poll with `action` set to `status` and the original ticket.
  A `batch` of supported operations can stop after applying earlier edits.
  Check each receipt. On an unresolved timeout, report the last confirmed
  change and keep the ticket for reconciliation.
- After a timeout or blocked read, inspect ownership, pending work and the
  latest receipt. An active sketch can be newer than the completed model.
  Once the completed snapshot is published, use `cad_refresh` if stale and
  retry the read. Never repeat an uncertain edit or an entire partial batch.

## Review geometry and views

- Check solved occurrence membership and poses. With `assembly_interference_check`,
  an empty selection checks visible occurrences. Verify the intended pairs and
  clearance threshold. Review overlap, contact and small positive gaps separately
  against mating intent and tolerances. Model checks alone cannot prove physical fit.
- Read `project_visibility` first. `construction_set_visibility` with only
  `{"visible":false}` hides all retained sketches and datum planes. Use selectors
  for a subset and restore prior visibility after a temporary change.
- Read `named_views` before `upsert_named_view`. Reusing a name replaces
  the entire saved view. For a **new name**, copy `camera`, `visible_body_ids`,
  `part_offsets` and any supported `occurrence_offsets` and `copy_selections`
  from the live inspection's `view_state`. Add `name` and omit inspection-only
  fields. If the camera is null, return to the modeling viewport. In headless
  mode supply the visible IDs and a camera with `position`, `target` and `up`.
- To **update an existing view**, start with its exact entry in `named_views`
  and keep the fields accepted by the running tool. For a camera-only update,
  replace only `camera`. Preserve the name, visibility, offsets, `print_layout`,
  the full `print_bed` and `copy_selections` where supported. If a saved
  setting cannot be preserved, stop before overwriting the view. Read
  `named_views` again to verify the changes and unchanged settings. Use
  `recall_named_view` to check the result. Display offsets leave solids unchanged.
- For a native image use `cad_interface` with `action` set to `capture` and a
  fresh absolute PNG `path` in an existing directory on the CAD host. Opt into
  `overwrite` only for intended replacements. Check the applied receipt's
  `value.path`, dimensions and `source` (`bevy_window`), then inspect the new
  image. Include a section through critical interfaces. See `concepts.validate-before-show`.

## Verify the handoff

- Save with desktop `cad_interface` using `action` set to `file`, `command` set
  to `save` and an absolute `.limo` path. Reopen independently and verify history,
  geometry, named views and drawing scope. For a headless model round trip,
  pass the exact `cad_project_model` string as `model_json` to
  `cad_load_project_model` in a separate document. Decode the transport envelope
  once. A model string alone is not a complete project archive.
- For requested replay, use `cad_interface` action `export_script` and check
  fidelity and staleness. A `cad_script` call trace is a debugging record.
  Run the version 1 `.limo.jsonc` with action `script` in a blank document.
  Supply real embedded data or resolvable inputs. Check the executed assertions,
  warnings and final geometry. A successful run with no checks verifies only
  execution.
- For STEP, compare the planned body and instance list with the export selection.
  `solid_export_step` needs solved `occurrences` for placed copies. Reimport into a
  fresh document and check bounds and critical features. A compound can combine
  many bodies, and matching outer bounds can hide an omitted internal part.
  For print packages prefer 3MF when supported. See `concepts.export-print`
  and `concepts.adversarial-mesh-audit`.
- To leave a window open, end the binding with `cad_detach`. On a desktop
  connection, select a target again before modeling.
- To close an owned desktop when authorized, stay attached and use
  `cad_interface` with `{"action":"window","mode":"close"}`. The window action
  takes `mode`. Reserve `command` for actions such as file operations. Honor save
  prompts and verify exit of that specific process. An applied close receipt
  only acknowledges the request. Never shut down windows by process name.
