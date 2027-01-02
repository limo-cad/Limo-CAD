//! Read the applied sheet, using exactly the projection drawn on this revision.
//! The ruler never changes the drawing, zoom, selection or pending form.
use super::*;
mod order;
pub(super) use order::swap;

pub(super) fn scope(document: &DrawingDocumentDto) -> &'static str {
    if document.active_sheet_id.is_some() {
        "PDF · this sheet"
    } else {
        "Drawing"
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Size {
    pub span: [f64; 2],
    centre: [f64; 2],
    pub scale: f64,
    pub outside: bool,
}
impl Size {
    // Keep the span readout about the part. Only the placement check
    // reserves room for the centered screen caption and left-aligned PDF
    // caption. Extra leaders and annotation ink still require inspection.
    fn with_caption(
        mut self,
        view: &limo_cad_sketch::DrawingViewDto,
        geometry: &limo_cad_occt::DrawingProjectionDto,
        font: f64,
    ) -> (Self, Self) {
        let label = drawing_paper::view_name_label(view, geometry, font, None);
        let caption = Self {
            span: [f64::from(label.width_mm), f64::from(label.height_mm)],
            centre: [f64::from(label.x), f64::from(label.y)],
            ..self
        };
        let export = format!("{}  (scale {})", view.name, view.scale);
        let pdf_left =
            view.position[0] - (geometry.bounds[2] - geometry.bounds[0]) * view.scale * 0.5;
        let pdf_right = pdf_left + limo_cad_occt::drawing_presentation::text::width(&export, font);
        let left = (self.centre[0] - self.span[0] * 0.5)
            .min(caption.centre[0] - caption.span[0] * 0.5)
            .min(pdf_left);
        let right = (self.centre[0] + self.span[0] * 0.5)
            .max(caption.centre[0] + caption.span[0] * 0.5)
            .max(pdf_right);
        let bottom = self.centre[1] + self.span[1] * 0.5;
        let extra = (caption.centre[1] + caption.span[1] * 0.5 - bottom)
            .max(0.)
            .ceil();
        self.centre = [(left + right) * 0.5, self.centre[1] + extra * 0.5];
        self.span = [right - left, self.span[1] + extra];
        (self, caption)
    }

    fn projected(
        span: [f64; 2],
        view: &limo_cad_sketch::DrawingViewDto,
        paper: [f64; 2],
        centre: [f64; 2],
    ) -> Option<Self> {
        let scale = view.scale;
        let span = span.map(|n| n * scale);
        if !scale.is_finite()
            || scale <= 0.
            || span.iter().any(|n| !n.is_finite() || *n < 0.)
            || centre.iter().any(|n| !n.is_finite())
        {
            return None;
        }
        let outside =
            (0..2).any(|i| centre[i] - span[i] * 0.5 < 0. || centre[i] + span[i] * 0.5 > paper[i]);
        Some(Self {
            span,
            centre,
            scale,
            outside,
        })
    }
}

const GAP_MM: f64 = 5.;
const EDGE_MM: f64 = limo_cad_occt::drawing_export::FRAME_INSET_MM + GAP_MM;

fn title_block(paper: [f64; 2]) -> ([f64; 2], [f64; 2]) {
    let [x, y, width, height] = limo_cad_occt::drawing_export::title_block_bounds(paper);
    ([x + width * 0.5, y + height * 0.5], [width, height])
}

// Keep a 5 mm gap to the exported frame, title block and other view
// boxes. Leaders, text and tables still need human review.
fn slide(
    current: Size,
    paper: [f64; 2],
    others: &[Size],
    axis: usize,
    origin: [f64; 2],
) -> Option<f64> {
    let fixed = 1 - axis;
    let low = current.span.map(|n| EDGE_MM + n * 0.5);
    let high = [paper[0] - low[0], paper[1] - low[1]];
    if !(low[fixed]..=high[fixed]).contains(&current.centre[fixed]) || low[axis] > high[axis] {
        return None;
    }
    // Moving the centre is equivalent to avoiding intervals expanded by
    // half this box's size. Walk outwards from the requested position in both directions.
    let title = title_block(paper);
    let mut blocked: Vec<_> = others
        .iter()
        .map(|v| (v.centre, v.span))
        .chain([title])
        .filter_map(|(centre, span)| {
            let radius = |i: usize| (span[i] + current.span[i]) * 0.5 + GAP_MM;
            if (current.centre[fixed] - centre[fixed]).abs() >= radius(fixed) {
                return None;
            }
            let r = radius(axis);
            Some([centre[axis] - r, centre[axis] + r])
        })
        .collect();
    let start = current.centre[axis];
    let mut left = start.min(high[axis]);
    let mut right = start.max(low[axis]);
    blocked.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    for [lo, hi] in &blocked {
        if right > *lo && right < *hi {
            right = *hi;
        }
    }
    blocked.sort_unstable_by(|a, b| b[1].total_cmp(&a[1]));
    for [lo, hi] in blocked {
        if left > lo && left < hi {
            left = lo;
        }
    }
    let next = [left, right]
        .into_iter()
        .filter(|x| (low[axis]..=high[axis]).contains(x))
        .min_by(|a, b| (a - start).abs().total_cmp(&(b - start).abs()))?;
    // The extrema of a closed circle can shift the measured centre from
    // the polyline centre used by the drawing command.
    let position = next + (origin[axis] - start);
    ((next - start).abs() > 1e-7 && position.is_finite()).then_some(position)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Review {
    pub order: Option<order::Order>,
    pub slides: [Option<f64>; 2],
    pub moved: Option<(usize, f64, f64)>,
    caption: Option<Size>,
    pub sheet: usize,
    pub total: usize,
    pub views: usize,
    pub index: usize,
    pub paper: [f64; 2],
    max_width: f64,
    pub model: Option<[f64; 2]>,
    pub applied: Option<Size>,
    pub draft: Option<Size>,
    pub pending: bool,
    pub invalid: bool,
    pub overlap: Option<usize>,
    pub linked: bool,
    pub oblique: bool,
    pub constrained: bool,
}

impl Review {
    fn preview(
        &mut self,
        editor: &Editor,
        sheet: &limo_cad_sketch::DrawingSheetDto,
        view: &limo_cad_sketch::DrawingViewDto,
    ) -> Option<(u64, limo_cad_sketch::DrawingSheetDto)> {
        editor
            .draft
            .as_ref()
            .filter(|d| d.dirty() && matches!(d.selection, Selection::View(_)))
            .and_then(|d| d.view_edit(&editor.document).ok())
            .filter(|edit| edit.sheet_id == sheet.id)
            .and_then(|edit| {
                // Apply the same group rescale and alignment rules as the
                // command, but only to a disposable copy of this sheet.
                let mut preview = sheet.clone();
                let id = edit.view.id;
                let position = edit.view.position;
                limo_cad_sketch::update_drawing_view(&mut preview, edit.view, edit.rescale_group)
                    .ok()?;
                for (old, new) in sheet.views.iter().zip(&preview.views) {
                    if new.id == id {
                        self.constrained = view.id == id && position != new.position;
                    } else if new != old {
                        self.linked = true;
                    }
                }
                Some((id, preview))
            })
    }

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
            order: None,
            slides: [None; 2],
            moved: None,
            caption: None,
            total: doc.sheets.len(),
            views: sheet.views.len(),
            index,
            paper,
            max_width: 0.,
            model: None,
            applied: None,
            draft: None,
            invalid: false,
            overlap: None,
            linked: false,
            oblique: false,
            constrained: false,
            pending: editor.draft.as_ref().is_some_and(Draft::dirty),
        };
        let Some(view) = sheet.views.get(index) else {
            return Some(check);
        };
        // Breaks shorten a view and details crop it. Do not extend a simple
        // width-times-scale rule to a derived drawing.
        // A 1:1 isometric picture can still foreshorten an edge.
        check.oblique = matches!(
            view.kind,
            limo_cad_sketch::DrawingViewKind::Isometric | limo_cad_sketch::DrawingViewKind::Custom
        );
        if view.derivation.is_some() {
            return Some(check);
        }
        let change = check.preview(editor, sheet, view);
        if !check.pending || change.is_some() {
            check.order =
                order::Order::read(change.as_ref().map_or(sheet, |(_, preview)| preview), index);
        }
        if let Some(pair) = check.order.as_mut() {
            pair.preview = editor.swapping && pair.free_pair && pair.reversed() && !check.pending;
        }
        let editing = editor
            .draft
            .as_ref()
            .filter(|d| d.selection == Selection::View(view.id));
        let displayed = change
            .as_ref()
            .map_or(view, |(_, preview)| &preview.views[index]);
        check.moved = editing.and_then(|d| {
            let (field, _) = d.previous_position.as_ref()?;
            let axis = usize::from(d.fields[*field].path == "/position/1");
            Some((axis, view.position[axis], displayed.position[axis]))
        });
        let _ = drawing_paper::with_projections(world, state, |projections, _| {
            // Keep one width scale while paging between views. Another view
            // must not look twice as wide just because its bar was rescaled.
            let mut others = Vec::new();
            let mut occupied = Vec::new();
            let mut moving = None;
            let mut displayed_pair = true;
            for (source, geometry) in projections.values() {
                if source.derivation.is_some() || geometry.visible.is_empty() {
                    continue;
                }
                let mut bounds = geometry.bounds;
                // Display polylines can miss the extrema of a circle. The
                // annotation resolver also retains its centre and radius.
                // An arc or an occluded circle cannot supply a full outline.
                for c in geometry.circles.iter().filter(|c| c.closed && !c.hidden) {
                    for (i, x) in c.center.into_iter().enumerate() {
                        bounds[i] = bounds[i].min(x - c.radius);
                        bounds[i + 2] = bounds[i + 2].max(x + c.radius);
                    }
                }
                let [x, y, right, bottom] = bounds;
                let span = [right - x, bottom - y];
                let centre = [(x + right) * 0.5, (y + bottom) * 0.5];
                let size = |v: &limo_cad_sketch::DrawingViewDto| {
                    Size::projected(
                        span,
                        v,
                        paper,
                        drawing_paper::paper_point(v, centre, geometry),
                    )
                };
                let Some(applied) = size(source) else {
                    continue;
                };
                if let Some(pair) = check
                    .order
                    .as_mut()
                    .filter(|p| !check.pending && p.free_pair && p.reversed())
                {
                    if let Some(idx) = sheet.views.iter().position(|v| v.id == source.id) {
                        let mut moved = source.clone();
                        moved.position[1] = sheet.views[1 - idx].position[1];
                        displayed_pair &= source.position == moved.position;
                        pair.boxes[idx] = size(&moved).map(|s| {
                            s.with_caption(&moved, geometry, sheet.style.small_text_height_mm)
                                .0
                        });
                    }
                }
                let revised = change.as_ref().and_then(|(edited, preview)| {
                    preview
                        .views
                        .iter()
                        .find(|v| v.id == source.id && (*edited == source.id || *v != source))
                });
                let draft = revised.and_then(size);
                if editing.is_some() && change.is_some() {
                    let (area, caption) = draft.unwrap_or(applied).with_caption(
                        revised.unwrap_or(source),
                        geometry,
                        sheet.style.small_text_height_mm,
                    );
                    if source == view {
                        moving = Some(area);
                        check.caption = draft.map(|_| caption);
                    } else {
                        occupied.push(area);
                    }
                }
                check.max_width = check
                    .max_width
                    .max(span[0])
                    .max(applied.span[0])
                    .max(draft.map_or(0., |s| s.span[0]));
                if source.id == view.id {
                    check.model = Some(span);
                    check.applied = Some(applied);
                    check.draft = draft;
                    check.invalid = draft.is_none()
                        && editor
                            .draft
                            .as_ref()
                            .is_some_and(|d| d.dirty() && d.selection == Selection::View(view.id));
                } else {
                    others.push((source.id, draft.unwrap_or(applied)));
                }
            }
            if let Some(order) = check.order.as_mut() {
                order.offer = order.fits(paper) && (!order.preview || displayed_pair);
            }
            if let Some(current) = check.draft.or(check.applied) {
                // A box overlap is a prompt to inspect the linework. Empty
                // corners of either projection may still leave plenty of room.
                check.overlap = others
                    .iter()
                    .filter(|(_, other)| {
                        (0..2).all(|i| {
                            (current.centre[i] - other.centre[i]).abs()
                                < (current.span[i] + other.span[i]) * 0.5
                        })
                    })
                    .filter_map(|(id, _)| sheet.views.iter().position(|v| v.id == *id))
                    .min();
                // A view with children can move several boxes. Never stage a
                // single-box solution for it, or ignore an unseen projection.
                if check.draft.is_some()
                    && editing.is_some()
                    && check.moved.is_none()
                    && !check.constrained
                    && others.len() + 1 == sheet.views.len()
                    && !sheet
                        .views
                        .iter()
                        .any(|v| v.parent_view_id == Some(view.id))
                {
                    use limo_cad_sketch::DrawingViewAlignment;
                    for axis in 0..2 {
                        let locked = if axis == 0 {
                            DrawingViewAlignment::Vertical
                        } else {
                            DrawingViewAlignment::Horizontal
                        };
                        if view.parent_view_id.is_none() || view.alignment != locked {
                            check.slides[axis] = moving.and_then(|area| {
                                slide(area, paper, &occupied, axis, displayed.position)
                            });
                        }
                    }
                }
            }
        });
        Some(check)
    }

    pub(super) fn can_try_full_size(self) -> bool {
        !self.pending && !self.oblique && self.applied.is_some_and(|v| v.scale != 1.)
    }

    pub(crate) fn too_large(self, size: Size) -> bool {
        size.span[0] > self.paper[0] || size.span[1] > self.paper[1]
    }

    // Percentage bounds follow the retained paper through pan and zoom. The
    // paper clips overhangs. These guides never enter the drawing or export.
    pub(super) fn mark(
        self,
        world: &mut World,
        camera: Entity,
        state: &Workbench,
        widgets: &mut Widgets,
    ) {
        use bevy::prelude::{BorderRadius, Outline, Val};
        let Some(paper) = state.widgets.entity("drawing-paper") else {
            return;
        };
        let accent = crate::native_viewport::ui::theme(world).accent;
        let proposed = self
            .order
            .filter(|p| p.preview)
            .map(|p| p.boxes)
            .unwrap_or_default();
        for (key, size, color, z) in [
            ("paper-swap-first", proposed[0], DRAFT, 18),
            ("paper-swap-second", proposed[1], DRAFT, 18),
            (
                "paper-current",
                self.applied
                    .filter(|_| !self.order.is_some_and(|p| p.preview)),
                accent,
                17,
            ),
            ("paper-proposed", self.draft, DRAFT, 18),
            ("paper-caption", self.caption, DRAFT, 18),
        ] {
            let Some(size) = size else { continue };
            // Bound even extremely distant drafts to one sheet beyond the
            // clip. A line off the paper must not appear on the paper edge.
            let edge = |i: usize, side: f64| {
                ((size.centre[i] + side * size.span[i]) / self.paper[i]).clamp(-1., 2.) as f32
                    * 100.
            };
            let [x, y] = [edge(0, -0.5), edge(1, -0.5)];
            let mut node = rect(0., 0., 0., 0.);
            node.left = Val::Percent(x);
            node.top = Val::Percent(y);
            node.width = Val::Percent(edge(0, 0.5) - x);
            node.height = Val::Percent(edge(1, 0.5) - y);
            node.border_radius = BorderRadius::ZERO;
            widgets.panel(world, camera, key, node, color.with_alpha(0.09), z);
            widgets.parent(world, key, paper);
            let id = widgets.entity(key).unwrap();
            world
                .entity_mut(id)
                .insert(Outline::new(Val::Px(1.5), Val::Px(1.), color));
            drawing_paper::mark_paper_input(world, id);
        }
    }

    fn guidance(self) -> &'static str {
        if self.views == 0 {
            "No views on this sheet. Go back and add a view or choose another sheet."
        } else if self.applied.is_none() {
            "No simple outline to compare. Inspect this view and its labels in the saved PDF."
        } else if self.invalid {
            "Cannot read this draft. Go back and check the scale and position."
        } else if let Some(pair) = self.order.filter(|_| self.moved.is_some()) {
            pair.hint()
        } else if self.moved.is_some() {
            "The small box marks the caption. Check dimensions before you apply."
        } else if self.slides.iter().any(Option::is_some) {
            "Slide at this scale. The small box marks the caption. Check dimensions."
        } else if self.draft.is_some_and(|v| self.too_large(v)) {
            "Draft is larger than the page. Reduce the scale or use larger paper."
        } else if self.draft.is_some_and(|v| v.outside) {
            "Draft crosses the paper edge. Move it to keep this scale, then check again."
        } else if self.constrained {
            "Alignment holds one direction. Move the parent or try the other axis."
        } else if self.draft.is_some() && self.applied.is_some_and(|v| v.outside) {
            "Draft is inside the page. Check other views and labels before Apply."
        } else if self.applied.is_some_and(|v| self.too_large(v)) {
            "View is larger than the page. Reduce the scale or use larger paper."
        } else if self.applied.is_some_and(|v| v.outside) {
            "The applied view crosses the paper edge. Check scale and position."
        } else if self.overlap.is_some() {
            "Check the lines and labels. Move one view to keep its scale."
        } else if self.linked && self.draft.is_some() {
            "Linked views change together. Check each view before Apply."
        } else if let Some(pair) = self.order {
            pair.hint()
        } else if self.oblique {
            "An angled edge can look short even at 1:1. Check a dimension on the part."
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

const DRAFT: Color = Color::srgb(0.89, 0.42, 0.08);

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    editor: &mut Editor,
    check: Review,
    height: f32,
    side: f32,
) -> Result<(), String> {
    let index = check.index;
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
    let order = check.order.filter(|_| !check.pending);
    if order.is_some() || check.slides.iter().any(Option::is_some) || check.moved.is_some() {
        widgets.button(
            world,
            camera,
            "slide-guide",
            InterfaceControl::button(
                "drawing/editor",
                if order.is_some() {
                    "Help with view order"
                } else {
                    "Help moving a view"
                },
            ),
            Some(""),
            NativeCommand::File(files::FileCommand::ScriptPreview(
                files::TutorPreviewAction::panel_help(if order.is_some() {
                    "drawing_order"
                } else {
                    "drawing_slide"
                }),
            )),
            rect(w - 153., 115., 28., 28.),
            Some(Icon::Book),
            46,
        )?;
    }
    panel::button(
        (world, camera, widgets),
        "paper-back",
        "Back to edits",
        Command::Paper,
        rect(w - 119., 115., 109., 28.),
        false,
    )?;
    if let Some(pair) = order.filter(|p| p.preview) {
        let title = if pair.third {
            "Third angle · Top above Front"
        } else {
            "First angle · Top below Front"
        };
        line(world, widgets, "order-title", 153., 23., title, 13.);
        line(
            world,
            widgets,
            "order-scope",
            181.,
            32.,
            if pair.offer {
                "Preview only. The PDF still uses the old positions."
            } else {
                "Waiting for both views. Cancel to return to the sheet."
            },
            11.,
        );
        for (i, (name, before, after)) in [
            ("Front", pair.front[1], pair.top[1]),
            ("Top", pair.top[1], pair.front[1]),
        ]
        .into_iter()
        .enumerate()
        {
            line(
                world,
                widgets,
                &format!("order-row-{i}"),
                221. + 23. * i as f32,
                21.,
                &format!("{name} · Y {} → {} mm", number(before), number(after)),
                12.,
            );
        }
        line(
            world,
            widgets,
            "order-note",
            272.,
            48.,
            if editor.message.is_empty() {
                "Check both names and each dimension. The scales stay the same."
            } else {
                &editor.message
            },
            11.,
        );
        for (i, (label, cmd)) in [
            ("Cancel swap", Command::SwapPreview),
            ("Apply swap", Command::ApplySwap),
        ]
        .into_iter()
        .enumerate()
        {
            panel::button(
                (world, camera, widgets),
                ["order-cancel", "order-apply"][i],
                label,
                cmd,
                rect(10. + i as f32 * (w - 14.) * 0.5, 329., (w - 26.) / 2., 30.),
                i == 1 && !pair.offer,
            )?;
        }
        return Ok(());
    }
    if order.is_some_and(|p| p.offer) {
        line(
            world,
            widgets,
            "paper-page",
            149.,
            22.,
            &format!("Sheet {} of {}", check.sheet, check.total),
            11.,
        );
        panel::button(
            (world, camera, widgets),
            "order-try",
            "Try swap",
            Command::SwapPreview,
            rect(w - 119., 147., 109., 26.),
            false,
        )?;
    } else {
        line(
            world,
            widgets,
            "paper-page",
            149.,
            22.,
            &format!(
                "Sheet {} of {} · {} mm",
                check.sheet,
                check.total,
                pair(check.paper)
            ),
            11.,
        );
    }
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
    let bars = bottom >= 425.;
    let stride = if roomy {
        49.
    } else if bars {
        34.
    } else {
        19.
    };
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
        ("Part in view", check.model, theme.mute),
        ("PDF now", check.applied.map(|s| s.span), theme.accent),
        ("Draft", check.draft.map(|s| s.span), DRAFT),
    ];
    let largest = check.max_width;
    let mut end = first;
    for (i, (name, span, color)) in rows.into_iter().enumerate() {
        let Some(span) = span else { continue };
        let y = first + i as f32 * stride;
        let text = format!("{name}  ≈ {} mm", pair(span));
        line(
            world,
            widgets,
            &format!("paper-size-{i}"),
            y,
            19.,
            &text,
            12.,
        );
        end = y + stride;
        if !bars {
            continue;
        }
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
    }
    if let Some(applied) = check.applied {
        let scales = if let Some((axis, _, position)) = check.moved {
            format!(
                "Paper {} ≈ {} mm · ×{}",
                ["X", "Y"][axis],
                number(position),
                number(check.draft.unwrap_or(applied).scale)
            )
        } else if check.constrained {
            "Position held by alignment".into()
        } else if let Some(other) = check
            .overlap
            .filter(|_| !check.invalid && !check.draft.unwrap_or(applied).outside)
        {
            format!("Boxes overlap · view {}", other + 1)
        } else if let Some(draft) = check.draft {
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
        let y = (end + 49.).min(bottom - 63.);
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
        if check.moved.is_some() {
            panel::button(
                (world, camera, widgets),
                "paper-restore-slide",
                "Undo slide",
                Command::RestoreSlide,
                rect(10., y + 33., w - 20., 28.),
                false,
            )?;
        } else if check.slides.iter().any(Option::is_some) {
            for (i, label) in ["Slide X", "Slide Y"].into_iter().enumerate() {
                panel::button(
                    (world, camera, widgets),
                    ["paper-x", "paper-y"][i],
                    label,
                    Command::SlideView(i),
                    rect(
                        10. + i as f32 * (w - 14.) * 0.5,
                        y + 33.,
                        (w - 26.) / 2.,
                        28.,
                    ),
                    check.slides[i].is_none(),
                )?;
            }
        } else if !check.pending {
            panel::button(
                (world, camera, widgets),
                "paper-edit",
                "Edit this view",
                Command::EditPaperView,
                rect(
                    10.,
                    y + 33.,
                    if check.can_try_full_size() {
                        w - 121.
                    } else {
                        w - 20.
                    },
                    28.,
                ),
                false,
            )?;
            if check.can_try_full_size() {
                panel::button(
                    (world, camera, widgets),
                    "paper-full",
                    "Try 1:1",
                    Command::TryFullSize,
                    rect(w - 105., y + 33., 95., 28.),
                    false,
                )?;
            }
        }
    }
    Ok(())
}

#[test]
fn slides_and_swapped_boxes_keep_five_mm_clear_of_the_exported_frame_and_title() {
    let sheet = [297., 210.];
    let size = |centre, span| Size {
        centre,
        span,
        scale: 1.,
        outside: false,
    };
    let x = size([0., 60.], [100., 20.]);
    let y = size([70., 0.], [40., 20.]);
    assert_eq!(slide(x, sheet, &[], 0, x.centre).unwrap() - 50., 15.);
    assert_eq!(slide(y, sheet, &[], 1, y.centre).unwrap() - 10., 15.);
    // The title starts at (107, 156). Approach it from the left and above.
    let left = size([105., 180.], [20., 10.]);
    let above = size([200., 160.], [20., 10.]);
    assert_eq!(slide(left, sheet, &[], 0, left.centre).unwrap() + 10., 102.);
    assert_eq!(
        slide(above, sheet, &[], 1, above.centre).unwrap() + 5.,
        151.
    );
    let fits = |x, y| {
        order::Order {
            third: true,
            top: [x, y],
            front: [x, 25.],
            mixed_scale: false,
            free_pair: true,
            preview: false,
            offer: false,
            boxes: [
                Some(size([x, 25.], [40., 20.])),
                Some(size([x, y], [40., 20.])),
            ],
        }
        .fits(sheet)
    };
    assert!(fits(35., 185.));
    assert!(!fits(34., 185.));
    assert!(!fits(35., 186.));
    assert!(fits(200., 141.));
    assert!(!fits(200., 142.));
}
