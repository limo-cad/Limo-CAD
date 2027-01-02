# Annie the Anvil design reviews

Annie the Anvil is Limo CAD's shop mentor. She is a strong, anthropomorphic cast-steel anvil with a helpful parent's warmth and a worldly craftsperson's judgment. She inspects a design on demand or follows completed changes, stays quiet when nothing warrants a recommendation, and emits one JSON report per reviewed design. Reports describe what Annie observed, where she found the evidence, and a concrete next step. Designers can apply those suggestions in CAD or through the existing MCP tools.

[Character, screen travel, and lesson design](annie-concepts/v2/design-notes.md)

[Annie content library](../../assets/annie/README.md) · [Persona suite](../../assets/annie/persona/README.md)

## Run locally

On Windows, use the installed `%LOCALAPPDATA%\limo-cad\annie\Annie.cmd` launcher. Existing scripts can still use `cargo xtask anvil`.

```sh
cargo xtask annie --dry-run --project ./part.limo
cargo xtask annie --device-code --project ./box.limo --project ./bracket.limo
cargo xtask annie --watch --dry-run --source ./part.limo.jsonc
cargo xtask annie --watch --server PATH_TO_LIMO_CAD --server-arg --headless --session SESSION_UUID
```

Use the session ID returned by the existing MCP tool `cad_list_sessions`. Use `--server PATH_TO_LIMO_CAD_MCP` without the headless argument for a standalone MCP binary. Annie binds to that exact session, so closing or replacing a document requires restarting the command with the new session ID.

`--project` accepts a saved Limo project or versioned `model.json`. `--source` accepts one UTF-8 design source file of up to 8 KiB. A source file can be reviewed alone or alongside a model, including an attached session. Annie reads the source as evidence. Script execution and replay stay in the existing tools.

## Check the Help Annie receives

Run `cargo xtask annie --dry-run --project ./part.limo` on a saved project
with a sketch. Inspect `evidence.local_help`. The placement excerpt from
`concepts.agent-mcp-workflow` explains why a center at 1.37 mm and a rim at
2.97 mm give a 1.60 mm radius. For an assembly with joints or multiple
occurrences, look for `concepts.assembly-interference`. Each entry identifies
its Help page and the SHA-256 of the excerpt's UTF-8 body. Design evidence
gets priority within the 48 KiB limit. If space is tight, Annie keeps the
opening paragraphs before dropping any references. A source-only review
has no model sections to select these references.

In the desktop, the offline tutor has specific recovery hints for Snap,
circles and boxes. When connected coaching is enabled, a lesson keeps its
first Help page. For those operations Annie also receives the placement
section, whether the operation succeeded or was rejected. Search fills the
remaining slots, up to three distinct excerpts of 1,200 characters each.
Localized lessons use the current language. The placement example is in
English. Both paths use bundled content and work independently of external
skill installation. A reference example describes what to check. Measure
the actual part before concluding that a point moved.

## Use Annie in CAD

Open a matching desktop build and select **Annie** in the top bar. The switch is saved in application preferences. Local review follows the active document, including the replacement CAD session created by Undo. The desktop reads completed model publications in the background and matches each note against the current document and revision. A normal session needs no CLI watcher or cloud sign-in.

Annie gives one **Observed** statement and one **Next check**. **Inspect** opens Measure with the relevant body when it has a unique visible occurrence, or reveals the failed feature in Design History. The modeling tools remain authoritative. **Copy feedback** prepares the finding in the clipboard for you to annotate and share. Try that when a note is useful, unspecific, or poorly timed.

**Ask here** works on the active solid when Annie is on and the workbench is idle. Try it on a saved part outside a lesson. The designer can request a local explanation of a pick, an existing measurement or the history marker. Only **Measure pick** starts Measure. An assumed pin size in a question leaves the model alone. The [Windows record](annie-bench-windows.md) and [editable answer cards](../../assets/annie/learning/bench.json) describe how to challenge these answers. Closing the answer leaves Annie available for the next request.

The separate CLI remains useful for terminal reports and optional Grok review. A matching `--publish` watcher can send a completed review to the enabled desktop. The desktop provides its own local findings, including during practice. The legacy `LIMO_CAD_ANNIE_PREVIEW=1` variable supplies a launch default when the preference has yet to be saved.

Local checks cover a free rectangular profile, reference-only dimensions on active extruded sketches, a supported hole-to-edge measurement, and the first active rebuild error. The card sits beside the document tree and Annie can look toward the relevant visible part. A newer edit clears the old card. If the current design has no relevant finding, the card stays clear.

Annie presents a short title, an **Observed** statement grounded in the model, and one **Next check**. The note stays in the document browser and has a **Dismiss** button. Dismissing a note suppresses identical wording and evidence for that open document, even if it republishes. Annie can surface a different finding when the evidence changes.

On Windows, **Read note** speaks the displayed finding using an installed system voice. **Listen** opens one short recognition window. Say **read note**, **next check**, or **dismiss note**. **Stop voice** cancels playback or listening. Speech uses the installed Windows English recognizer and local voices. If a speech device or recognizer is unavailable, the text note and its controls remain available. [Windows speech recognition](https://learn.microsoft.com/en-us/dotnet/api/system.speech.recognition.speechrecognitionengine.recognize?view=netframework-4.8)


For subscription review, omit `--local` and complete Grok sign-in. Grok reviews the CAD evidence. To show a finding in the viewport, the native path uses a vetted local recommendation tied to that evidence. The terminal JSON report carries the fuller review.

When an edit leaves a rebuild error in active Design History, Annie points to the first failed feature and suggests what to inspect. For example, if a Hole loses its target body, check the earlier feature that creates the body. Repair and rebuild before chasing later failures. The note can appear when the failed build leaves the viewport empty. This check reads completed history. A rejected modeling operation can instead give an immediate hint for the attempted operation. The hint belongs to the revision that rejected it and clears when the model advances.

Open **Annie’s box width lesson** in Limo's recipe catalog to try the related exercise. The recipe opens in the Scripts editor for inspection. Run it in a blank document to measure the linked and independently driven solids. The lesson builds its own box with an initial 20 by 20 mm sketch and a 10 mm extrusion.

See the [review sidecar format](../annie-review.cddl).


## Creative mode

Select **Creative** in the desktop toolbar once. Annie explores completed designs in the background as you work. On a blank tab she builds compact and wide two-hole plates and a three-bore fit ladder. Try the [one-print decision](annie-workshop.md#c3--the-one-print-decision) to compare them. For a single straight extrusion with up to one hole, she tries thinner and thicker stock, retaining variants that rebuild into one solid. These local rules are the first creative strategies. They run without Grok or a watcher.

When **Ideas** appears with a count, select it to open an editable draft in a new tab. The draft note describes what Annie built or changed. The source stays in its own tab with its existing save path, and drafts can be saved separately. Return to the source to review the next idea. Annie waits through transient CAD edits and only offers drafts that match the completed source revision. Select **Creative** again to stop new creative work.

## Learn with Annie

With Annie enabled, **Learn** starts with a camera exercise. To try the height lesson directly, open **Annie: Make a taller tile** in the script library. Choose **Run in new design**. Annie asks you to predict what Extrude will change, reads her prompt aloud on Windows, and waits for a click. Use **Mute lesson** to keep the exercise on screen. Use **Show me** for the existing Extrude demonstration. The exercise checks the completed CAD model after each edit. [The lesson sequence](annie-learning.md)

## Mechanical design practice

Annie's plate review reports the nominal ligament, the material remaining between a bore and the nearest outside edge. It checks completed models with one straight rectangular stock extrusion and one simple, perpendicular through-hole near an edge. The next check asks the designer to compare the result with their requirement. A material, load, and process decision belongs to the designer.

Select **Open practice lesson** on the note, or find **hole-edge-clearance** in the recipe catalog. Choose **Run in new design**. Pause at the prediction prompts. The lesson holds the center fixed, changes the bore from Ø8 to Ø10 mm, and checks the resulting cylinders against the stock. It then moves the center while holding Ø10 mm fixed. The new design ends at 1 mm of ligament, ready for the learner's own edit.

In that practice document, aim for 3 mm of ligament at the −X edge while keeping the plate, Ø10 mm bore, and Y position fixed. The desktop starts coaching after playback of the original bundled lesson. Use **End practice** to return that document to design review. The CLI can also start practice for a separate fixture or saved design.

~~~sh
cargo xtask annie --practice hole-edge-clearance --watch --publish --server PATH_TO_LIMO_CAD --server-arg --headless --session PRACTICE_SESSION_UUID
~~~

The practice check runs locally. It uses the completed CAD model to show the current measurement, a hint about which direction to move, or a pass with an explanation prompt. For a saved practice design, run `cargo xtask annie --practice hole-edge-clearance --project ./practice.limo` for the same feedback in the terminal. The desktop and CLI use the same practice rules.

Use the same sequence when authoring another mechanical lesson. Ask for a prediction, vary one design parameter, compare against CAD geometry, then ask the learner to make and explain a related edit. Keep the worked example and its measurement assertions in the recipe catalog. Browse the [Annie content library](../../assets/annie/README.md) for persona material and curated examples.

### From CAD to machine design

Use a small adjustable slide as a recurring design problem. A learner starts with a part, adds locating and moving interfaces, then explains how it will be inspected. Each exercise asks for a prediction, a CAD check, and an explanation tied to the requirement.

- Start with design intent. Edit a driving dimension, trace a failed reference back to its source feature, and check the rebuilt dimensions.
- Design the interfaces. Specify a fit and a tolerance, show how a fastener locates or clamps the parts, and identify how to measure the finished result. The [vise fit coupons](../../examples/scripts/d-screw-vise-fit.limo.jsonc) provide a prepared guide and mating profile for this exercise.
- Verify travel. Assemble the slide with a prismatic joint, predict where the moving part will be closest to a stop, and compare with the motion study and sampled clearance report. Record the sample rate and inspect the limiting pose. For a first exercise, place a 10 × 10 × 8 mm slide 4 mm from a matching stop and drive it toward the stop at 5 mm/s. The 20 Hz check finds contact at 0.8 s and 80 mm³ of overlap at 1 s if the drive keeps going.
- Verify stiffness. Sketch the load path, make a hand estimate for a simple cantilever, and compare displacement and support reaction with a refined numerical case. Change one assumption and account for the difference before moving on to a loaded assembly.

Use the [machine-design knowledge base](../../knowledge/machine-design/taxonomy.md) for the concepts, and start the travel exercise with [existing assembly motion and clearance tools](../ASSEMBLIES.md#interference-clearance-and-contact-stops). The banked [Rust simulation experiments](../../experiments/rust-simulation/README.md) already supply a structural teaching case with a hand calculation and a mesh refinement study. Two solvers agreed closely on one coarse mesh and both underpredicted tip displacement. Have the learner explain why solver agreement and mesh convergence answer different questions. The first new structural integration to qualify is a single cantilever study with explicit supports, loads, source revision, displacement, reactions, and refinement evidence. See the [simulation plan](../SIMULATION-EXPERIMENT.md) and [verification guide](../../knowledge/machine-design/concepts/simulation-verification.md).

## Sign in with a Grok subscription

Open the prefilled verification link printed in your terminal and approve the sign-in. If Grok only supplies a manual link, open it and enter the displayed code. Annie polls for approval, then refreshes its access token while it runs. Tokens stay in process memory, so each new Annie run signs in again. [Grok Build device authorization](https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-pager/docs/user-guide/02-authentication.md#device-code-flow)

```sh
cargo xtask annie --models --device-code
cargo xtask annie --device-code --watch --source ./part.limo.jsonc
```

Device sign-in is the default when neither `XAI_API_KEY` nor `LIMO_GROK_ACCESS_TOKEN` is set. You can still supply one of those variables to use a public API key or an externally managed subscription token.

After sign-in Annie reads the account catalog with an authenticated GET to `/v1/models` on the selected route. It prefers Grok 4.7 and falls back to an offered, supported reasoning model when 4.7 is unavailable. Use `--models` to print the supported reasoning IDs advertised by the account and recommended model without reading a design. Use `--model` or `LIMO_GROK_MODEL` to override the preference. [Grok model catalog](https://docs.grok.com/developers/rest-api-reference/inference/models#list-models)

Repeat `--project` to review saved projects in order with one approval. Annie checks all the files before prompting for sign-in and writes one report per project. Use `--watch` or `--source` with a single project.

## How reviews continue

Annie uses a Grok reasoning model for two passes on each completed design revision. The second pass verifies the draft against the same evidence. A supported Responses WebSocket keeps the draft in memory on that connection. The verification message sends the draft response ID and the new instruction. The original model, source, and reasoning stay on the open connection. Annie reuses the connection for later reviews and starts each new draft without a previous response ID. [xAI Responses WebSocket mode](https://docs.grok.com/developers/advanced-api-usage/websocket-mode)

If the route does not accept a socket, a transport proxy is configured, or the socket loses its current response, Annie uses streaming HTTP. This follows the Home Assistant integration's stateless Responses pattern. Verification sends the original input and the complete ordered output items, including the encrypted reasoning, then appends the new instruction. Both routes set store to false. Each design revision starts a fresh reasoning chain. [xAI reasoning continuity guidance](https://docs.grok.com/developers/advanced-api-usage/troubleshooting-reasoning)

Both requests use the same opaque prompt cache key scoped to the model and CAD input. Watch mode reuses the key for the same document and keeps the persona first for prefix reuse. Caching can reduce processing on HTTP without removing its transcript from the wire. In the JSON report, transport gives the continuation mode, request payload bytes, and the provider's input and cached token counts for each pass. A missing counter is null. A zero indicates no cache hit was reported. [xAI prompt caching](https://docs.grok.com/developers/advanced-api-usage/prompt-caching/how-it-works)

Live reviews send a bounded selection of model sections, the completed model revision, and the explicitly selected source text to Grok. The evidence includes canonical model length units and document display units when supplied. `--dry-run` prints that evidence locally and works without credentials. Reports are newline-delimited JSON. An empty `recommendations` array means Annie has no suggestion for that design. Error messages go to stderr.

## Observation and follow-up

Desktop, MCP, and script edits that reach the attached document's completed model publication take the same observation path. Annie checks the publication generation, reads the model through MCP, and compares it against the last successfully reviewed design. While the design is unchanged, polling backs off from one second to 32 seconds. Annie resumes fast polling after observing useful work, makes no Grok call for an unchanged design, and discards a report if the design has changed during inference. The live path waits for completed model publication, so transient sketch edits are reviewed after the model catches up. Source-only edits are observed by reading the selected source file. The first observed design gets an initial review.

The observer reads the current model through MCP and writes the native finding through the private session registry when requested. Annie's MCP calls are limited to attachment, refresh, session status and project-model inspection. Designers decide when to act on a finding or run a lesson.

## Annie in the native viewport

The desktop starts with Annie disabled. Choose **Annie** to enable local guidance. For optional cloud help, choose **Connect Grok** and approve the device. **Learn** opens the [guided practice sequence](annie-learning.md). **Ask Annie** requests a focused explanation using the active revision, local Help and tool catalog. Voice narration and lesson checks run locally.

For developer trials, run the prototype in a separate configuration and session registry. The preview flag changes the default on a fresh profile. Leave it off when testing normal startup.

~~~powershell
$env:LIMO_CAD_ANNIE_PREVIEW = '1'
& .\path\to\limo-cad.exe .\path\to\design.limo
~~~

The native Bevy viewport renders Annie near a clear edge of the solid view. During a short walk her boots alternate support, her arms counter-swing, and her eyes track the part. A selected face point, edge or body takes priority over a finding's body. During orbit, pan, and zoom she holds a resting pose at the same spot on screen. If the design moves across that spot, it can cover her. Her gaze returns to the design after the camera settles. Sketch and section inspection reserve the view for the design.

The card is tied to the active document and its completed model revision. Its lesson button opens the authored script in the ordinary Scripts editor. The geometry, selection and export paths remain owned by CAD.
