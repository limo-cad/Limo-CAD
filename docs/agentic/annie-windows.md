# Windows workshop check

## Live workbench and solver checks

Windows x64 MSVC release with native computer control, application source **6c555ff0f04a9fd7290b73b6b2785e3cd3cceb45**. SHA-256 **9939680d3610e6755d845282710fa7b495f0bd0fd3b7888a5e5605734d85b1da**. All probes used separate config and session directories and copies of practice files. The [inspection guide](annie-learning.md#inspect-the-live-workbench) describes the data available through desktop MCP.

- **A2 and the course.** Completed all six native lessons, including a wrong prediction, Show me, the 17.25 mm post-pass edit and both half-gap mistakes. Selecting Body1 left Next lesson unavailable. The [measured tile](../qualification/annie/05-measured.png) passed on a 30 × 20 × 8 mm whole-body report. The report survived closing Measure. Opening another practice tab also at revision 6 showed no previous measurement. Speech was observed and mute worked.
- **Draft versus committed.** At revision 9 a committed axle bore of 8.3 mm was followed by a HoleDiameter input of 8.15. The preview reported the input with no committed scene. Revision 10 exposed a rebuilt cylinder of 8.15 mm, matching solid_scene. Annie explained the two gaps. Returning to 8.3 passed.
- **Outside lessons.** The plate measured 60 × 40 × 6 mm. A Hole on missing face 999999 left revision 1 and the measurement intact while setting the rejection flag. The subsequent solid_edit_extrude advanced to revision 2 and retired both. Verified separate 4.8 and 7.5 mm stock drafts, compact and wide plates and a fit ladder. The three cylinder diameters in Annie’s snapshot matched the actual 6, 6.3 and 6.6 mm faces. Turning Annie off removed state.annie. The source archive hash stayed unchanged.
- **B2 in a blank design.** Calling sketch operations individually let us inspect each transition. A 20 mm square drawn as a rectangle had two degrees of freedom. Equal brought it to one. The first driving dimension brought it to zero. Setting that driver to 25 produced a 25 × 25 × 10 mm solid. Removing Equal restored one degree of freedom. A second driver of 20 produced zero and a 25 × 20 × 10 mm solid. The active sketch exposed the relationship and driver values. The suggested tools included sketch_add_dimension while sketching and solid_scene after Extrude.
- **Transfer.** Reopened copies of both saved designs in separate Windows processes. Editing just the 25 mm dimension to 27 yielded 27 × 27 × 10 and 27 × 20 × 10 mm respectively. Both scenes had zero errors. The original archives and test copies kept their hashes. The [lesson card](annie-workshop.md#b2--square-lid-or-rectangular-shelf) links the two saved starting points.
- **What failed during development.** On bec770ff a valid selection stayed in “Pick the tile.” A render counter had been compared to an engine revision. The fix checks the installed document owner and engine receipt. On 3e17858d an attached stock edit appeared as “inbox.” The bridge now uses the applied operation name. Earlier trial processes that exceeded the runner’s exit deadline were stopped individually. Those runs are excluded from clean exit evidence.
- **Build and cleanup.** Strict release Clippy passed for the native library and binary. All three focused Annie tests passed. The course, solver, reopen trials and a Creative repeat exited normally. Multi-tab shutdown remains slow. One Creative run reached the native close receipt and exceeded 45 seconds. A repeat with a 90 second allowance exited with code zero about 52 seconds after the last save. Holding stdin open did not prevent another 35 second timeout. No isolated test process remains. The installed application and user work were left alone.
- **Scope.** These checks were local. The authenticated run below covers an earlier executable. The new stale-answer checks have not been exercised with a live provider. The family trial and physical print remain future work.

## Earlier application builds

Application source **40320cb1090a82ee640acb457a848ef3f3a866d8**, Windows x64 MSVC release with native computer control. SHA-256 of the executable was `67b61ffbab9867a5ac24cd5e286a07af69cb1ad5db8e9f442fe5e3396959921e`. The publication commit adds documentation, captures and saved examples only.

## Follow-up Windows run

Application source **18777bb093ca0a04d720252ee4e1bf59aa5a1a69**, same Windows release configuration. Executable SHA-256 `b018c4855a6fb3cf0bc6dbe59d86411578ff0d363514db8ddf6ec862047efebd`. The build reported a modified worktree. The only differences were eight existing untracked concept files. The earlier captures below belong to 40320cb1.

- **Recheck a pass.** After the correct 16 mm edit, changing depth to 17.25 removed Next lesson and elicited a 1.25 mm reduction. The solid measured 30 × 20 × 17.25. Returning to 16 restored progression.
- **Teach the missed step.** On the first run, 6.15 and 8.15 mm each got a generic 0.15 mm correction. The second build explained that 0.15 mm was spread across the entire diameter and prompted “Gap, pin, gap.” The two rebuilt cylinders passed at 6.3 and 8.3 mm. After ending the lesson, a new 10.3 mm bore measured 5.15 mm in radius at (15, 10). The original archive hash matched throughout.
- **Catalog.** Hosted native jobs on 14d535c5 passed lint but failed the same Fillet-first assertion on three platforms. Scripts now keeps Fillet first and follows Learn’s course order. All six local native catalog tests passed, including the new order assertion. The rebuilt app completed all six activities, narration, Show me, and the separate disconnected disable check. Strict native Clippy and 27 focused tests passed.
- **Account.** The device request on 40320cb1 timed out before discovery. No coaching payload was submitted. The subsequent authenticated run below used 18777bb0. Alert 196 was still open on 14d535c5. The CLI now serializes a dedicated public model list containing only static identifiers. A synthetic credential-shaped ID was absent from the serialized result. Hosted confirmation remains open.
- **Family trials.** Future, unscheduled work. These are developer observations only.

## In the workbench

Use the [workshop cards](annie-workshop.md) with a separate profile and session registry, an untouched sample and local Annie preview. Start disabled. Use native controls through the desktop MCP session, run each script in a new design, then refresh the active publication before reading solid_scene and cad_compare_solids. Wait for the heartbeat when changing tabs. Two early probes raced publication. Retrying the attach on that condition fixed the probes.

- **Prediction** [Windows capture](../qualification/annie/01-predict.png). Annie raises a brow and offers “Wider too or Only taller?” Windows speech started and completed. Text and buttons were usable while muted.
- **Mistake** [Windows capture](../qualification/annie/02-hint.png). “Wider too” left the model unchanged. The opposite brow lifts and Annie suggests picturing a stack of tiles. The expression is subtle at 1360 × 860. Show me opened the Extrude demonstration and returned without changing the practice part. At 12 mm Annie asked for 4 more.
- **Verification** [Windows capture](../qualification/annie/03-completed.png). The rebuilt tile measured 30 × 20 × 16 mm. Annie raised a mitt and asked which step controls width. Top and Body1 selection in the other exercises left their model data unchanged.
- **Quiet** Orbit and Top changed the camera while keeping the model and finding. Turning Annie off removed the card. Dismissal held after a new rejection was dismissed. These checks did not measure whether a child noticed the gestures.
- **Revision** Hole on missing face 999999 produced a support-face check. The original 6 mm stock yielded 4.8 and 7.5 mm drafts. Changing the scratch source to 8 refreshed the proposal to 6.4. The copied archive retained SHA-256 `753aa9e5b3e854ccadecc0d2189d425b4c27733bd75f300cff812a3107d67f2b`.

## What changed after trying it

On 6c9a2b46 the first axle prompt supplied the answer and a miss gave three unnecessary decimal places. On the second build the first prompt asks for a diameter with 0.15 mm on each side. A trial at 8.6 elicited “shrink the bore by 0.3 mm.” At 8.3 the actual cylinder passed. An earlier 5 mm attempt asked for 1 mm more. Solid checks also found the 6 and 6.3 mm cylinders at (15, 10). Six native lessons passed. This is developer retesting.

The compact and wide plates had 24 and 50 mm pitch but shared Ø5.5 bores. Both fail the Ø6 pin brief. The new ladder produced one solid with Ø6, 6.3 and 6.6 at X = 8, 24 and 40. Reloaded the model from each saved [ladder](../../examples/annie/pin-fit-ladder.limo), [axle coupon](../../examples/annie/axle.limo), [fit coupon](../../examples/annie/print-fit.limo) and [tile](../../examples/annie/tile.limo) in fresh headless sessions of the same executable. Editing depth to 10 rebuilt each without errors and preserved all bore diameters.

Box width replay returned 20 × 20 × 10, 25 × 25 × 10 and 25 × 20 × 10. Edge practice replay passed. The vise coupon completed 147 steps and 18 checks. The slider study sampled 21 poses at 20 Hz and found contact at 0.8 s and 80 mm³ peak overlap. The static joint already touched, so D1 distinguishes it from the driven initial pose.

## Release boundaries

Strict native library and binary Clippy passed, along with 12 Annie AI, 6 recipe and 9 publication tests. The prior three native jobs shared a large enum and identity map. Both ZIP jobs lacked unzip. Prior RustSec reports flagged serde_json 1.0.154 in all four workspaces. Dependency remediation and the media exporter alerts remain separate.

CodeQL 196 pointed at printing the model catalog. Authorization was sent as a request header. Previously the CLI projected response IDs and a known recommendation. It now emits only supported static names matched against the catalog. A synthetic echoed bearer ID is excluded. Redirected CLI stderr hides device codes and prefilled links. GitHub subsequently reported the most recent instance of CodeQL 196 as fixed on 01be9a44.

## Authenticated desktop trial

The disconnected production profile exposed Reconnect and allowed Annie to be turned off. In a separate isolated profile, the account holder approved device sign-in on the 18777bb0 Windows executable identified above. Discovery returned four models and selected **grok-4.7**. One Ask Annie request reviewed the copied mounting plate. The desktop suggested measuring from the bore wall to the X = 0 face and comparing the remaining material with the design requirement.

An independent local replay of the saved sample returned one solid without errors, bounded by (0, 0, 0) and (60, 40, 6) mm. The cylindrical wall had radius 5 mm and axis through X = 6, Y = 20 mm. Subtracting the radius from the center distance confirms **1 mm** of material. This supports the suggested check. It does not establish how much material the load requires.

At 1360 × 860, the sidebar shortened both sentences with ellipses. The native inspection receipt retained the full answer. A future local replay should check that the complete explanation can be read with sound off.

After a clean exit, the same profile rediscovered four models, selected grok-4.7 and exposed Ask Annie and Learn without another approval or inference. Both processes exited normally. The sample archive hash was unchanged. No sign-in links, codes, credentials or profile data are included here.

The supervised sessions, observations, resulting revisions and repeat trials remain unscheduled. No physical fit result has been collected. Use the [trial and print records](annie-workshop.md) before drawing conclusions about learning or print quality.
