//! A single line through the rim, sampled on the same section contours
//! used by the probe tool. The centre line says nothing about radial fit.
use super::*;
use bevy::math::DVec3;
use limo_cad_occt::section_review::{probe_spans, SectionSpan};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub(super) struct Axis {
    along: usize,
    at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum Trace {
    Clear,
    Block {
        axis: &'static str,
        start: f64,
        end: f64,
    },
    Several(usize),
}

impl Axis {
    // Only label a centre line when the section contains the rim's axis.
    // A world-aligned slice can still give a useful view of a tilted hole.
    pub(super) fn new(centre: DVec3, normal: DVec3, plane: &str) -> Option<Self> {
        let [u, v] = match plane {
            "xz" => [0, 2],
            "yz" => [1, 2],
            _ => [0, 1],
        };
        if normal[u].abs() > 1. - 1e-12 {
            Some(Self {
                along: 0,
                at: centre[v],
            })
        } else if normal[v].abs() > 1. - 1e-12 {
            Some(Self {
                along: 1,
                at: centre[u],
            })
        } else {
            None
        }
    }

    fn spans(self, r: &SectionReview) -> Option<Vec<SectionSpan>> {
        if r.outcome != SectionOutcome::MaterialSection || !r.source_errors.is_empty() {
            return None;
        }
        let [a, b, c, d] = r.bounds_mm?;
        let (lo, hi) = if self.along == 0 { (b, d) } else { (a, c) };
        if self.at <= lo || self.at >= hi {
            return None;
        }
        // On a contour running along the line a half-open crossing rule
        // can select either side. Leave this boundary undecided.
        if r.section.iter().any(|l| {
            l.points.windows(2).any(|pair| {
                pair.iter()
                    .all(|p| (p[1 - self.along] - self.at).abs() < 1e-8)
            })
        }) {
            return None;
        }
        if self.along == 0 {
            return probe_spans(&r.section, self.at).ok();
        }
        let mut lines = r.section.clone();
        for line in &mut lines {
            for p in &mut line.points {
                p.swap(0, 1);
            }
        }
        probe_spans(&lines, self.at).ok()
    }
    pub(super) fn read(self, r: &SectionReview) -> Option<Trace> {
        let spans = self.spans(r)?;
        Some(match spans.as_slice() {
            [] => Trace::Clear,
            [s] => Trace::Block {
                axis: r.request.plane.labels()[self.along],
                start: s.start_mm,
                end: s.end_mm,
            },
            _ => Trace::Several(spans.len()),
        })
    }

    // A screen-size diagram, with the full dimensioned SVG kept for export.
    pub(super) fn display(line: Option<Self>, r: &SectionReview) -> Option<String> {
        if r.request.probe_mm.is_some()
            || !r.source_errors.is_empty()
            || r.outcome != SectionOutcome::MaterialSection
        {
            return None;
        }
        let [x, y, right, top] = r.bounds_mm?;
        let (w, h) = (right - x, top - y);
        let scale = (696. / w).min(346. / h);
        let pos = |[a, b]: [f64; 2]| {
            [
                400. + (a - x - w * 0.5) * scale,
                290. - (b - y - h * 0.5) * scale,
            ]
        };

        let mut svg = String::from(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600"><rect width="800" height="600" fill="white"/>"##,
        );
        let axis = r.request.plane.labels();
        let title = if let Some(mark) = line {
            format!(
                "{} at {} {:.3} mm",
                axis[mark.along],
                axis[1 - mark.along],
                mark.at
            )
        } else {
            format!("{} × {} section", axis[0], axis[1])
        };
        write!(svg,r##"<text x="40" y="64" font-size="42" font-family="sans-serif" fill="#173245">{title}</text>"##).ok()?;
        // Sample the hatch with the same half-open crossings as the probe.
        svg.push_str(r##"<g fill="none" stroke="#93c9bc" stroke-width="4">"##);
        for j in 0..(h * scale / 10.).floor() as usize {
            let v = y + (j as f64 + 0.5) * 10. / scale;
            for s in probe_spans(&r.section, v).ok()? {
                let [l, t] = pos([s.start_mm, v]);
                let [u, _] = pos([s.end_mm, v]);
                write!(svg, r#"<path d="M{l:.2} {t:.2}H{u:.2}"/>"#).ok()?;
            }
            if svg.len() > 2_000_000 {
                return None;
            }
        }
        svg.push_str(r##"</g><g fill="none" stroke="#173245" stroke-width="3">"##);
        for line in &r.section {
            svg.push_str("<polyline points=\"");
            for p in &line.points {
                let [l, t] = pos(*p);
                write!(svg, "{l:.2},{t:.2} ").ok()?;
            }
            svg.push_str("\"/>");
        }
        let dimensions;
        let caption = if let Some(mark) = line {
            let spans = mark.spans(r)?;
            let uv = |s| {
                if mark.along == 0 {
                    pos([s, mark.at])
                } else {
                    pos([mark.at, s])
                }
            };
            let (lo, hi) = if mark.along == 0 {
                (x, right)
            } else {
                (y, top)
            };
            let [a, b] = uv(lo - 36. / scale);
            let [c, d] = uv(hi + 36. / scale);
            write!(svg,r##"</g><path d="M{a} {b}L{c} {d}" stroke="#1164a2" stroke-width="5" stroke-dasharray="13 9"/>"##).ok()?;
            for s in &spans {
                let [l, t] = uv(s.start_mm);
                let [u, v] = uv(s.end_mm);
                write!(
                    svg,
                    r##"<path d="M{l} {t}L{u} {v}" stroke="#a33712" stroke-width="14"/>"##
                )
                .ok()?;
            }
            if spans.is_empty() {
                "No material on line"
            } else {
                "Solid bar = material"
            }
        } else {
            svg.push_str("</g>");
            dimensions = format!("{w:.3} × {h:.3} mm");
            dimensions.as_str()
        };
        write!(svg,r##"<text x="40" y="565" font-size="42" font-family="sans-serif" fill="#173245">{caption}</text></svg>"##).ok()?;
        Some(svg)
    }
}

impl Trace {
    pub(in super::super) fn label(self) -> String {
        match self {
            Self::Clear => "Centre line clear in this sample.\nCheck the width too.".into(),
            Self::Block { axis, start, end } => format!(
                "Material along {axis} ≈ {:.3} mm\n{start:.3} to {end:.3} mm",
                end - start
            ),
            Self::Several(n) => {
                format!("{n} material spans on the centre line. Check each in turn.")
            }
        }
    }
}
