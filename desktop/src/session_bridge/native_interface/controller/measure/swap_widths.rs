//! A proposed set of round diameters in the swap exercise. Blank fields
//! use the unrounded CAD hole and the pin from Pin gap. Nothing here is a
//! measured print or a change to either the drawing or the physical log.
use super::*;

pub(super) const LABELS: [&str; 4] = ["Pin A", "Pin B", "Guide 1", "Guide 2"];

pub(super) struct Fit {
    pub(super) gaps: [f64; 4],
    pub(super) outside: [bool; 4],
}

impl Fit {
    pub(super) fn read(inputs: &[String; 4], limits: &Gaps) -> Result<Self, String> {
        let mut sizes = [
            limits.nominal.pin,
            limits.nominal.pin,
            limits.nominal.hole,
            limits.nominal.hole,
        ];
        let mut outside = [false; 4];
        for (i, field) in inputs.iter().enumerate() {
            if field.trim().is_empty() {
                continue;
            }
            let Some(size) = dimension(field).filter(|v| *v > 0.) else {
                return Err(format!(
                    "{} needs a positive diameter in mm. Clear it to use the starting size.",
                    LABELS[i]
                ));
            };
            let (min, max) = if i < 2 {
                (limits.large.pin, limits.small.pin)
            } else {
                (limits.small.hole, limits.large.hole)
            };
            outside[i] = difference(size, min) < 0. || difference(size, max) > 0.;
            sizes[i] = size;
        }
        let gaps = std::array::from_fn(|i| difference(sizes[2 + i % 2], sizes[i / 2]));
        Ok(Self { gaps, outside })
    }

    pub(super) fn passes(&self) -> [bool; 4] {
        self.gaps.map(|gap| gap > 0.)
    }
}

pub(super) fn limits(outside: [bool; 4]) -> String {
    let names = ["A", "B", "1", "2"]
        .into_iter()
        .zip(outside)
        .filter_map(|(label, out)| out.then_some(label))
        .collect::<Vec<_>>();
    match names.as_slice() {
        [] => "All within limits".into(),
        [n @ ("A" | "B")] => format!("Pin {n} outside limits"),
        [n] => format!("Guide {n} outside limits"),
        _ => format!("Outside limits · {}", names.join(", ")),
    }
}
