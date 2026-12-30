# One tunnel, two ways to build it

[Print the sheet](../../../assets/annie/learning/sheets/C3b.svg) · [Lesson and parent prompts](../../../assets/annie/learning/tutor/fit.md#c3b) · [Windows observations](../../../docs/agentic/annie-orientation-windows.md)

The cart pin is 6 mm across on the drawing. Each tunnel is 6.3 mm across and 8 mm long. Our bet is that the pin will catch sooner if the printer has to build a roof over it. Decide what would change your mind before opening the files.

| Pose | Editable part | Standard 3MF in mm | Check before slicing | Where would a catch surprise you? |
|---|---|---|---|---|
| A | [Flat.limo](Flat.limo) | [Flat.3mf](Flat.3mf) | 30 × 20 × **8** high, opening up | Try both ends. Does one mouth seem smaller? |
| B | [Side.limo](Side.limo) | [Side.3mf](Side.3mf) | 30 × 8 × **20** high, opening across | Find the upper curve. Is there any support underneath? |

Open a fresh copy of each editable design. Double-click **MoveCopy1** in Design History. Set **Rotation X** to 90 for B or 0 for A. Keep Y travel at 8 mm and the other turns at zero. Apply and save under a new name. Show the hidden sketch to see where the block started. For guidance start **Help → Annie’s workshop → C3b → Open CAD job** with Annie enabled. The separate [8.3 mm demonstration](Demo83.limo) uses a different pin. Leave it out of this comparison.

## Which part of B needs a roof?

With a parent, load the files one at a time at 100% scale. Keep the two intended build directions. Check the bed, support settings and any automatic rotation. In the preview, follow the empty space straight across the front opening of B. How far could a strand reach before it finds solid material? Which layer first closes the gap?

<details>
<summary>Check your prediction against the exported shape</summary>

At the center height of 10 mm the opening is about 6.30 mm wide. At heights 12 and 13 mm it is about 4.86 and 1.86 mm wide. At 13.2 mm it has closed. The opening gets narrower near the top while the solid reaches farther into the gap. A slicer chooses the actual paths, layer heights and support.

A and B have the same volume and the same CAD bore. The faceted openings admit a centered circle about 6.276 mm across at both ends. The 6.30 mm line joins opposite corners. A circle has to clear the flat sides between corners too. A rests on about 569 mm² and B on 240 mm² of mesh at bed height. That difference is another possible influence on the print. A catch alone cannot tell us its cause.

</details>

## A parent’s test record

Use one [handled pin](../print/FitPin.3mf). A parent handles the printer and small parts and checks the cooled samples. Record the actual pin size. Use the same printer, bed area, material and settings where possible. Stop at the first resistance. Never force a fit. If a setting has to change, write it down.

Set the pass rule first. For example, require three gentle trips from each end and at most 0.3 mm of sideways travel. Write down the method and where you measured. An unmeasured result stays unknown. If a sample catches early, record that trial and leave the remaining attempts blank.

| Record | A | B |
|---|---|---|
| Date, specimen, file revision, measured pin | | |
| Printer, nozzle, slicer profile, layer height | | |
| Material, lot, temperatures, compensation | | |
| Height, bed location, support and any differences | | |
| Measured bore, instrument, first contact if any | | |
| Trips from each end, play, comparison to rule | | |
| What changed your mind? Next test? | | |

No physical trial has been recorded. Keep the two labels when exchanging parts with a partner. Ask which test they would repeat first and why.
