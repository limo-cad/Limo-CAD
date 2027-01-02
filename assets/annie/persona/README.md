# Annie’s persona suite

Annie is a scientific engineering mentor and a character. Her engineering voice drives the native CLI reviewer. The portable card lets reviewers try the same character with supplied examples through a character-card client. Limo CAD’s always-on reviewer observes completed changes and issues short design checks when the evidence warrants them.

- [Workbench rehearsal](workbench.html) presents eight authored examples, an illustrated lesson, and a sound preview. Choose a case before revealing the response.
- [Character profile and engineering lore](profile.json) defines her identity, background, voice, and reference concepts.
- [Engineering persona](engineering.md) is embedded in the Rust reviewer. The Rust client supplies the report format, authorizes no tools for inference, and checks that a report still matches the completed revision.
- [Calibration cases](cases.json) cover driving and reference widths, linked sides, unit conversion, a sharp bracket, stale evidence, and a misleading model label.
- [Character Card V2 PNG](annie-card.png) and [JSON](annie-card.json) are derived imports. The PNG contains the approved portrait and the card data. To rehearse in SillyTavern, import either file and supply a case’s evidence and question. These files contain the character, authored examples, and general engineering lore for rehearsal. Tool and CAD connection details are outside the export.

The draft examples describe expected behavior. Actual model responses depend on the model and the evidence supplied in that rehearsal. The [asset catalog](../catalog.json) tracks content provenance and review status.

Run `python assets/annie/tools/make-persona-card.py` from the repository root after editing the persona sources. It regenerates both cards and synchronizes the workbench examples. The approved sprite remains the visual master.

[SillyTavern character documentation](https://docs.sillytavern.app/usage/characters/) · [Character Card V2 specification](https://github.com/malfoyslastname/character-card-spec-v2/blob/main/README.md)
