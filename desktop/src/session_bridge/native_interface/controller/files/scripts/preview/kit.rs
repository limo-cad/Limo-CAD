// The same editable examples and measured meshes ship in the repository.
macro_rules! companion {
    ($name:literal) => {
        companion!("print", $name)
    };
    ($dir:literal,$name:literal) => {
        (
            $name,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../examples/annie/",
                $dir,
                "/",
                $name
            )) as &[u8],
        )
    };
}

const KIT: &[(&str, &[u8])] = &[
    companion!("README.md"),
    companion!("FitCoupon.limo"),
    companion!("OtherEnd.limo"),
    companion!("HeightOnly.limo"),
    companion!("TwoChanges.limo"),
    companion!("WallPatch.limo"),
    companion!("WallRing.limo"),
    companion!("SameFour.limo"),
    companion!("MoreHere.limo"),
    companion!("HighOnly.limo"),
    companion!("BothPads.limo"),
    companion!(".", "LinkedTab.limo"),
    companion!(".", "LostEdge.limo"),
    companion!(".", "NewEdge.limo"),
    companion!(".", "FixedTab.limo"),
    companion!(".", "Lime.limo"),
    companion!(".", "Plum.limo"),
    companion!(".", "Kite.limo"),
    companion!(".", "Flag.limo"),
    companion!("LimitStrip.limo"),
    companion!("LimitSquare.limo"),
    companion!("Strip7.limo"),
    companion!("Triangle7.limo"),
    companion!("Strip54.limo"),
    companion!("Triangle54.limo"),
    companion!("FitCoupon.3mf"),
    companion!("CartWheel.limo"),
    companion!("CartWheel.3mf"),
    companion!("LowWheel.limo"),
    companion!("LowWheel.3mf"),
    companion!("OffsetCam.limo"),
    companion!("KeepLift.limo"),
    companion!("KeepSize.limo"),
    companion!("NightCam.limo"),
    companion!("Bird24.limo"),
    companion!("FitPin.limo"),
    companion!("FitPin.3mf"),
    companion!("guide-ends", "GuideA.limo"),
    companion!("guide-ends", "GuideB.limo"),
    companion!("guide-ends", "GuideC.limo"),
    companion!("guide-ends", "StraightPin.limo"),
    companion!("guide-ends", "StraightPin.3mf"),
    companion!("guide-ends", "ShoulderPin.limo"),
    companion!("guide-ends", "FixedShoulder.limo"),
    companion!("guide-ends", "ShoulderPin.3mf"),
    companion!("guide-ends", "Maple.limo"),
    companion!("guide-ends", "Cedar.limo"),
    companion!("mass", "LargerBore.limo"),
    companion!("mass", "SlimPlate.limo"),
    companion!("mass", "Reed.limo"),
    companion!("mass", "Pebble.limo"),
    companion!("rounding", "OpeningA.limo"),
    companion!("rounding", "OpeningB.limo"),
    companion!("rounding", "Cove.limo"),
    companion!("rounding", "Dune.limo"),
    companion!("rounding", "Shoal.limo"),
    companion!("rounding", "Lagoon.limo"),
    companion!("rounding", "Reef.limo"),
    companion!("rounding", "Inlet.limo"),
    companion!("frames", "QuarterTurn.limo"),
    companion!("frames", "TwoStops.limo"),
    companion!("frames", "PostEast.limo"),
    companion!("frames", "PostWest.limo"),
    companion!("frames", "Link25.limo"),
    companion!("frames", "BellCrank.limo"),
    companion!("frames", "KeepTurn.limo"),
    companion!("frames", "KeepSpacing.limo"),
    companion!("frames", "ShortFlag.limo"),
    companion!("frames", "WideFlag.limo"),
    companion!(".", "CirclePage.limo"),
    companion!(".", "TwoScales.limo"),
    companion!("first-block", "FlatFoot.limo"),
    companion!("first-block", "FrontFoot.limo"),
    companion!("first-block", "BridgeEnd.limo"),
    companion!("drawing-orders", "FirstAngle.limo"),
    companion!("drawing-orders", "ThirdAngle.limo"),
    companion!(".", "WheelPage.limo"),
    companion!(".", "PebblePlan.limo"),
    companion!(".", "EdgeStart.limo"),
    companion!(".", "EdgeA.limo"),
    companion!(".", "EdgeB.limo"),
    companion!(".", "Runner.limo"),
    companion!(".", "FootA.limo"),
    companion!(".", "FootB.limo"),
    companion!(".", "FootC.limo"),
    companion!(".", "StepStand.limo"),
    companion!(".", "Pier.limo"),
    companion!(".", "HighPad.limo"),
    companion!(".", "ThickerBridge.limo"),
    companion!(".", "FixedCover.limo"),
    companion!(".", "LooseCover.limo"),
    companion!(".", "EdgeLocation.limo"),
    companion!(".", "CenterLocation.limo"),
    companion!(".", "MovedLayout.limo"),
    companion!(".", "StockTrial.limo"),
    companion!(".", "ModelOrigin.limo"),
    companion!(".", "CenterTrial.limo"),
    companion!(".", "slider-stop.limo"),
    companion!("motion", "Travel390.limo"),
    companion!("motion", "Carriage.limo"),
    companion!("motion", "Gate.limo"),
    companion!("motion", "Reach.limo"),
    companion!("motion", "SideShift.limo"),
    companion!("motion", "AlongPin.limo"),
    companion!(".", "mount.limo"),
    companion!("Shifted.limo"),
    companion!("Smaller.limo"),
    companion!("Corner.limo"),
    companion!("Lower.limo"),
    companion!("Latch.limo"),
    companion!("Robin.limo"),
    companion!("Wren.limo"),
    companion!("motion", "ScanA.limo"),
    companion!("motion", "ScanB.limo"),
    companion!("motion", "ScanC.limo"),
    companion!("motion", "ScanD.limo"),
    companion!("motion", "Hold.limo"),
    companion!("motion", "Back.limo"),
    companion!("motion", "TwoPasses.limo"),
    companion!("motion", "Scanner.txt"),
    companion!("FitLadder.3mf"),
    (
        "pin-fit-ladder.limo",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/pin-fit-ladder.limo"
        )),
    ),
];

/// Use exactly the archives that Save 3D kit writes. The worksheet chooses
/// the names. No file path or learner document is used as a template.
pub(super) fn model(stem: &str) -> Result<&'static [u8], String> {
    KIT.iter()
        .chain(SHELVES)
        .chain(LIDS)
        .find(|(name, _)| name.strip_suffix(".limo") == Some(stem))
        .map(|(_, bytes)| *bytes)
        .ok_or_else(|| "Choose a model from this worksheet".into())
}

pub(super) fn summary() -> String {
    let count = |extension: &str| {
        KIT.iter()
            .filter(|(name, _)| name.ends_with(extension))
            .count()
    };
    format!(
        "26 pages  ·  {} editable designs  ·  {} print meshes",
        count(".limo"),
        count(".3mf")
    )
}

const SHELVES: &[(&str, &[u8])] = &[
    (
        "Sample 1.limo",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/independent-square.limo"
        )),
    ),
    (
        "Sample 2.limo",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/square-lid.limo"
        )),
    ),
    (
        "Sample 3.limo",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/cupboard/Sample3.limo"
        )),
    ),
    (
        "Sample 4.limo",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/cupboard/Sample4.limo"
        )),
    ),
    (
        "Would you send it.pdf",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/output/pdf/would-you-send-it.pdf"
        )),
    ),
    companion!("cupboard", "Alder.limo"),
    companion!("cupboard", "Willow.limo"),
    companion!("cupboard", "Boards.limo"),
    companion!("cupboard", "Seated.limo"),
    companion!("cupboard", "ShortRail.limo"),
    (
        "Where does the push land.pdf",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/output/pdf/where-does-the-push-land.pdf"
        )),
    ),
    companion!("cupboard", "CupboardA.limo"),
    companion!("cupboard", "CupboardB.limo"),
    companion!("cupboard", "CupboardC.limo"),
    companion!("cupboard", "CupboardD.limo"),
    companion!("cupboard", "EndTab.limo"),
    companion!("cupboard", "MovedDoor.limo"),
    companion!("cupboard", "SmallRecess.limo"),
    companion!("cupboard", "PlateStop.limo"),
    companion!("cupboard", "ShiftedPlate.limo"),
    companion!("cupboard", "NotchedPlate.limo"),
    companion!("cupboard", "NewMount.limo"),
    (
        "Keep the post still.pdf",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/output/pdf/keep-the-post-still.pdf"
        )),
    ),
    (
        "Move it or cut it.pdf",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/output/pdf/move-it-or-cut-it.pdf"
        )),
    ),
    companion!("cupboard", "Frame.limo"),
    companion!("cupboard", "Shelf.limo"),
    companion!("cupboard", "Frame.3mf"),
    companion!("cupboard", "Shelf.3mf"),
    (
        "One strip, two orders.pdf",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/output/pdf/one-strip-two-orders.pdf"
        )),
    ),
    (
        "Turn the shelf.pdf",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/output/pdf/turn-the-shelf.pdf"
        )),
    ),
    (
        "Where will you stop.pdf",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/output/pdf/where-will-you-stop.pdf"
        )),
    ),
    companion!("cupboard", "Start here.txt"),
];

pub(super) fn save_shelves(parent: &std::path::Path) -> Result<(), String> {
    save_set(parent, "Annie Shelves", SHELVES)
}
const LIDS: &[(&str, &[u8])] = &[
    companion!("two-pins", "LidA.limo"),
    companion!("two-pins", "LidB.limo"),
    companion!("two-pins", "LidC.limo"),
    companion!("two-pins", "LidD.limo"),
    companion!("two-pins", "LidE.limo"),
    companion!("two-pins", "LidF.limo"),
    companion!("two-pins", "Matched.limo"),
    companion!("two-pins", "Sliding.limo"),
    companion!("two-pins", "TwoLids.limo"),
    companion!("two-pins", "StarOrder.limo"),
    companion!("two-pins", "MixedSet.limo"),
    companion!("two-pins", "Start here.txt"),
];

pub(super) fn save_lids(parent: &std::path::Path) -> Result<(), String> {
    save_set(parent, "Annie Lids", LIDS)
}

pub(super) fn save_kit(parent: &std::path::Path) -> Result<(), String> {
    save_set(parent, "Annie Cart Shop", KIT)
}
fn save_set(parent: &std::path::Path, title: &str, items: &[(&str, &[u8])]) -> Result<(), String> {
    let folder = parent.join(title);
    std::fs::create_dir(&folder)
        .map_err(|_| format!("Choose a writable folder without {title}"))?;
    for (name, bytes) in items {
        limo_cad_project_file::write_binary_file_new(&folder.join(name), bytes)
            .map_err(|_| format!("Kit incomplete at {name}. Choose a new folder."))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_shelf_studies_reopen_without_replacing_work() {
        let root = std::env::temp_dir().join(format!("annie-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        save_shelves(&root).unwrap();
        let folder = root.join("Annie Shelves");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), SHELVES.len());
        for (name, bytes) in SHELVES {
            let data = std::fs::read(folder.join(name)).unwrap();
            assert_eq!(&data, bytes);
            if name.ends_with(".limo") {
                limo_cad_project_file::ProjectArchive::decode(data).unwrap();
            } else if name.ends_with(".3mf") {
                assert!(data.starts_with(b"PK"));
            } else if name.ends_with(".pdf") {
                assert!(data.starts_with(b"%PDF-"));
            }
        }
        let changed = folder.join("Sample 1.limo");
        std::fs::write(&changed, b"work in progress").unwrap();
        assert!(save_shelves(&root).is_err());
        assert_eq!(std::fs::read(&changed).unwrap(), b"work in progress");
        for (name, _) in SHELVES {
            std::fs::remove_file(folder.join(name)).unwrap();
        }
        std::fs::remove_dir(folder).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn annie_lids_keep_editable_assemblies_and_never_replace_an_edit() {
        let root = std::env::temp_dir().join(format!("annie-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        save_lids(&root).unwrap();
        let folder = root.join("Annie Lids");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), LIDS.len());
        for (name, bytes) in LIDS {
            let copy = std::fs::read(folder.join(name)).unwrap();
            assert_eq!(&copy, bytes);
            if name.ends_with(".limo") {
                limo_cad_project_file::ProjectArchive::decode(copy).unwrap();
            }
        }
        let lid = folder.join("LidC.limo");
        std::fs::write(&lid, b"learner change").unwrap();
        assert!(save_lids(&root).is_err());
        assert_eq!(std::fs::read(&lid).unwrap(), b"learner change");
        for (name, _) in LIDS {
            std::fs::remove_file(folder.join(name)).unwrap();
        }
        std::fs::remove_dir(folder).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn annie_kit_is_a_new_folder_of_matched_models_and_prints() {
        let root = std::env::temp_dir().join(format!("annie-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        save_kit(&root).unwrap();
        let folder = root.join("Annie Cart Shop");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), KIT.len());
        for name in [
            "StraightPin.limo",
            "ShoulderPin.limo",
            "FixedShoulder.limo",
            "OpeningA.limo",
            "OpeningB.limo",
            "QuarterTurn.limo",
            "TwoStops.limo",
            "slider-stop.limo",
            "Travel390.limo",
        ] {
            let path = folder.join(name);
            limo_cad_project_file::ProjectArchive::decode(std::fs::read(path).unwrap()).unwrap();
        }
        let pin = folder.join("FitPin.limo");
        std::fs::write(&pin, b"family edit").unwrap();
        assert!(save_kit(&root).is_err());
        assert_eq!(std::fs::read(&pin).unwrap(), b"family edit");
        for (name, bytes) in KIT {
            let path = folder.join(name);
            if path != pin {
                assert_eq!(std::fs::read(&path).unwrap(), *bytes);
            }
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(folder).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
