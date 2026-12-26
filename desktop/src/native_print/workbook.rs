//! Workshop sheets use a Letter viewBox in points. Some lines also
//! specify a narrower allocation with textLength.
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
        let points = |value: &str| {
            value
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or("Invalid workbook label dimension")
        };
        let x = points(label.attribute("x").unwrap_or("0"))?;
        let limit = match label.attribute("textLength") {
            Some(length) => points(length)?,
            // A rotated dimension or translated cutout has its own axes.
            // Its x coordinate says nothing about the page margins.
            None if label.ancestors().any(|n| n.has_attribute("transform")) => continue,
            // Older sheets leave the line length to the chosen font.
            // Keep the original anchor and a quarter inch of clear paper.
            None => {
                let left = x - 18.;
                let right = 612. - 18. - x;
                match label.ancestors().find_map(|n| n.attribute("text-anchor")) {
                    Some("middle") => 2. * left.min(right),
                    Some("end") => left,
                    _ => right,
                }
            }
        };
        if limit <= 0. {
            return Err("Workbook line width must be positive".into());
        }
        if width <= limit {
            continue;
        }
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

/// Export the actual teaching order, including supplemental sheets. Each
/// illustration has its own resource dictionary and its original paper size.
pub(super) fn packet<'a>(sheets: impl Iterator<Item = &'a str>) -> Result<Vec<u8>, String> {
    use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};
    use std::collections::HashMap;
    let mut next = Ref::new(1);
    let catalog = next.bump();
    let pages = next.bump();
    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(pages);
    let mut ids = Vec::new();
    for svg in sheets {
        let (tree, _, dpi) = super::Page::resolve(svg, true)?;
        let unit = 72. / dpi;
        let w = tree.size().width() * unit;
        let h = tree.size().height() * unit;
        let (chunk, art) = svg2pdf::to_chunk(
            &super::pdf::pdf_tree(&tree, dpi)?,
            svg2pdf::ConversionOptions {
                embed_text: false,
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
        let mut names = HashMap::new();
        let chunk = chunk.renumber(|old| *names.entry(old).or_insert_with(|| next.bump()));
        let graphic = *names.get(&art).ok_or("Missing worksheet illustration")?;
        let id = next.bump();
        let stream = next.bump();
        let name = Name(b"Worksheet");
        let mut page = pdf.page(id);
        page.parent(pages)
            .media_box(Rect::new(0., 0., w, h))
            .contents(stream);
        page.resources().x_objects().pair(name, graphic);
        page.finish();
        let mut content = Content::new();
        content.transform([w, 0., 0., h, 0., 0.]).x_object(name);
        pdf.stream(stream, &content.finish());
        pdf.extend(&chunk);
        ids.push(id);
    }
    if ids.is_empty() {
        return Err("Choose a workshop question first.".into());
    }
    let count = ids.len() as i32;
    pdf.pages(pages).kids(ids).count(count);
    Ok(pdf.finish())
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
