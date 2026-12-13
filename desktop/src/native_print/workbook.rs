//! The workshop SVGs give each line a horizontal allocation in points.
//! Resolving missing glyphs introduces font runs (tspans). The shaper
//! applies textLength to individual runs, so a parent's fit can disappear.
//! Fit the entire shaped line around its original anchor. Never scale
//! paper, grids, geometry, or user drawings.
use resvg::usvg::{roxmltree, Group, Node, Options, Tree};
use std::fmt::Write;

fn widths(group: &Group, output: &mut Vec<f32>) {
    for node in group.children() {
        match node {
            Node::Group(group) => widths(group, output),
            Node::Text(text) => output.push(text.bounding_box().width()),
            _ => (),
        }
    }
}

pub(super) fn parse(svg: &str, options: &Options<'_>) -> Result<Tree, String> {
    let render = |src: &str| Tree::from_str(src, options).map_err(|e| e.to_string());
    let first = render(svg)?;
    let mut shaped = vec![];
    widths(first.root(), &mut shaped);
    let doc = roxmltree::Document::parse(svg).map_err(|e| e.to_string())?;
    // Bundled single-line labels are drawn in document order. Fail if a
    // future sheet introduces a hidden or unrenderable label.
    let labels = doc.descendants().filter(|n| n.has_tag_name("text"));
    if labels.clone().count() != shaped.len() {
        return Err("A workbook label did not render".into());
    }
    let mut out = String::with_capacity(svg.len());
    let mut cursor = 0;
    for (label, width) in labels.zip(shaped) {
        let Some(limit) = label.attribute("textLength") else {
            continue;
        };
        let points = |value: &str| {
            value
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or("Invalid workbook label dimension")
        };
        let limit = points(limit)?;
        if limit <= 0. {
            return Err("Workbook line width must be positive".into());
        }
        if width <= limit {
            continue;
        }
        let x = points(label.attribute("x").unwrap_or("0"))?;
        let ratio = limit / width;
        let range = label.range();
        out.push_str(&svg[cursor..range.start]);
        write!(
            out,
            r#"<g transform="translate({x} 0) scale({ratio} 1) translate({} 0)">{}</g>"#,
            -x,
            &svg[range.clone()]
        )
        .unwrap();
        cursor = range.end;
    }
    if cursor == 0 {
        return Ok(first);
    }
    out.push_str(&svg[cursor..]);
    render(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn long_fallback_runs_share_a_box_and_leave_matching_pieces_untouched() {
        let mut fonts = resvg::usvg::fontdb::Database::new();
        fonts.load_font_data(bevy::text::DEFAULT_FONT_DATA.to_vec());
        let options = Options {
            fontdb: Arc::new(fonts),
            font_family: "Fira Mono".into(),
            ..Default::default()
        };
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
            <text id="line" font-family="Fira Mono" x="42" y="20" font-size="16" textLength="72" lengthAdjust="spacingAndGlyphs"><tspan>A pair of</tspan><tspan> long runs</tspan></text>
            <rect id="gauge" x="42" y="30" width="100" height="30"/>
        </svg>"#;
        let page = parse(svg, &options).unwrap();
        let line = page.node_by_id("line").unwrap().abs_bounding_box().unwrap();
        let gauge = page
            .node_by_id("gauge")
            .unwrap()
            .abs_bounding_box()
            .unwrap();
        assert!(
            (line.x() - 42.).abs() < 0.05 && (line.width() - 72.).abs() < 0.05,
            "{line:?}"
        );
        assert_eq!((gauge.x(), gauge.width()), (42., 100.));
    }
}
