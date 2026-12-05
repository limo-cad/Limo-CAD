# Annie the Anvil content library

Annie helps designers see a useful next step in the CAD work they already have open. The content in this library gives her a consistent appearance, movement, sound, and teaching voice.

## Start here

- [Persona suite and rehearsal](persona/README.md)
- [Media and audio player](media.html)
- [Brand, persona, and the heart of Limo CAD](brand.md)
- [Asset catalog and review status](catalog.json)
- [Human-made contributor intake](human-made/README.md)

## Approved visual references

The approved [character board](../../docs/agentic/annie-concepts/v2/character-board.png) and [transparent sprite](../../docs/agentic/annie-concepts/v2/annie-sprite.png) are the visual masters. The [character study](../../docs/agentic/annie-concepts/v2/design-notes.md) records the original prompts and design decisions.

## Studio content

- [2D motion study metadata](studio/2d/annie-atlas.json) and [PNG atlas](studio/2d/annie-atlas.png)
- [Animated 3D proxy mesh](studio/3d/annie.glb)
- [Box-width curated media](studio/examples/box-width/README.md)
- [Original sound cues](media.html#audio)

The atlas tests weight and timing with a rigid sprite. The proxy mesh tests scale and motion. Both are review candidates for later character animation. The example is one teaching sequence delivered as two stills, a GIF, a video, and a WAV soundtrack. The catalog records the review status and source of each asset. Use the media player from a checkout to play the standard audio and video files directly. The linked WAVs also open separately in a native player.

## Export

From the repository root, run the Python 3 standard-library script followed by the Node.js exporter. The Node exporter takes the absolute path to an installed Chromium browser. It runs in an isolated temporary profile.

~~~powershell
python assets/annie/tools/make-game-assets.py
node assets/annie/tools/export-media.mjs 'C:/Program Files/Google/Chrome/Application/chrome.exe'
~~~

The native screen-travel interaction remains a separate [workbench prototype](../../docs/agentic/annie-concepts/v2/workbench-preview.html). It previews the box exercise using the approved sprite.
