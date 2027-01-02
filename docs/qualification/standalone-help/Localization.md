# Read a drawing with the keyboard or a screen reader

Open **Help → Find a tool** with the companion off. The sloped edge and the distance across it share the same endpoints. Which distance would locate the next hole on a flat base? Which would you use to cut a strip along the slope?

| Language and scale | Search | Inspect |
| --- | --- | --- |
| German, 175% | `Maß verschieben` | [Identify the endpoints](dimension-de.png) |
| Spanish, 150% | `mover una cota` | [Predict the new reading](dimension-es.png) |
| Simplified Chinese, 125% | `移动标注` | [Compare with the vertical edge](dimension-zh-CN.png) |

1. Follow the first example. Moving a label should leave the measured distance alone. Changing the dimension mode can change it.
2. Choose **Try a change**. Picture a vertical edge. The drawing still shows the first example, and the caption identifies it. Predict the horizontal distance before activating **Compare**.
3. Compare. For this edge, the vertical and aligned lengths agree. The horizontal distance is zero. Enlarge the diagram. Press Escape twice, once for the enlargement and once for the guide. Check that the original search and model remain.
4. In English, try **secondary units**. Pick **Measure precision and units**. Listen for the two readings as you step through. Can two diameters that both display as six lead to different fit decisions? Check when the word “overlap” first appears.

## How we reviewed the interface

We followed a question from the search box into a guide, through a changed example and back to the original work. A short control name was useful for scanning the screen. When we listened through NVDA, the button name alone skipped the information needed to make the decision. The focused action now has a separate accessibility description containing the current stage, instruction and caption. The enlarged view identifies its diagram. The 3D Instructions panel exposes its article on the focused reading area.

The artwork, IDs, model actions and examples stay with the original guide. Translated titles, everyday search phrases, steps, hints and explanations live in the [Help dictionaries](../../../crates/help/src/guides). The desktop and local `cad_help` read from the same catalog. For example, request `{"action":"get","id":"guides.drawing_dimension","language":"es"}`.

## Windows replay

On the standalone Windows build from `0daf13fd0` we used a disposable copy at 1200 × 760 and the scales above. We entered the query using the native text control, invoked actions through the desktop interface and sent Tab and Escape to the test window. In NVDA Speech Viewer we matched the instruction text for each language. The vertical edge question came before the zero-distance answer. The English precision guide announced 6.300 and 5.800 before Compare and “overlap” only afterward. Each guide returned to its filtered result with the same model.

The same build returned all 207 operation articles in each of four languages through local MCP. All 828 titles and bodies matched the bundled catalog without truncation. This checks delivery. Translation started with offline machine assistance and included an editorial pass on dimensions, units, fitting pairs, machining and search terms. A fluent CAD reviewer should still review terminology and tone in each language. The workshop, user names for features, live diagnostics and the rest of the application are outside this translation count.

For the 3D check, open **Solid → Chamfer the bracket top rim → Instructions**. At 150% scale [the previous focus ring stayed on the model](instructions-before.png). The reader announced the first step but skipped the opened article. On `42787abc6` [the ring moved to the text](instructions-after.png). Speech Viewer then included the four edges, tangent-chain setting, flat bevels and recovery advice. Page Down and two Escape actions left the original model intact. The change waits for the reading area to appear before assigning focus.

We used a temporary NVDA profile on Windows. These checks establish the text NVDA received on five routes. They do not assess pronunciation, braille, physical keyboard use, other readers or usability with a blind participant.
