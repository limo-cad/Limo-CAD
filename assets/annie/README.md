# Annie the Anvil content library

Annie helps designers see a useful next step in the CAD work they already have open. The content in this library gives her a consistent appearance, movement, sound, and teaching voice.

## Start here

- [Annie and the runaway wheel](learning/output/pdf/annie-workshop.pdf) · [Individual activity sheets](learning/sheets/README.md) · [How to teach from a question](learning/tutor/README.md)

- [Persona suite and rehearsal](persona/README.md)
- [Mechanical design practice in CAD](../../docs/agentic/ANVIL.md#mechanical-design-practice)
- [Media and audio player](media.html)
- [Brand, persona, and the heart of Limo CAD](brand.md)
- [Asset catalog and review status](catalog.json)
- [Human-made contributor intake](human-made/README.md)

## Approved visual references

The approved [character board](reference/character-board.png) and [transparent sprite](reference/annie-sprite.png) are the visual masters. The [character study](../../docs/agentic/annie-concepts/v2/design-notes.md) records the original prompts and design decisions.

## Native character

The Windows workbench builds Annie directly in Rust on the Bevy render worker. The [casting and joints](../../desktop/src/native_viewport/viewport_renderer/annie_sculpt.rs), [performance](../../desktop/src/native_viewport/viewport_renderer/annie_acting.rs), [studio lighting](../../desktop/src/native_viewport/viewport_renderer/annie.wesl) and [placement](../../desktop/src/native_viewport/viewport_renderer/annie.rs) are the editable character source. A desktop build includes these files directly. No external mesh exporter or art application is needed.

The [native review](../../docs/agentic/annie-character.md) follows one lesson from a prediction to a verified result. Compare it with the visual masters at actual teaching size and again at dock size. The new model is a candidate for visual review.

## Earlier studio studies

- [2D motion study metadata](studio/2d/annie-atlas.json) and [PNG atlas](studio/2d/annie-atlas.png)
- [Articulated 3D character and motion clips](studio/3d/annie.glb)
- [Box-width curated media](studio/examples/box-width/README.md)
- [Original sound cues](media.html#audio)

The atlas tests weight and timing with a rigid sprite. The GLB preserves the earlier articulated mesh study. Both are review candidates. They remain available for comparison and are separate from the current renderer. The box example is one teaching sequence delivered as two stills, a GIF, a video, and a WAV soundtrack.

## Reproduce the archived media studies

From the repository root, give the exporter an installed Chromium browser and a new output directory. It uses the checked-in sprite and sound cues. Node.js connects to a temporary browser profile over private pipes. The Rust exporter checks the atlas, file types, sizes and image dimensions before writing the seven review files. Existing directories are refused.

~~~powershell
cargo xtask annie-media 'C:/Program Files/Google/Chrome/Application/chrome.exe' target/annie-media-review
~~~

The native screen-travel interaction remains a separate [workbench prototype](../../docs/agentic/annie-concepts/v2/workbench-preview.html). It previews the box exercise using the approved sprite.
