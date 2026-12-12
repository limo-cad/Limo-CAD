# A width you can change

Run **Annie’s box width lesson** from **Scripts → Browse examples**, then choose **Run in new design**. The built-in lesson ID is `box-width`. The [lesson source](../../../../../examples/scripts/annie-box-width.limo.jsonc) is also available through **Open script…**.

The lesson queries the solid at each of its three stages.

- Start with a 20 × 20 × 10 mm box. The sketch has two free side lengths.
- Apply **Equal** to adjacent sides and drive the width at 20 mm. Change that value to 25 mm and measure 25 × 25 × 10 mm. Both sides followed the same dimension.
- Replace **Equal** with a 20 mm driving dimension on the perpendicular side. Measure 25 × 20 × 10 mm with width and length controlled separately.

The script checks one error-free body with the expected extents at every stage, zero sketch degrees of freedom in the linked and independent states, and a stable body ID throughout.

## Try the observation on an existing box

Run [Compose Box](../../../../../examples/scripts/compose-box.limo.jsonc) in a blank design tab. In the solid view, use **Measure** to check the footprint, then inspect **Box stock** for a driving width. Annie’s example observation is “The sketch has room to change. Add a driving width in a scratch copy, then measure both sides after the change.” The original Compose Box already has horizontal, vertical, and origin constraints. The 20 mm side lengths come from the sketch coordinates.

For a headless check, supply the absolute path to a CAD executable from this checkout.

~~~powershell
cargo xtask run-script --recipe box-width --server C:/path/to/Limo-CAD.exe --server-arg --headless --repeat 2
~~~

Before the updated recipe is bundled in that executable, call the existing MCP script tool with the absolute path to this checkout’s JSONC file.

~~~json
{"action":"script","path":"C:/path/to/Limo-CAD/examples/scripts/annie-box-width.limo.jsonc","mode":"fast"}
~~~

## Illustrated media

The curated **review candidate** uses Annie’s approved sprite to illustrate the width edit with independent sides. The dimensions in the illustrations are authored for that scenario.

- [Before still](box-width-before.png) shows the unconstrained width.
- [After still](box-width-after.png) shows the result and preserved depth.
- [Looping GIF](box-width.gif) shows the sequence silently.
- [MP4](box-width.mp4) and [WebM](box-width.webm) include sound and visible check text. The player also includes [English captions](box-width.vtt).
- [Soundtrack WAV](box-width-cues.wav) has a check cue, two damped steps, and the passed check cue.
