// The same editable examples and measured meshes ship in the repository.
macro_rules! companion {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../examples/annie/print/",
                $name
            )) as &[u8],
        )
    };
}

const KIT: &[(&str, &[u8])] = &[
    companion!("README.md"),
    companion!("FitCoupon.limo"),
    companion!("FitCoupon.3mf"),
    companion!("CartWheel.limo"),
    companion!("CartWheel.3mf"),
    companion!("LowWheel.limo"),
    companion!("LowWheel.3mf"),
    companion!("FitPin.limo"),
    companion!("FitPin.3mf"),
    companion!("FitLadder.3mf"),
    (
        "pin-fit-ladder.limo",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/pin-fit-ladder.limo"
        )),
    ),
];

pub(super) fn save_kit(parent: &std::path::Path) -> Result<(), String> {
    let folder = parent.join("Annie Cart Shop");
    std::fs::create_dir(&folder).map_err(|_| "Choose a writable folder without Annie Cart Shop")?;
    for (name, bytes) in KIT {
        limo_cad_project_file::write_binary_file_new(&folder.join(name), bytes)
            .map_err(|_| format!("Kit incomplete at {name}. Choose a new folder."))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_kit_is_a_new_folder_of_matched_models_and_prints() {
        let root = std::env::temp_dir().join(format!("annie-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        save_kit(&root).unwrap();
        let folder = root.join("Annie Cart Shop");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 11);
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
