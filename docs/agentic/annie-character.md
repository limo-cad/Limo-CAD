# Annie in the solid viewport

The character is a Rust-built, articulated 3D model. The [approved sheet](../../assets/annie/reference/character-board.png) is the design reference. The native interpretation is ready for visual review. The archived GLB and sprite atlas are separate studies.

## A lesson with the sound off

Open a design, enable Annie, choose **Learn**, and run **Look around a part** in a new design. **Mute lesson** leaves the prompts and choices on screen.

| Moment | What to look for |
| --- | --- |
| [Before the question](../qualification/annie/stage/dock.png) | Annie stands near the Browser and leaves the axle clear. |
| [Two steps, one picture](../qualification/annie/stage/question.png) | She opens her eyes and turns a hand toward the tile. Predict whether two matching bases with different heights have the same outline from above. |
| [Try Different](../qualification/annie/stage/curious.png) | Her mitt comes to her cheek. She asks you to stack two books and lift one away. The tile stays as it was. |
| [Try Alike](../qualification/annie/stage/inspect.png) | Her hand drops and her eyes turn to the part. Choose Top to hide the height. |
| [Choose Front](../qualification/annie/stage/encourage.png) | The verified view and transfer answer get a smile and a small lift of the arm. |
| [Choose Why?](../qualification/annie/stage/explain.png) | The pointing hand turns toward the model as she explains how Top can catch a change at the back. |
| [Turn Annie off](../qualification/annie/stage/off.png) | Both the character and lesson controls leave the workbench. |

## What drives the character

- The [casting](../../desktop/src/native_viewport/viewport_renderer/annie_sculpt.rs) has one continuous cheek, heel and horn. The worker builds indexed surfaces once when the character first appears. The boots, shins, articulated arms and hands, eyes, lids, brows, mouth and pointer have separate pivots across 19 moving parts.
- The [GPU material](../../desktop/src/native_viewport/viewport_renderer/annie.wesl) uses camera-relative highlights, reflected light, local grain and enamel. A soft footprint under the pads gives ground contact. Shading is stylized with authored darkening in recesses. It has no dynamic self-shadow maps. The CAD part keeps its own materials and lights.
- The [viewport](../../desktop/src/native_viewport/viewport_renderer/annie.rs) uses visible body bounds and the active document. The selected face hit, edge midpoint or body can guide her gaze. A review can name a body only when the instance is unambiguous. If the work crosses her space it can cover her. Navigation holds the pose until the camera settles. Sketch and section views stay clear.
- The [performance](../../desktop/src/native_viewport/viewport_renderer/annie_acting.rs) responds to the current lesson, error, explanation and completion. A change of expression blends from the last pose. The eyes lead the hand. A settled silent pose stops asking for frames.
- On Windows the [speech worker](../../desktop/src/session_bridge/native_interface/controller/annie_voice.rs) requests local speech and mouth-shape events from the same voice. The renderer groups these events into several visible shapes. Voices that supply no mouth events retain the lesson expression. Text, choices and mute remain available. Speech input stays separate.

## Watch a travel decision

On a checked Measure → Turn → Target, ask about the trip, then the hole position. Annie looks toward the numbered end of the path for the trip and toward its starting center for the position. In **Try radius** the proposed center replaces the original one for the question. **Room?** draws attention to the new opening. An arc inside the limits can still leave two holes overlapping. Switching the checked hole or editing the limits closes the answer. The gaze follows the placed part without selecting it.

## A second look at selection

The [small-window trial](annie-selection-windows.md) compares the eyes after two different clicks on one face, two straight edges and two hole rims. The same Browser row lights up each time. The [partner exercise](../../assets/annie/learning/tutor/look.md#the-wrong-parcel) uses that surprise to teach selection.

## Windows character trial

The native desktop used application source **d8e6958476b2e8c426ff0cb161e0d9584bc3d7cd** and Windows x64 release SHA-256 **62519ac3e4d1fe910ac60dac65a1933d6d804bd6ffc5f190f94b8b7f7bcd637e**. Native computer control was enabled. The build reported a modified checkout because of the draft documentation and pre-existing concept files. The code used to build the application matches the commit. All windows used new profiles and sample copies. The installed application, existing user sessions and credentials were left in place.

- **Readability.** The first prototype let the grid cross the face, had a visible join at the horn and looked sleepy. The revised casting has a continuous profile. The character sits in front of the grid only when the visible solids leave room. The eyelids expose the pupils and highlights. At 1360 × 860 the character occupied about 113 × 88 pixels at rest and 210 × 168 during the first question.
- **Experiment.** Predicted Different for matching outlines, tried Alike, entered Top and answered Front. Opened Why, went Back and turned Annie off. The test verified the published phases at each step, the same 8 mm extrusion and model before and after, and byte-identical axle files. It saved a separate result.
- **Navigation.** A second private process orbited the mounting plate by 45°, changed to Top and returned to Isometric. Camera state changed, the 1 mm ligament finding stayed current, the part and source copy stayed unchanged, and disabling Annie removed the review. That process exited normally.
- **Trial corrections.** The first harness read an empty practice document before the extrusion appeared. It now waits for publication. Two earlier runs reached the native close receipt and stalled past 90 and 180 seconds. Included the upstream Windows event-loop fix c859cf00 and tightened the trial deadline to 25 seconds. The final process exited successfully about 200 ms after the close command.
- **Local speech.** The installed voice produced at least four distinct Windows mouth-shape codes in the voice test. Compared eight frames from the first question with the muted view. Six showed changes at the mouth and two matched the resting shape. In [this speaking frame](../qualification/annie/stage/voice-4.png), 278 of the 281 changed pixels around Annie were inside the 48 × 21 pixel mouth region. Compare the [muted frame](../qualification/annie/stage/question.png). This confirms visible movement on this voice. It does not measure audio latency or word-level alignment.
- **Checks.** The release desktop library passed 1,263 tests with 24 ignored. A separate run included the installed voice test and passed all 14 Annie library tests plus the native window trial. Strict Clippy passed for the release library, executable and trial.

This was an engineering trial. Family observation and follow-up are future work, with no schedule set. No printer or cloud service was used in this check.

## Reproduce on Windows

Use the project's existing Windows OCCT environment and Cargo target. Run these Cargo arguments through the registered resource wrapper when available. The ignored tests below explicitly exercise audio and a separate application window.

~~~powershell
cargo test --manifest-path desktop/Cargo.toml --locked --release --features native-computer-control --target x86_64-pc-windows-msvc --lib annie -- --include-ignored
cargo test --manifest-path desktop/Cargo.toml --locked --release --features native-computer-control --target x86_64-pc-windows-msvc --test annie_stage -- --ignored --nocapture --test-threads=1
~~~

The [Rust trial](../../desktop/tests/annie_stage.rs) copies the editable axle, opens an isolated profile with Annie off, drives the native interface, captures the Bevy window and checks the lesson phase. It compares the practice model with the completed starting extrusion, verifies both axle files byte for byte and saves only the trial's own document. It prints the evidence directory under `target/annie-learning`. It makes no provider request.
