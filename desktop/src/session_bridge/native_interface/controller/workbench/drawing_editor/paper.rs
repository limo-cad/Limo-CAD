//! Read the applied sheet, using exactly the projection drawn on this revision.
//! The ruler never changes the drawing, zoom, selection or pending form.
use super::*;

pub(super) fn scope(document: &DrawingDocumentDto) -> String {
    document
        .sheets
        .iter()
        .position(|s| Some(s.id) == document.active_sheet_id)
        .map_or_else(
            || "Drawing".to_string(),
            |i| format!("PDF · {} of {}", i + 1, document.sheets.len()),
        )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Size {
    pub span: [f64; 2],
    pub scale: f64,
    pub outside: bool,
}
impl Size {
    fn projected(
        span: [f64; 2],
        view: &limo_cad_sketch::DrawingViewDto,
        paper: [f64; 2],
    ) -> Option<Self> {
        let scale = view.scale;
        let span = span.map(|n| n * scale);
        if !scale.is_finite()
            || scale <= 0.
            || span.iter().any(|n| !n.is_finite() || *n < 0.)
            || view.position.iter().any(|n| !n.is_finite())
        {
            return None;
        }
        let outside = (0..2).any(|i| {
            view.position[i] - span[i] * 0.5 < 0. || view.position[i] + span[i] * 0.5 > paper[i]
        });
        Some(Self {
            span,
            scale,
            outside,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Review {
    pub sheet: usize,
    pub total: usize,
    pub views: usize,
    pub index: usize,
    pub paper: [f64; 2],
    pub model: Option<[f64; 2]>,
    pub applied: Option<Size>,
    pub draft: Option<Size>,
    pub pending: bool,
    pub invalid: bool,
}

impl Review {
    pub(super) fn read(
        world: &World,
        editor: &Editor,
        state: &Workbench,
        index: usize,
    ) -> Option<Self> {
        let doc = &editor.document;
        let (i, sheet) = doc
            .sheets
            .iter()
            .enumerate()
            .find(|(_, s)| Some(s.id) == doc.active_sheet_id)?;
        let (w, h) = drawing_paper::sheet_size(sheet);
        let paper = [f64::from(w), f64::from(h)];
        let mut check = Self {
            sheet: i + 1,
            total: doc.sheets.len(),
            views: sheet.views.len(),
            index,
            paper,
            model: None,
            applied: None,
            draft: None,
            invalid: false,
            pending: editor.draft.as_ref().is_some_and(Draft::dirty),
        };
        let Some(view) = sheet.views.get(index) else {
            return Some(check);
        };
        // Breaks shorten a view and details crop it. Do not extend a simple
        // width-times-scale rule to a derived drawing.
        if view.derivation.is_some() {
            return Some(check);
        }
        let Some(span) = drawing_paper::with_projections(world, state, |p, _| {
            let (source, geometry) = p.get(&view.id)?;
            if source != view || geometry.visible.is_empty() {
                return None;
            }
            let [x, y, right, bottom] = geometry.bounds;
            Some([right - x, bottom - y])
        })
        .flatten() else {
            return Some(check);
        };
        if let Some(applied) = Size::projected(span, view, paper) {
            check.model = Some(span);
            check.applied = Some(applied);
            if let Some(draft) = editor
                .draft
                .as_ref()
                .filter(|d| d.dirty() && d.selection == Selection::View(view.id))
            {
                if let Ok(edit) = draft.view_edit(doc) {
                    check.draft = Size::projected(span, &edit.view, paper);
                }
                check.invalid = check.draft.is_none();
            }
        }
        Some(check)
    }

    fn guidance(self) -> &'static str {
        if self.views == 0 {
            "No views on this sheet. Go back and add a view or choose another sheet."
        } else if self.applied.is_none() {
            "No simple outline to compare. Inspect this view and its labels in the saved PDF."
        } else if self.invalid {
            "Cannot read this draft. Go back and check the scale and position."
        } else if self.draft.is_some_and(|v| v.outside) {
            "Draft crosses the paper edge. Check scale and position before Apply."
        } else if self.applied.is_some_and(|v| v.outside) {
            "The applied view crosses the paper edge. Check scale and position."
        } else if self.pending {
            "Export uses the applied sheet. Go back to Apply or Reset, then check again."
        } else {
            "Zoom changes only the screen. Check labels and margins in the saved PDF."
        }
    }
}

pub(crate) fn number(v: f64) -> String {
    if v.abs() >= 10000. || (v != 0. && v.abs() < 0.01) {
        format!("{v:.2e}")
    } else {
        format!("{v:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

pub(crate) fn pair([a, b]: [f64; 2]) -> String {
    format!("{} × {}", number(a), number(b))
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    editor: &mut Editor,
    state: &Workbench,
    index: usize,
    height: f32,
    side: f32,
) -> Result<(), String> {
    let check = Review::read(world, editor, state, index).ok_or("Select a sheet to review")?;
    let theme = crate::native_viewport::ui::theme(world);
    let w = side.max(248.);
    let bottom = (height - 66.).max(380.);
    let roomy = bottom >= 503.;
    let view = editor.document.sheets[check.sheet - 1].views.get(index);
    let widgets = &mut editor.widgets;
    widgets.panel(
        world,
        camera,
        "drawing-editor-panel",
        rect(0., 112., w, bottom - 112.),
        theme.panel,
        44,
    );
    let line = |world: &mut World,
                widgets: &mut Widgets,
                key: &str,
                y: f32,
                h: f32,
                label: &str,
                size: f32| {
        widgets.text(
            world,
            camera,
            key,
            rect(12., y, w - 24., h),
            label,
            size,
            45,
        );
    };
    line(world, widgets, "paper-review", 120., 22., "On paper", 14.);
    panel::button(
        (world, camera, widgets),
        "paper-back",
        "Back to edits",
        Command::Paper,
        rect(w - 119., 115., 109., 28.),
        false,
    )?;
    line(
        world,
        widgets,
        "paper-page",
        149.,
        22.,
        &format!(
            "Sheet {} of {} only · {} mm",
            check.sheet,
            check.total,
            pair(check.paper)
        ),
        11.,
    );
    let title = if let Some(view) = view {
        let mut chars = view.name.chars();
        let mut label: String = chars.by_ref().take(17).collect();
        if chars.next().is_some() {
            label.push('…');
        }
        format!("{} / {}   {}", index + 1, check.views, label)
    } else {
        "No drawing views".into()
    };
    line(world, widgets, "paper-view", 173., 22., &title, 12.);
    let stride = if roomy { 49. } else { 34. };
    let first = if roomy { 228. } else { 199. };
    if roomy && check.model.is_some() {
        line(
            world,
            widgets,
            "paper-key",
            201.,
            19.,
            "Projected size in mm · bars show width",
            10.,
        );
    }
    let rows = [
        ("Projection", check.model, theme.mute),
        ("PDF now", check.applied.map(|s| s.span), theme.accent),
        ("Draft", check.draft.map(|s| s.span), theme.ink),
    ];
    let largest = rows
        .iter()
        .filter_map(|(_, s, _)| s.map(|p| p[0]))
        .fold(0., f64::max);
    let mut end = first;
    for (i, (name, span, color)) in rows.into_iter().enumerate() {
        let Some(span) = span else { continue };
        let y = first + i as f32 * stride;
        let text = format!("{name}   {} mm", pair(span));
        line(
            world,
            widgets,
            &format!("paper-size-{i}"),
            y,
            19.,
            &text,
            12.,
        );
        widgets.panel(
            world,
            camera,
            &format!("paper-rule-{i}"),
            rect(12., y + 23., w - 24., 1.),
            theme.edge,
            45,
        );
        if span[0] > 0. {
            widgets.panel(
                world,
                camera,
                &format!("paper-span-{i}"),
                rect(12., y + 21., (w - 24.) * (span[0] / largest) as f32, 6.),
                color,
                46,
            );
        }
        end = y + stride;
    }
    if let Some(applied) = check.applied {
        let scales = if let Some(draft) = check.draft {
            format!(
                "Scale ×{}   →   ×{}",
                number(applied.scale),
                number(draft.scale)
            )
        } else {
            format!("View scale ×{}", number(applied.scale))
        };
        line(world, widgets, "paper-scale", end, 18., &scales, 11.);
        end += 21.;
    }
    line(
        world,
        widgets,
        "paper-guidance",
        end + 1.,
        48.,
        check.guidance(),
        11.,
    );
    if view.is_some() {
        let y = end + 49.;
        panel::button(
            (world, camera, widgets),
            "paper-prev",
            "Previous view",
            Command::PaperView(-1),
            rect(10., y, (w - 26.) / 2., 28.),
            index == 0,
        )?;
        panel::button(
            (world, camera, widgets),
            "paper-next",
            "Next view",
            Command::PaperView(1),
            rect(w / 2. + 3., y, (w - 26.) / 2., 28.),
            index + 1 >= check.views,
        )?;
    }
    Ok(())
}
