//! Offline practice uses only bundled archives. No search path or file picker.
#[derive(PartialEq)]
pub(super) struct Sample {
    pub name: &'static str,
    pub bytes: &'static [u8],
}

macro_rules! sample {
    ($dir:literal, $name:literal) => {
        Sample {
            name: $name,
            bytes: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../examples/annie/",
                $dir,
                $name
            )),
        }
    };
}

pub(super) fn for_guide(id: &str) -> &'static [Sample] {
    match id {
        "sketch_formula" => &[sample!("cupboard/", "Sample4.limo")],
        "section_pair" => &[
            sample!("cupboard/", "CupboardB.limo"),
            sample!("cupboard/", "EndTab.limo"),
        ],
        "section_relief" => &[sample!("cupboard/", "EndTab.limo")],
        "measure_step" => &[sample!("print/", "Robin.limo")],
        "measure_post" => &[
            sample!("cupboard/", "ShiftedPlate.limo"),
            sample!("cupboard/", "NotchedPlate.limo"),
        ],
        "measure_inside" => &[sample!("print/", "FitCoupon.limo")],
        "measure_bore_move" => &[sample!("print/", "OffsetCam.limo")],
        "measure_foot" => &[sample!("print/", "OffsetCam.limo")],
        "pin_layouts" => &[
            sample!("two-pins/", "Matched.limo"),
            sample!("two-pins/", "Sliding.limo"),
        ],
        "measure_stem" => &[
            sample!("guide-ends/", "ShoulderPin.limo"),
            sample!("guide-ends/", "FixedShoulder.limo"),
        ],
        "measure_precision" => &[
            sample!("", "print-fit.limo"),
            sample!("rounding/", "OpeningA.limo"),
            sample!("rounding/", "OpeningB.limo"),
        ],
        "measure_planes" => &[sample!("", "StepStand.limo")],
        "assembly_workspace" => &[sample!("frames/", "QuarterTurn.limo")],
        "assembly_study" => &[sample!("motion/", "Travel390.limo")],
        "face_levels" => &[sample!("", "Runner.limo")],
        "field_math" => &[sample!("cupboard/", "Seated.limo")],
        "move_contact" => &[
            sample!("cupboard/", "Seated.limo"),
            sample!("cupboard/", "ShortRail.limo"),
        ],
        "trial_block" => &[sample!("", "NewEdge.limo")],
        "fixed_partner" => &[sample!("", "Kite.limo")],
        "projection_use" => &[
            sample!("", "Lime.limo"),
            sample!("", "Plum.limo"),
            sample!("", "Kite.limo"),
        ],
        "history_projection" => &[sample!("", "LostEdge.limo")],
        "hole_location" => &[sample!("mass/", "Pebble.limo")],
        "mass_trial" => &[sample!("print/", "FitCoupon.limo")],
        "print_limit_coupon" => &[sample!("print/", "LimitStrip.limo")],
        "print_fit" => &[sample!("print/", "Strip7.limo")],
        "files_3mf" => &[sample!("print/", "WallRing.limo")],
        "print_modifier" => &[sample!("print/", "FitCoupon.limo")],
        "print_presets" => &[sample!("print/", "SameFour.limo")],
        _ => &[],
    }
}
