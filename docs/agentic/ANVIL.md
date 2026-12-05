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

## Sign in with a Grok subscription

Open the prefilled verification link printed in your terminal and approve the sign-in. If Grok only supplies a manual link, open it and enter the displayed code. Annie polls for approval, then refreshes its access token while it runs. Tokens stay in process memory, so each new Annie run signs in again. [Grok Build device authorization](https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-pager/docs/user-guide/02-authentication.md#device-code-flow)

```sh
cargo xtask annie --models --device-code
cargo xtask annie --device-code --watch --source ./part.limo.jsonc
```

Device sign-in is the default when neither `XAI_API_KEY` nor `LIMO_GROK_ACCESS_TOKEN` is set. You can still supply one of those variables to use a public API key or an externally managed subscription token.

After sign-in Annie reads the account catalog with an authenticated GET to `/v1/models` on the selected route. It prefers Grok 4.7 and falls back to an offered, supported reasoning model when 4.7 is unavailable. Use `--models` to print the advertised IDs and recommended model without reading a design. Use `--model` or `LIMO_GROK_MODEL` to override the preference. [Grok model catalog](https://docs.grok.com/developers/rest-api-reference/inference/models#list-models)

Repeat `--project` to review saved projects in order with one approval. Annie checks all the files before prompting for sign-in and writes one report per project. Use `--watch` or `--source` with a single project.

## How reviews continue

Annie uses a Grok reasoning model for two passes on each completed design revision. The second pass verifies the draft against the same evidence. A supported Responses WebSocket keeps the draft in memory on that connection. The verification message sends the draft response ID and the new instruction. The original model, source, and reasoning stay on the open connection. Annie reuses the connection for later reviews and starts each new draft without a previous response ID. [xAI Responses WebSocket mode](https://docs.grok.com/developers/advanced-api-usage/websocket-mode)

If the route does not accept a socket, a transport proxy is configured, or the socket loses its current response, Annie uses streaming HTTP. This follows the Home Assistant integration's stateless Responses pattern. Verification sends the original input and the complete ordered output items, including the encrypted reasoning, then appends the new instruction. Both routes set store to false. Each design revision starts a fresh reasoning chain. [xAI reasoning continuity guidance](https://docs.grok.com/developers/advanced-api-usage/troubleshooting-reasoning)

Both requests use the same opaque prompt cache key scoped to the model and CAD input. Watch mode reuses the key for the same document and keeps the persona first for prefix reuse. Caching can reduce processing on HTTP without removing its transcript from the wire. In the JSON report, transport gives the continuation mode, request payload bytes, and the provider's input and cached token counts for each pass. A missing counter is null. A zero indicates no cache hit was reported. [xAI prompt caching](https://docs.grok.com/developers/advanced-api-usage/prompt-caching/how-it-works)

Live reviews send a bounded selection of model sections, the completed model revision, and the explicitly selected source text to Grok. The evidence includes canonical model length units and document display units when supplied. `--dry-run` prints that evidence locally and works without credentials. Reports are newline-delimited JSON. An empty `recommendations` array means Annie has no suggestion for that design. Error messages go to stderr.

## Observation and follow-up

Desktop, MCP, and script edits that reach the attached document's completed model publication take the same observation path. Annie checks the publication generation, reads the model through MCP, and compares it against the last successfully reviewed design. While the design is unchanged, polling backs off from one second to 32 seconds. Annie resumes fast polling after observing useful work, makes no Grok call for an unchanged design, and discards a report if the design has changed during inference. The live path waits for completed model publication, so transient sketch edits are reviewed after the model catches up. Source-only edits are observed by reading the selected source file. The first observed design gets an initial review.

This version is a CLI observer with separate observation, review and report boundaries. Those boundaries leave room for CAD-native feedback and lesson modules. Reports already have a learning category for short exercises grounded in a CAD operation. Annie's MCP calls are limited to attachment, refresh, session status and project-model inspection.

## Native 3D preview

Build the desktop from this branch. Set the preview variable for the launch and open a saved design with solid bodies.

~~~powershell
$env:LIMO_CAD_ANNIE_PREVIEW = '1'
& .\path\to\limo-cad.exe .\path\to\design.limo
~~~

The native Bevy viewport renders the bundled studio mesh alongside the design. Annie walks a short arc outside the visible solids and faces a picked point on a face, the selected edge midpoint, or the selected body or occurrence. With no selection, she looks toward the group. She settles after a move and leaves sketch and section inspection clear. Her position is viewport state. Saved designs, picking, and exports use the CAD geometry.

The Rust reviewer and the viewport preview can run independently. The reviewer attaches to one CAD document, waits for completed publication, and emits recommendations. The viewport preview follows local geometry and selection. To put a recommendation beside its subject, the next integration needs a document- and revision-scoped finding, a resolvable feature or occurrence reference, and a quiet display and dismissal policy. Verified teaching checks also need evaluated measurements or solver evidence from that revision.

The current mesh and short step motion are a studio proxy. Independent foot and eye motion and routing between parts are separate from the current perimeter walk.
