# Find a tool with a model open

**Go for review in draft.** This walkthrough uses standalone Windows Help. The workshop is a separate layer. Start with a disposable copy of [the fit coupon](../../../examples/annie/print-fit.limo).

## Which hole did you measure?

Would a 6 mm pin have room? Try to make the first prediction fail.

1. Change the hole to 5.8 mm. Leave the change unsaved. In Top view, pick the face in Measure. Area tells you about the face. Clear the pick and choose the inside rim to get the diameter.
2. Search Help for `secondary units` with Drawings selected. [Show matches in all workspaces](workspace-recovery.png) keeps the question. Open **Measure precision and units**. The example gives a 6.300 mm hole. The live rim still measures 5.800 mm. Which value belongs on your drawing?
3. Choose **Try a change**, then [enlarge the two slots](predict-large.png). Point to where the same tab would touch or overlap. Press Escape to [return to the prediction](predict-small.png). Open the hint and resume. Choose **Compare** and [check both sides](compare-large.png). The left tab overlaps its slot. The right tab clears both sides.
4. From the prediction, choose **Open a practice copy**. Try `OpeningA.limo` in its own tab. Its 5.900 mm opening is a third diameter. Save the practice part under a different name. Switch back and confirm the first unsaved edit is still 5.800 mm. The source file stays unchanged.
5. For a different decision, search for **Measure for two pins**. Two 6 mm pins are 24 mm apart. The 6.3 mm holes are 24.2 mm apart. Is it enough that each pin fits separately? Try fixing one center, then allow both pins to shift together. [Compare the arrangements](pin-pair.png). With the first pin centered, the other center is 0.20 mm out and only 0.15 mm is available. Sharing the error leaves 0.05 mm on the tight side of each pin in this ideal model. The drawing exaggerates the offsets. A printed pair still needs a supervised fit test.

## Working across views

- When a hole disappears, check the body eye and history marker independently. [Follow the live history](history-live.png) and compare with the illustrated three-step sequence. In the assembly example, [turn the local frame](local-frame.png) and predict both shifts before reading the explanation.
- Use Page Down and Page Up in the search box and in the instructions for a 3D model. In the model, Escape dismisses instructions first. A second Escape restores the workspace filter and the search.
- Try `Nachkommastellen`, `decimales` or `小数位数`. The [language and screen reader walkthrough](Localization.md) covers German, Spanish and Simplified Chinese. Local `cad_help` accepts `language=de`, `es` or `zh-CN` with `action=get` and `id=guides.measure_precision`.

## Earlier Windows review at 686b3dcc3

Windows desktop with the companion off. Checked the compact 1200 × 760 window and 1360 × 860 captures, including 150% and 175% UI scale. Window-directed key messages entered `measure`. Windows UI Automation exposed five different diagram descriptions. Local Help returned 207 complete English articles and 18 translated editions. The wrong face gave 573.579 mm². The correct rim gave 5.800 mm before and after returning from Help.

These are adult and automated checks of the application. They do not establish screen-reader speech quality, physical keyboard qualification, child learning or a successful print.
