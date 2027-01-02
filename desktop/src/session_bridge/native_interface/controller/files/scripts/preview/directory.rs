//! Search the same feature Help with Annie off. Choosing a guide only changes
//! the preview. It never activates the tool that owns a book button.
use super::super::super::super::chrome::{self, rect};
use super::super::super::super::{
    annie::WidthPlan,
    assembly::{self, studies},
    browser, measure, workbench,
};
use super::*;
use limo_cad_help::guides;
use std::sync::OnceLock;

const GROUPS: [&str; 7] = [
    "All", "Everyday", "Sketch", "Solid", "Drawings", "Assembly", "CAM",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Open,
    Exit,
    Search,
    Clear,
    Group(&'static str),
    Page(usize),
    Practice(bool),
    Enlarge(bool),
    Guide(&'static str),
    Step(&'static str, usize),
    Workbook(&'static str, usize),
    Stand(usize),
    TryCopy,
    ReviewCopy,
    BackToCopy,
    Project(Projection),
    Shelf(Shelf),
    EditTime(Entity, u64),
    Results,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Projection {
    #[default]
    Here,
    Top,
    Front,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shelf {
    Depth,
    Narrow,
}

#[derive(Default)]
pub(super) struct Directory {
    width_plan: Option<WidthPlan>,
    review_copy: bool,
    shelf: Option<Shelf>,
    projection: Projection,
    pub(super) open: bool,
    practice: bool,
    enlarged: bool,
    query: String,
    group: Option<&'static str>,
    offset: usize,
    scroll: f32,
    hint_from: usize,
    list: Option<List>,
    guide: Option<(&'static str, usize)>,
    pub(super) frame: Option<diagrams::Frame>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Library {
    Examples,
    Finder,
    Workshop,
    Detail(usize),
}

#[derive(Clone, Copy)]
struct List {
    library: Library,
    bounds: [f32; 4],
    rows: usize,
    len: usize,
    start: usize,
}

impl List {
    fn page(self, forward: bool) -> usize {
        if forward && self.start + self.rows < self.len {
            self.start + self.rows
        } else if !forward {
            self.start.saturating_sub(self.rows)
        } else {
            self.start
        }
    }
}

impl super::State {
    pub(in super::super::super) fn practice_opened(
        &mut self,
        guide: &str,
        owner: &DocumentContext,
    ) {
        let d = &mut self.directory;
        if self.open && self.index_open && d.practice && d.guide.is_some_and(|(id, _)| id == guide)
        {
            *d = d.bookmark();
            self.menu_opener = None;
            self.focus_owner = Some(owner.clone());
        }
    }
}

impl Directory {
    // Keep only navigation across the tab change. Live diagrams and focus
    // targets belong to the context where the guide was opened.
    pub(super) fn bookmark(&self) -> Self {
        Self {
            open: self.open,
            guide: self.guide,
            group: self.group,
            query: self.query.clone(),
            offset: self.offset,
            hint_from: self.hint_from,
            projection: self.projection,
            shelf: self.shelf,
            ..Default::default()
        }
    }

    pub(super) fn practice_challenge(&self) -> bool {
        self.guide
            .and_then(|(id, _)| guides::find(id))
            .is_some_and(|guide| guide.practice_challenge)
    }

    pub(super) fn practice(&self) -> Option<&'static str> {
        let (id, _) = self.guide?;
        guides::find(id)?.practice.as_deref()
    }

    pub(super) fn escape(&self) -> Choice {
        if self.enlarged {
            Choice::Enlarge(false)
        } else if self.practice {
            Choice::Practice(false)
        } else if self.guide.is_some() {
            Choice::Results
        } else if self.group.is_some() || !self.query.is_empty() {
            Choice::Clear
        } else {
            Choice::Exit
        }
    }
}

/// Use the same page boundaries as the rendered list. Never take wheel or
/// Page keys from another view, a retired document, or a modal dialog.
pub(super) fn remember_list(
    world: &mut World,
    library: Library,
    bounds: [f32; 4],
    rows: usize,
    start: usize,
    len: usize,
) {
    let d = &mut world.resource_mut::<Files>().script.preview.directory;
    if !d
        .list
        .is_some_and(|old| old.library == library && old.start == start && old.rows == rows)
    {
        d.scroll = 0.;
    }
    d.list = Some(List {
        library,
        bounds,
        rows,
        start,
        len,
    });
}

fn active_list(world: &World) -> Option<List> {
    let p = &world.resource::<Files>().script.preview;
    if !p.index_open {
        return None;
    }
    let library = match p.workbook {
        Some(workshop::View::Contents(_)) => Library::Workshop,
        Some(workshop::View::Sheet(_)) => return None,
        Some(workshop::View::Detail(i, _)) => Library::Detail(i),
        None if p.directory.guide.is_some() => return None,
        None if p.directory.open => Library::Finder,
        None => Library::Examples,
    };
    p.directory.list.filter(|l| l.library == library)
}

fn page(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    list: List,
    forward: bool,
    keyboard: bool,
) {
    let next = list.page(forward);
    if next == list.start {
        return;
    }
    let p = &mut world.resource_mut::<Files>().script.preview;
    match list.library {
        Library::Examples => {
            p.index_page = next / list.rows;
            p.index_focus = None;
        }
        Library::Workshop => p.workbook = Some(workshop::View::Contents(next)),
        Library::Detail(i) => p.workbook = Some(workshop::View::Detail(i, next)),
        Library::Finder => p.directory.offset = next,
    }
    if keyboard {
        p.focus_owner = handle.presented_context();
    }
    handle.request_redraw();
}

pub(super) fn page_key(world: &mut World, handle: &NativeInterfaceHandle, forward: bool) -> bool {
    let Some(list) = active_list(world) else {
        return false;
    };
    page(world, handle, list, forward, true);
    true
}

pub(super) fn scroll(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    event: &NativeHostInput,
) -> bool {
    let WindowEvent::MouseWheel(wheel) = &event.event else {
        return false;
    };
    let Some(list) = active_list(world) else {
        return false;
    };
    let [x, y, w, h] = list.bounds;
    if !event
        .cursor
        .is_some_and(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h)
        || !handle
            .presented_pointer_context()
            .is_some_and(|(owner, empty, _)| empty && event.context.as_ref() == Some(&owner))
    {
        return false;
    }
    let amount = match wheel.unit {
        bevy::input::mouse::MouseScrollUnit::Line => wheel.y * 40.,
        bevy::input::mouse::MouseScrollUnit::Pixel => {
            wheel.y
                / (world
                    .get::<Window>(wheel.window)
                    .map_or(1., |w| w.resolution.scale_factor())
                    * handle.presented_ui_scale())
        }
    };
    let d = &mut world.resource_mut::<Files>().script.preview.directory;
    if amount.is_finite() {
        d.scroll += amount;
        if d.scroll.abs() >= 38. {
            let forward = d.scroll < 0.;
            d.scroll = 0.;
            page(world, handle, list, forward, false);
        }
    }
    true
}

fn first_block(world: &World) -> Option<(String, &'static str)> {
    use crate::session_bridge::native_interface::feature::trial_number;
    use limo_cad_core::OriginPlane;
    let location = browser::locate(world, false, 1)?;
    if location.at < location.total || location.case == "part_failed" {
        return Some((location.history, location.step));
    }
    if location.hidden > 0 {
        return Some((location.bodies, location.step));
    }
    let (plane, shape) = location.block(world)?;
    let (name, sketch_note, solid_note) = match plane {
        OriginPlane::Xy => ("XY", "The outline lies flat. Try Extrude and click inside. Can you see one profile? If so, pull 8 mm for the lift.", "The XY sketch sets the foot. Compare it with 30 × 20 mm. The pull sets Z. Does the top sit 8 mm above the floor?"),
        OriginPlane::Xz => ("XZ", "This sketch stands up. The pull sets depth. For the same lift, draw 30 × 8 here and pull 20 mm. Check which side of the start the preview fills.", "This block starts on XZ. Check the 8 mm rise in the sketch. The pull sets Y. In Top view, does the foot cover the right side of the start line?"),
        OriginPlane::Yz => ("YZ", "This is the side. The pull adds length along X. Sketch 20 × 8 mm here and pull 30. Where would you change the lift?", "The side sketch sets depth and height. Compare it with 20 × 8 mm. Check the 30 mm pull along X separately."),
    };
    let Some(shape) = shape else {
        return Some((format!("This tab · {name} sketch · no solid"), sketch_note));
    };
    let [x, y, z] = shape.size().map(trial_number);
    Some((format!("Part XYZ ≈ {x} × {y} × {z} mm"), solid_note))
}

struct Entry {
    group: &'static str,
    title: &'static str,
    action: Action,
    intent: Vec<String>,
    terms: String,
    detail: String,
}

// Keep partial tool names, but only at a word boundary. "move" must
// never count as the verb in "remove".
fn words(text: &str) -> String {
    text.to_lowercase()
        .replace('&', " and ")
        .replace(['’', '\''], "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn entries() -> &'static [Entry] {
    static DATA: OnceLock<Vec<Entry>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut rows = Vec::new();
        for id in lesson::ALL {
            let title = id.title("en");
            let group = if id.key().starts_with("sketch") || id == lesson::Id::SelectionSketch {
                "Sketch"
            } else {
                "Solid"
            };
            let terms = format!(
                "{} {} {} {} {}",
                group,
                id.key().replace('_', " "),
                title,
                id.summary("en"),
                limo_cad_mcp::lessons::LOCALES
                    .map(|code| id.title(code))
                    .join(" ")
            );
            let page = limo_cad_mcp::lessons::page("en", id);
            rows.push(Entry {
                group,
                title,
                intent: page.keywords.iter().map(|k| words(k)).collect(),
                terms: words(&format!("{terms} {}", page.keywords.join(" "))),
                detail: words(&page.body),
                action: Action::Lesson(id),
            });
        }
        for g in guides::all() {
            let page = g.page();
            let terms = format!(
                "{} {} {} {} {}",
                g.group,
                page.keywords.join(" "),
                g.title,
                g.goal,
                g.steps[1]
            );
            rows.push(Entry {
                group: &g.group,
                title: &g.title,
                intent: page.keywords.iter().map(|k| words(k)).collect(),
                terms: words(&terms),
                detail: words(&page.body),
                action: Action::Directory(Choice::Guide(&g.id)),
            });
        }
        rows.sort_by_key(|row| row.title.to_lowercase());
        rows
    })
}

fn results(directory: &Directory) -> Vec<&'static Entry> {
    let query = words(&directory.query);
    let query = query.as_str();
    let multiple = query.contains(' ');
    let contains = |text: &str, word: &str| {
        text.split_whitespace().any(|part| {
            if multiple && word.len() <= 2 {
                part == word
            } else {
                part.starts_with(word)
            }
        })
    };
    let mut hits = entries()
        .iter()
        .filter(|row| {
            query
                .split_whitespace()
                .all(|word| contains(&row.terms, word) || contains(&row.detail, word))
        })
        .collect::<Vec<_>>();
    if !query.is_empty() {
        hits.sort_by_cached_key(|row| {
            let title = words(row.title);
            let in_summary = query
                .split_whitespace()
                .all(|word| contains(&row.terms, word));
            (
                !(title == query || row.intent.iter().any(|term| term == query)),
                !title.starts_with(query),
                !title.contains(query),
                multiple && !row.terms.contains(query),
                !in_summary,
            )
        });
    } else if directory.group.is_none() {
        // Put common design decisions first. Each entry still appears exactly once.
        hits.sort_by_key(|row| match row.action {
            Action::Directory(Choice::Guide("first_block")) => 0,
            Action::Directory(Choice::Guide("navigate")) => 1,
            Action::Lesson(lesson::Id::Measure) => 2,
            Action::Directory(Choice::Guide("browser")) => 3,
            Action::Lesson(lesson::Id::Sketch) => 4,
            Action::Lesson(lesson::Id::Extrude) => 5,
            Action::Lesson(lesson::Id::Hole) => 6,
            Action::Directory(Choice::Guide("history_edit")) => 6,
            Action::Directory(Choice::Guide("print_fit")) => 7,
            Action::Lesson(lesson::Id::Fillet) => 8,
            Action::Lesson(lesson::Id::Chamfer) => 9,
            Action::Directory(Choice::Guide("assembly_joint")) => 10,
            Action::Directory(Choice::Guide("drawing_baseline_dimension")) => 11,
            Action::Directory(Choice::Guide("cam_pocket2d")) => 12,
            Action::Lesson(lesson::Id::Revolve) => 13,
            _ => 14,
        });
    }
    hits
}

fn insertion(world: &World) -> Option<Result<measure::DepthGuide, &'static str>> {
    let p = &world.resource::<Files>().script.preview;
    let (owner, book) = p.menu_opener.as_ref()?;
    if !matches!(p.directory.guide, Some(("measure_depth", 0..=3))) {
        return None;
    }
    measure::depth_guide(world, owner, *book)
}

fn conflict(world: &World) -> Option<studies::TimeConflict> {
    let p = &world.resource::<Files>().script.preview;
    let (owner, book) = p.menu_opener.as_ref()?;
    if !matches!(p.directory.guide, Some(("assembly_study", 0 | 3))) {
        return None;
    }
    studies::time_conflict(world, owner, *book)
}

// Save just the read-only Finder page, never a control or document handle.
#[derive(Resource)]
struct ReturnPage(Directory);

// The starting dimensions remain a proposal. Only a fresh read of the
// destination tab can supply the other side of this comparison.
#[derive(Resource)]
struct WidthCopy {
    owner: DocumentContext,
    start: WidthPlan,
    stop: f64,
    resume: Option<Directory>,
}

fn copy_for<'a>(world: &'a World, owner: &DocumentContext) -> Option<&'a WidthCopy> {
    let copy = world.get_resource::<WidthCopy>()?;
    crate::session_bridge::native_interface::controller::files::same_trial(
        world,
        &copy.owner,
        owner,
    )
    .then_some(copy)
}

fn try_copy(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    start: WidthPlan,
    mut page: Directory,
) -> Result<Value, String> {
    let receipt = start.source().clone();
    let services = world.resource::<NativeServices>().clone();
    require_idle_model(world)?;
    let files = world.resource::<Files>();
    if files.dialog.is_some() || files.picker.is_some() {
        return Err("Finish the current File dialog first".into());
    }
    let (_, [before, _]) = start
        .forecast(world)
        .ok_or("Reopen the prediction on the finished part.")?;
    if handle.presented_context().as_ref() != Some(&receipt.owner)
        || current(world, &services, &receipt.owner)? != receipt
    {
        return Err("The part changed. Reopen the prediction.".into());
    }
    files.portable_operation.revoke();
    invalidate_clean_sketch(world, &receipt.owner);
    page.guide = Some(("sketch_dimension_role", 0));
    page.review_copy = true;
    open_copy_then(
        world,
        &services,
        receipt,
        CopySource::Current,
        move |world, owner| {
            close_to_origin(world);
            world.insert_resource(WidthCopy {
                owner: owner.clone(),
                start,
                stop: before[1] + 1.,
                resume: Some(page),
            });
        },
    )
}

pub(super) fn choose(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    choice: Choice,
    input: &ControlInput,
) -> Result<Value, String> {
    if choice != Choice::Search && !super::super::super::super::is_activation(input) {
        return Err("Help button requires activation".into());
    }
    if let Choice::Guide(id) | Choice::Step(id, _) = choice {
        if guides::find(id).is_none() {
            return Err("Unknown guide".into());
        }
    }
    if matches!(choice, Choice::Guide(_)) && !world.resource::<Files>().script.preview.index_open {
        open_lesson(world, handle, None, true)?;
    }
    if let (Choice::Search, ControlInput::Key(chord)) = (choice, input) {
        if ["PageUp", "PageDown"]
            .into_iter()
            .any(|key| *chord == limo_cad_interface::KeyChord::plain(key))
            && page_key(world, handle, chord.key == "PageDown")
        {
            return Ok(json!({"help_open":true}));
        }
        return Err("Use Page Up or Page Down in the open finder".into());
    }
    let resume = matches!(choice, Choice::Open)
        && handle
            .presented_context()
            .as_ref()
            .and_then(|owner| copy_for(world, owner))
            .is_some_and(|trial| trial.resume.is_some());
    let width_plan = if resume
        || matches!(
            choice,
            Choice::Guide("sketch_dimension_role") | Choice::ReviewCopy
        ) {
        WidthPlan::read(world)
    } else {
        None
    };
    let preview = &mut world.resource_mut::<Files>().script.preview;
    if !preview.open || !preview.index_open || preview.workbook.is_some() {
        return Err("Open Help first".into());
    }
    let d = &mut preview.directory;
    if !d.open && !matches!(choice, Choice::Open | Choice::Guide(_)) {
        return Err("Open the tool finder first".into());
    }
    d.scroll = 0.;
    match choice {
        Choice::Open => {
            d.open = true;
            preview.focus_owner = handle.presented_context();
            if resume && width_plan.is_some() {
                let mut trial = world.resource_mut::<WidthCopy>();
                if let Some(mut page) = trial.resume.take() {
                    page.width_plan = width_plan;
                    world.resource_mut::<Files>().script.preview.directory = page;
                }
            } else if let Some(page) = world.remove_resource::<ReturnPage>() {
                let preview = &mut world.resource_mut::<Files>().script.preview;
                preview.directory = page.0;
            }
            handle.request_redraw();
            return Ok(json!({"help_open":true}));
        }
        Choice::Exit => *d = Directory::default(),
        Choice::Search => {
            let ControlInput::SetValue(text) = input else {
                return Err("Enter a tool or task".into());
            };
            d.query.clone_from(text);
            d.offset = 0;
        }
        Choice::Clear => {
            *d = Directory {
                open: true,
                ..Default::default()
            }
        }
        Choice::Group(name) => {
            d.group = (name != "All").then_some(name);
            d.offset = 0;
        }
        Choice::Page(offset) => d.offset = offset,
        Choice::Project(projection) => {
            if !matches!(d.guide, Some(("navigate", 0 | 2))) {
                return Err("Open the view comparison first".into());
            }
            d.projection = projection;
        }
        Choice::Shelf(job) => {
            if !matches!(d.guide, Some(("sketch_try_size", 0 | 5))) {
                return Err("Open the sketch trial first".into());
            }
            d.shelf = Some(job);
            d.guide = Some(("sketch_try_size", 4));
        }
        Choice::Practice(open) => {
            if d.guide
                .is_none_or(|(id, _)| super::super::super::practice::for_guide(id).is_empty())
            {
                return Err("Open a guide with a practice model first".into());
            }
            d.practice = open;
        }
        Choice::Enlarge(open) => {
            if d.guide.is_none() || d.practice {
                return Err("Open an illustrated step first".into());
            }
            d.enlarged = open;
        }
        Choice::Guide(id) => {
            d.practice = false;
            d.enlarged = false;
            d.width_plan = width_plan;
            d.review_copy = false;
            d.shelf = None;
            d.projection = Projection::Here;
            if !d.open {
                d.group = guides::find(id).map(|g| g.group.as_str());
            }
            d.open = true;
            d.guide = Some((id, 0));
        }
        Choice::Step(id, step) => {
            if step > 5 || d.guide.map(|g| g.0) != Some(id) {
                return Err("The open guide changed".into());
            }
            if step == 3 {
                d.hint_from = d.guide.map_or(0, |(_, n)| n);
            }
            if step < 4 {
                d.shelf = None;
            }
            d.guide = Some((id, step));
        }
        Choice::TryCopy => {
            if d.guide != Some(("sketch_dimension_role", 2)) {
                return Err("Return to the width prediction first.".into());
            }
            let plan = d.width_plan.clone().ok_or("Reopen the width prediction.")?;
            let page = d.bookmark();
            return try_copy(world, handle, plan, page);
        }
        Choice::BackToCopy => {
            if !d.review_copy || d.guide != Some(("sketch_dimension_role", 0)) {
                return Err("Reopen the trial comparison first.".into());
            }
            let mut page = d.bookmark();
            page.review_copy = true;
            let owner = handle
                .presented_context()
                .ok_or("Return to the trial tab.")?;
            copy_for(world, &owner).ok_or("Return to the trial tab.")?;
            world.resource_mut::<WidthCopy>().resume = Some(page);
            return super::command(world, handle, Action::Close, input);
        }
        Choice::ReviewCopy => {
            if d.guide != Some(("sketch_dimension_role", 0)) {
                return Err("Return to the width question first.".into());
            }
            d.width_plan = Some(width_plan.ok_or("Finish the sketch and reopen the guide.")?);
            d.review_copy = true;
        }
        Choice::Stand(step) => {
            if !matches!(step, 4 | 5) || d.guide != Some(("measure_planes", step)) {
                return Err("Return to the two-face challenge first".into());
            }
            let page = ReturnPage(d.bookmark());
            let owner = handle
                .presented_context()
                .ok_or("Return to the current tab")?;
            return workshop::open_stand(world, &owner, move |world| {
                close_to_origin(world);
                world.insert_resource(page);
            });
        }
        Choice::Workbook(id, step) => {
            if d.guide != Some((id, step)) {
                return Err("Return to the same guide step first".into());
            }
            let key = d.practice().ok_or("No practice sheet on this guide")?;
            let result = workshop::choose(world, handle, workshop::Choice::Practice(key));
            handle.request_redraw();
            return result;
        }
        Choice::EditTime(field, revision) => {
            if d.guide != Some(("assembly_study", 3)) {
                return Err("Reopen the Motion study hint".into());
            }
            let owner = preview
                .menu_opener
                .as_ref()
                .ok_or("Open Help from Motion")?
                .0
                .clone();
            let live = conflict(world).is_some_and(|pair| {
                pair.revision == revision && pair.rows.iter().any(|(_, e)| *e == Some(field))
            });
            if !live
                || !handle.presented_focus_matches(&owner, None)
                || handle
                    .resolve_retained(limo_cad_interface::ControlKey(field.to_bits()))
                    .is_err()
            {
                return Err("The draft changed. Reopen Motion study Help.".into());
            }
            close_to_origin(world);
            interface_shell::fields::request_focus(world, field, &owner);
            handle.request_redraw();
            return Ok(json!({"help_open":false,"changed":false}));
        }
        Choice::Results => {
            d.width_plan = None;
            d.review_copy = false;
            d.enlarged = false;
            d.practice = false;
            d.guide = None;
            d.frame = None;
        }
    }
    if choice != Choice::Search {
        preview.focus_owner = handle.presented_context();
    }
    handle.request_redraw();
    Ok(json!({"help_open":true}))
}

fn button(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    label: &str,
    choice: Choice,
    bounds: Node,
) -> Result<Entity, String> {
    let language = lesson::language(world);
    let display = guides::label(language, label);
    let name = if matches!(choice, Choice::Practice(true)) {
        guides::label(language, "Open a practice copy")
    } else {
        display
    };
    let mut control = InterfaceControl::button("document/scripts", name);
    if let Choice::Group(group) = choice {
        control.selected = Some(
            world
                .resource::<Files>()
                .script
                .preview
                .directory
                .group
                .unwrap_or("All")
                == group,
        );
    }
    if let Choice::Project(p) = choice {
        control.selected = Some(
            world
                .resource::<Files>()
                .script
                .preview
                .directory
                .projection
                == p,
        );
    }
    let primary = matches!(choice, Choice::TryCopy | Choice::BackToCopy)
        || matches!(choice, Choice::Shelf(_)) && label != "Test a shelf"
        || matches!(choice, Choice::Step(..))
            && matches!(
                label,
                "Show me"
                    | "Check result"
                    | "See example"
                    | "Try a change"
                    | "Compare"
                    | "Replay"
                    | "Resume"
            );
    let bounds = if matches!(choice, Choice::Exit) {
        bounds
    } else {
        card::action(bounds)
    };
    let entity = widgets.button(
        world,
        camera,
        &format!("tool-help-{choice:?}-{label}"),
        control,
        Some(display),
        NativeCommand::File(FileCommand::ScriptPreview(Action::Directory(choice))),
        bounds,
        (choice == Choice::Exit).then_some(interface_shell::ribbon::Icon::ArrowLeft),
        61,
    )?;
    if primary {
        interface_shell::primary_button(world, entity);
    }
    Ok(entity)
}

// Project equal reference lengths into the plane normal to the actual
// camera. These are dimensions on a flat drawing, independent of zoom
// and perspective. No change to the active view or selection.
#[derive(Clone, Copy)]
enum Rulers {
    Axes([f32; 3]),
    Measured(measure::DrawingSpan),
}

fn rulers(world: &World, projection: Projection) -> Option<Rulers> {
    workbench::dial(world)?;
    let (_, eye, _, _) = native_viewport::interface_view(world);
    let normal = match projection {
        Projection::Here => {
            (Vec3::from_array(eye.position) - Vec3::from_array(eye.target)).try_normalize()?
        }
        Projection::Top => Vec3::Z,
        Projection::Front => Vec3::NEG_Y,
    };
    Some(if let Some(hit) = measure::drawing_span(world, normal) {
        Rulers::Measured(hit)
    } else {
        Rulers::Axes([Vec3::X, Vec3::Y, Vec3::Z].map(|axis| normal.cross(axis).length().min(1.)))
    })
}

fn draw_measurement(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    [x, y, width, height]: [f32; 4],
    span: measure::DrawingSpan,
) {
    let theme = native_viewport::ui::theme(world);
    let labels = if span.rim {
        ["Diameter", "Narrow"]
    } else {
        ["Minimum", "On page"]
    };
    let start = x + 70.;
    let bar = (width - 168.).max(12.);
    for (i, length) in span.lengths().into_iter().enumerate() {
        let mid = y + height * (0.25 + 0.5 * i as f32);
        let fraction = if i == 0 { 1. } else { span.fraction as f32 };
        widgets.text(
            world,
            camera,
            &format!("project-what-{i}"),
            rect(x, mid - 9., 68., 19.),
            labels[i],
            12.,
            61,
        );
        widgets.panel(
            world,
            camera,
            &format!("project-line-{i}"),
            rect(start, mid - 2., bar, 4.),
            theme.edge,
            61,
        );
        if fraction > 0. {
            widgets.panel(
                world,
                camera,
                &format!("project-length-{i}"),
                rect(start, mid - 4., bar * fraction, 8.),
                if i == 0 { theme.ink } else { theme.accent },
                62,
            );
        }
        widgets.text(
            world,
            camera,
            &format!("project-size-{i}"),
            rect(start + bar + 8., mid - 9., 90., 19.),
            &length,
            12.,
            61,
        );
    }
}

fn draw_rulers(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    [x, y, width, height]: [f32; 4],
    spans: [f32; 3],
) {
    let theme = native_viewport::ui::theme(world);
    let bar = width - 107.;
    let start = x + 24.;
    for (i, (axis, fraction)) in ["X", "Y", "Z"].into_iter().zip(spans).enumerate() {
        let mid = y + height * (i as f32 + 0.5) / 3.;
        widgets.text(
            world,
            camera,
            &format!("dial-axis-{axis}"),
            rect(x, mid - 9., 20., 18.),
            axis,
            12.,
            61,
        );
        widgets.panel(
            world,
            camera,
            &format!("dial-base-{axis}"),
            rect(start, mid - 2., bar, 4.),
            theme.edge,
            61,
        );
        if fraction > 0. {
            widgets.panel(
                world,
                camera,
                &format!("dial-span-{axis}"),
                rect(start, mid - 4., bar * fraction, 8.),
                theme.accent,
                62,
            );
        }
        let label = format!("{:.2} mm", 10. * fraction);
        widgets.text(
            world,
            camera,
            &format!("dial-length-{axis}"),
            rect(start + bar + 9., mid - 9., 74., 18.),
            &label,
            12.,
            61,
        );
    }
}

fn layer(art: &str, stage: usize) -> usize {
    // Keep the answer hidden in both sizes, including when a hint is open.
    if (art == "measure_gap_rule" && stage < 4) || (art == "trial_height" && stage != 5) {
        stage.min(1)
    } else {
        stage
    }
}

fn illustration(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    g: &'static guides::Guide,
    stage: usize,
    bounds: Node,
) -> Result<&'static str, String> {
    let (image, caption) = diagrams::frame(world, &g.art, layer(&g.art, stage))?;
    let caption = guides::label(lesson::language(world), caption);
    widgets.illustration(world, camera, "task-diagram", bounds, image);
    if let Some(entity) = widgets.entity("task-diagram") {
        use bevy::a11y::AccessibilityNode;
        let mut node = accesskit::Node::new(accesskit::Role::Image);
        node.set_label(format!("{} · {caption}", g.title));
        if world
            .get::<AccessibilityNode>(entity)
            .is_none_or(|old| old.0 != node)
        {
            world.entity_mut(entity).insert(AccessibilityNode(node));
        }
    }
    Ok(caption)
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    width: f32,
    height: f32,
    theme: ViewportUiTheme,
) -> Result<(), String> {
    let language = lesson::language(world);
    let t = |label| guides::label(language, label);
    let mut card = card::Card::library(width, height);
    let d = &world.resource::<Files>().script.preview.directory;
    if matches!(d.guide, Some(("navigate", _))) && !d.enlarged {
        card.beside_dial(workbench::dial(world).map_or(width, |dial| dial.x as f32));
    } else if measure::help_on_left(world, width, card.width) {
        card.x = 16.;
    }
    let nav = card::navigation_height(world);
    let (x, y, w) = (card.x + 16., card.y + nav + 48., card.width - 32.);
    let space = (height - y - 12.).max(220.);
    if let Some((id, step)) = d.guide {
        let g = guides::localized(id, language).ok_or("Unknown Help guide")?;
        if d.enlarged {
            let stage = if step == 3 { d.hint_from } else { step };
            let image_w = (width - 64.).min(960.).min((space - 120.) * 2.5).max(w);
            let image_h = image_w / 2.5;
            card.width = image_w + 32.;
            card.x = (width - card.width) * 0.5;
            let left = card.x + 16.;
            let bottom = y + image_h;
            card.paint(
                world,
                camera,
                widgets,
                "task",
                bottom - card.y + 108.,
                &g.title,
                theme,
            )?;
            let caption = illustration(
                world,
                widgets,
                camera,
                g,
                stage,
                rect(left, y, image_w, image_h),
            )?;
            widgets.text(
                world,
                camera,
                "detail-caption",
                rect(left, bottom + 8., image_w, 48.),
                caption,
                15.,
                61,
            );
            let back = button(
                world,
                widgets,
                camera,
                "Back to guide",
                Choice::Enlarge(false),
                rect(left, bottom + 58., image_w, 34.),
            )?;
            feature::describe(world, back, &format!("{}. {caption}", g.title));
            feature::focus_control(world, back);
            return Ok(());
        }
        let samples = super::super::super::practice::for_guide(id);
        if d.practice {
            let list_y = y + 60.;
            let bottom = list_y + samples.len() as f32 * 40.;
            card.paint(
                world,
                camera,
                widgets,
                "task",
                bottom - card.y + 48.,
                t("Open a practice copy"),
                theme,
            )?;
            widgets.text(world, camera, "practice-intro", rect(x,y,w,56.),
                t("Choose a model for a new, unsaved tab. Your original stays open. Switch tabs to return."), 14., 61);
            for (i, sample) in samples.iter().enumerate() {
                let label = format!("{} · {}", t("Open copy"), sample.name);
                widgets.button(
                    world,
                    camera,
                    &format!("practice-{i}"),
                    InterfaceControl::button("document/scripts", &label),
                    Some(&label),
                    NativeCommand::File(FileCommand::OpenPractice(id, sample.name)),
                    card::action(rect(x, list_y + i as f32 * 40., w, 34.)),
                    None,
                    61,
                )?;
            }
            let back = button(
                world,
                widgets,
                camera,
                "Back to guide",
                Choice::Practice(false),
                rect(x, bottom, w, 32.),
            )?;
            feature::describe(
                world,
                back,
                &format!("{}. {}", g.title, t("Open a practice copy")),
            );
            feature::focus_control(world, back);
            return Ok(());
        }
        let block = block_guide::Guide::read(world, id, step, d.hint_from);
        let first = if id == "first_block" && step == 0 && block.is_none() {
            first_block(world)
        } else {
            None
        };
        let conflict = conflict(world);
        let forecast = d
            .width_plan
            .as_ref()
            .filter(|_| {
                id == "sketch_dimension_role" && (step < 3 || (step == 3 && d.hint_from < 3))
            })
            .and_then(|plan| plan.forecast(world))
            .and_then(|(rule, spans)| size_guide::forecast(rule, spans, step));
        let trial = d.width_plan.as_ref().and_then(|plan| {
            let copy = copy_for(world, &plan.source().owner)?;
            if id != "sketch_dimension_role" || step != 0 || !plan.current(world) {
                return None;
            }
            let (reason, sizes) = plan.check_copy(&copy.start);
            size_guide::checked_copy(reason, sizes, copy.stop)
        });
        let can_review = trial.is_some();
        let reviewing = d.review_copy && can_review;
        let can_try = step == 2 && forecast.is_some();
        let sketch = if reviewing {
            trial
        } else {
            forecast.or_else(|| size_guide::read(world, id, step))
        };
        let shelf = d
            .shelf
            .and_then(|job| size_guide::check(world, id, step, job));
        let save = world
            .resource::<Files>()
            .save_status
            .as_ref()
            .filter(|_| matches!(id, "files_new" | "files_save" | "files_close") && step < 3);
        let context = save.map(|tab| {
            let file = tab.file.as_deref().unwrap_or_else(|| t("No file yet"));
            let mut name = file.chars();
            let mut short: String = name.by_ref().take(24).collect();
            if name.next().is_some() {
                let tail: String = file
                    .chars()
                    .rev()
                    .take(10)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                short = format!("{}…{tail}", file.chars().take(12).collect::<String>());
            }
            let status = t(if tab.dirty {
                "Unsaved changes"
            } else {
                "No pending edits"
            });
            let heading = t("Tab {number} of {total}")
                .replace("{number}", &tab.number.to_string())
                .replace("{total}", &tab.total.to_string());
            (
                format!("{heading}   ·   {status}"),
                short,
                format!("{}   {}", t("Other tabs with changes"), tab.other_dirty),
                tab.advice(id, step),
            )
        });
        let location = if matches!(id, "browser" | "history") && step < 3 {
            browser::locate(world, id == "browser", step)
        } else {
            None
        };
        let faces = if id == "measure_planes" && step < 3 {
            world
                .resource::<Files>()
                .script
                .preview
                .menu_opener
                .as_ref()
                .and_then(|(owner, book)| measure::plane_guide(world, owner, *book))
        } else {
            None
        };
        let job_kind = d.shelf;
        let projection = d.projection;
        let projected = if id == "navigate" && matches!(step, 0 | 2) {
            rulers(world, projection)
        } else {
            None
        };
        let measured = match projected {
            Some(Rulers::Measured(span)) => Some(span),
            _ => None,
        };
        let planes = faces.and_then(Result::ok);
        let retry = faces.and_then(Result::err);
        let rim = if id == "measure_wall" && step < 3 {
            world
                .resource::<Files>()
                .script
                .preview
                .menu_opener
                .as_ref()
                .and_then(|(owner, book)| measure::rim_guide(world, owner, *book))
        } else {
            None
        };
        let back = d.hint_from;

        let coupon = if id == "print_limit_coupon" {
            world
                .resource::<Files>()
                .script
                .preview
                .menu_opener
                .as_ref()
                .and_then(|(owner, book)| measure::coupon_guide(world, owner, *book))
                .map(|range| coupon_guide::Guide::new(range, step, back))
        } else {
            None
        };
        let entry = if step == 3 && back >= 4 {
            None
        } else {
            insertion(world)
        };
        let section = entry.as_ref().and_then(|r| r.as_ref().ok());
        let prompt = entry.as_ref().and_then(|r| r.as_ref().err());
        let compact = space < 380.;
        let compare = step == 5 || (step == 3 && matches!(back, 4 | 5));
        let question_h = if shelf.is_some() && compact {
            0.
        } else if compare {
            if w < 340. {
                68.
            } else {
                52.
            }
        } else if compact {
            0.
        } else if location.is_some() {
            36.
        } else {
            // A three-line question at 13 px must clear the drawing.
            54.
        };
        let available = space - question_h - if compact { 224. } else { 242. };
        let img_h = if coupon.is_some() || block.is_some() {
            available.clamp(69., 86.)
        } else if location.is_some()
            || projected.is_some()
            || context.is_some()
            || sketch.is_some()
            || shelf.is_some()
        {
            available.clamp(60., 72.)
        } else if section.is_some() {
            available.clamp(53., 90.)
        } else if retry.is_some() {
            available.clamp(70., 86.)
        } else if conflict.is_some() || rim.is_some() || planes.is_some() {
            available.clamp(52., 90.)
        } else {
            available.clamp(36., w * 0.4)
        };
        let img_w = img_h * 2.5;
        let top = y + question_h;
        let below = top + img_h;
        let foot = below + if compact { 138. } else { 158. };
        card.paint(
            world,
            camera,
            widgets,
            "task",
            foot - card.y + 80.,
            &g.title,
            theme,
        )?;
        if question_h > 0. {
            widgets.text(
                world,
                camera,
                "task-aim",
                rect(x, y, w, question_h - 2.),
                guides::label(language, if let Some(view) = &block {
                    view.question
                } else if let Some(study) = &coupon {
                    study.question
                } else if let Some(job) = &shelf {
                    &job.question
                } else if let Some(trial) = &sketch {
                    trial.question
                } else if let Some(found) = &location {
                    found.aim
                } else if let Some(span)=measured {
                    if span.rim{"Could this circular rim look like a line? Which view would you use to mark the diameter?"}
                    else{"How much of the shortest line can you see from here? Would you order a spacer by the length on the page?"}
                } else if entry.is_some() {
                    "What limits travel here? Check the width and the path separately."
                } else if id=="measure_planes" && step==4 {
                    "A rigid cover must rest level on two pads. Which dimension sets the step underneath?"
                } else if retry.is_some() {
                    "Are you checking a gap, an angle or the height of one part?"
                } else if planes.is_some() {
                    "Can the shortest line meet both of your faces at a right angle?"
                } else if rim.is_some() {
                    "Widen the hole by 1 mm. Keep both centers and the outside fixed."
                } else if conflict.is_some() {
                    "Can this driver follow both instructions at the same instant?"
                } else if compare {
                    &g.change
                } else {
                    &g.goal
                }),
                13.,
                61,
            );
        }
        let current;
        let mut has_diagram = false;
        let caption = if let Some(view) = &block {
            view.draw(world, widgets, camera, [x, top, w, img_h]);
            view.caption.as_str()
        } else if let Some(study) = &coupon {
            study.draw(world, widgets, camera, [x, top, w, img_h]);
            study.caption.as_str()
        } else if let Some(job) = &shelf {
            job.draw(world, widgets, camera, [x, top, w, img_h]);
            job.caption.as_str()
        } else if let Some(trial) = &sketch {
            trial.draw(world, widgets, camera, [x, top, w, img_h]);
            trial.caption.as_str()
        } else if let Some((heading, file, others, _)) = &context {
            let center = top + img_h * 0.5;
            widgets.panel(
                world,
                camera,
                "save-state",
                rect(x, center - 25., 3., 50.),
                theme.accent,
                61,
            );
            widgets.text(
                world,
                camera,
                "save-active",
                rect(x + 12., center - 23., w - 12., 20.),
                heading,
                13.,
                61,
            );
            widgets.text(
                world,
                camera,
                "save-file",
                rect(x + 12., center + 1., w - 12., 21.),
                file,
                13.,
                61,
            );
            others.as_str()
        } else if let Some(found) = &location {
            let center = top + img_h * 0.5;
            widgets.text(
                world,
                camera,
                "where-bodies",
                rect(x, center - 28., w, 21.),
                &found.bodies,
                13.,
                61,
            );
            widgets.text(
                world,
                camera,
                "where-history",
                rect(x, center - 6., w, 21.),
                &found.history,
                13.,
                61,
            );
            if let Some(fraction) = found.position {
                widgets.panel(
                    world,
                    camera,
                    "history-range",
                    rect(x, center + 21., w, 4.),
                    theme.edge,
                    61,
                );
                let pos = (w - 4.) * fraction;
                if pos > 0. {
                    widgets.panel(
                        world,
                        camera,
                        "history-done",
                        rect(x, center + 21., pos, 4.),
                        theme.ink,
                        62,
                    );
                }
                widgets.panel(
                    world,
                    camera,
                    "history-marker",
                    rect(x + pos, center + 16., 4., 14.),
                    theme.accent,
                    63,
                );
            }
            t("Current design   ·   Marker position")
        } else if let Some(hit) = measured {
            draw_measurement(world, camera, widgets, [x, top, w, img_h], hit);
            match projection {
                Projection::Here => "My view · parallel projection of your pick",
                Projection::Top => "Top · looking along Z",
                Projection::Front => "Front · looking along Y",
            }
        } else if let Some(Rulers::Axes(spans)) = projected {
            draw_rulers(world, camera, widgets, [x, top, w, img_h], spans);
            match projection {
                Projection::Here => "Your view   ·   Three 10 mm lines projected flat",
                Projection::Top => "Top preview   ·   Three 10 mm lines projected flat",
                Projection::Front => "Front preview   ·   Three 10 mm lines projected flat",
            }
        } else if let Some(problem) = prompt {
            widgets.text(
                world,
                camera,
                "measure-entry-tip",
                rect(x, top + 8., w, img_h - 8.),
                problem,
                14.,
                61,
            );
            "Depth   ·   Waiting for a valid measurement"
        } else if let Some(depth) = section {
            depth.draw(world, camera, widgets, [x, top, w, img_h], 61);
            current = depth.label();
            current.as_str()
        } else if let Some(issue) = retry {
            widgets.text(
                world,
                camera,
                "measure-face-retry",
                rect(x, top + 6., w, img_h - 6.),
                &issue.finding(),
                13.,
                61,
            );
            "Your two picks   ·   Why History is unavailable"
        } else if let Some(pair) = planes {
            let max = pair.minimum.max(pair.spacing);
            for (i, (label, value, color)) in [
                ("Spacing", pair.spacing, theme.accent),
                ("Minimum", pair.minimum, theme.ink),
            ]
            .into_iter()
            .enumerate()
            {
                let mid = top + img_h * (0.25 + 0.5 * i as f32);
                let full = w * 0.43;
                let span = if max > 0. {
                    full * (value / max) as f32
                } else {
                    0.
                };
                widgets.panel(
                    world,
                    camera,
                    &format!("plane-track-{i}"),
                    rect(x, mid - 4., full, 8.),
                    theme.edge,
                    61,
                );
                if span > 0. {
                    widgets.panel(
                        world,
                        camera,
                        &format!("plane-bar-{i}"),
                        rect(x, mid - 4., span, 8.),
                        color,
                        62,
                    );
                }
                let text = format!(
                    "{label}   {} mm",
                    super::super::super::super::annie_tutor::mm(value)
                );
                widgets.text(
                    world,
                    camera,
                    &format!("plane-value-{i}"),
                    rect(x + full + 12., mid - 9., w - full - 12., 20.),
                    &text,
                    12.,
                    61,
                );
            }
            "Your picks   ·   Parallel planes and actual faces"
        } else if let Some((r, near_left)) = rim {
            let px = w / (2. * r.outer) as f32;
            let [a, b] = if near_left {
                [r.minimum(), r.opposite()]
            } else {
                [r.opposite(), r.minimum()]
            };
            let (a, b) = (a as f32 * px, b as f32 * px);
            let loss = if step == 2 { 0.5 * px } else { 0. };
            let left = (a - loss).max(0.);
            let right = (b - loss).max(0.);
            let mid = top + img_h * 0.5;
            for (i, (left, length, color)) in [
                (x, w, theme.edge),
                (x, left, theme.accent),
                (x + w - right, right, theme.accent),
            ]
            .into_iter()
            .enumerate()
            {
                widgets.panel(
                    world,
                    camera,
                    &format!("rim-part-{i}"),
                    rect(left, mid - 10., length, 20.),
                    color,
                    61,
                );
            }
            for (i, at) in [x + w * 0.5, x + a + r.inner as f32 * px]
                .into_iter()
                .enumerate()
            {
                widgets.panel(
                    world,
                    camera,
                    &format!("rim-mid-{i}"),
                    rect(at - 1., if i == 0 { mid - 23. } else { mid + 10. }, 2., 13.),
                    theme.ink,
                    61,
                );
            }
            "Disk center above   ·   Hole center below"
        } else if let Some(pair) = &conflict {
            for (i, (row, _)) in pair.rows.iter().enumerate() {
                let line = top + i as f32 * img_h * 0.5;
                let time = format!("{} s", pair.seconds);
                let time = if time.len() > 14 { "Same time" } else { &time };
                let key = format!("Key {row}");
                for (j, (at, width, text)) in [
                    (0., 0.23, key.as_str()),
                    (0.23, 0.37, time),
                    (0.6, 0.4, pair.positions[i].as_str()),
                ]
                .into_iter()
                .enumerate()
                {
                    widgets.colored_text(
                        world,
                        camera,
                        &format!("draft-{i}-{j}"),
                        rect(x + w * at, line + img_h * 0.25 - 9., w * width, 20.),
                        text,
                        if w < 340. { 11. } else { 13. },
                        61,
                        theme.ink,
                    );
                }
                widgets.panel(
                    world,
                    camera,
                    &format!("draft-line-{i}"),
                    rect(x, line + img_h * 0.5 - 1., w, 1.),
                    theme.edge,
                    61,
                );
            }
            "Current draft   ·   Time and position"
        } else {
            let stage = if step == 3 { back } else { step };
            has_diagram = true;
            let caption = illustration(
                world,
                widgets,
                camera,
                g,
                stage,
                rect(x + (w - img_w) * 0.5, top, img_w, img_h),
            )?;
            if g.art == "measure_gap_rule" && stage < 4 {
                match stage {
                    0 => "Gap limits    0.20 to 0.40 mm",
                    _ => "Top    6 mm     ·     Below    6.10 mm",
                }
            } else {
                caption
            }
        };
        let caption = guides::label(
            language,
            first.as_ref().map_or(caption, |(line, _)| line.as_str()),
        );
        widgets.colored_text(
            world,
            camera,
            "task-caption",
            rect(x, below + 6., w, 28.),
            caption,
            12.,
            61,
            theme.mute,
        );
        let stage = if step == 3 { back } else { step };
        if location.is_none() {
            let segment = (w - 12.) / 3.;
            for i in 0..3 {
                widgets.panel(
                    world,
                    camera,
                    &format!("task-progress-{i}"),
                    rect(x + i as f32 * (segment + 6.), below + 32., segment, 3.),
                    if i <= stage { theme.accent } else { theme.edge },
                    61,
                );
            }
        }
        let label = if reviewing {
            "Check the copy"
        } else if shelf.is_some() {
            if step == 4 {
                "Choose a depth"
            } else {
                "Check both directions"
            }
        } else if sketch.is_some() {
            [
                if id == "sketch_dimension_role" {
                    "1 / 3    Current rule"
                } else {
                    "1 / 3    Your trial"
                },
                "2 / 3    Test the rule",
                "3 / 3    Check your design",
                "Find the driving size",
            ][step]
        } else if projected.is_some() {
            let col = (w - 58.) / 3.;
            for (i, (name, p)) in [
                ("My view", Projection::Here),
                ("Try Top", Projection::Top),
                ("Try Front", Projection::Front),
            ]
            .into_iter()
            .enumerate()
            {
                let e = button(
                    world,
                    widgets,
                    camera,
                    name,
                    Choice::Project(p),
                    rect(x + 54. + col * i as f32, below + 39., col - 4., 26.),
                )?;
                interface_shell::caption_size(world, e, 12.);
            }
            if step == 0 {
                "1 / 3"
            } else {
                "3 / 3"
            }
        } else if location.is_some() {
            ["What changed?", "Try it on a copy", "Check the result"][step]
        } else {
            [
                if rim.is_some() {
                    "1 / 3    Across this face"
                } else if section.is_some() {
                    "1 / 3    Follow the pin"
                } else {
                    "1 / 3    Before you start"
                },
                if rim.is_some() {
                    "2 / 3    Try a wider hole"
                } else if section.is_some() {
                    "2 / 3    Compare the lengths"
                } else {
                    "2 / 3    What to do"
                },
                "3 / 3    Check the result",
                "If you get stuck",
                "Try a change",
                "Compare your reasoning",
            ][step]
        };
        let local = conflict.as_ref().map(|pair| {
            let [a, b] = pair.rows.map(|(n, _)| n);
            if step == 0 {
                format!("Keys {a} and {b} share a time in your draft. Choose Stuck? to compare them. Fix the times, then Apply study.")
            } else {
                format!("Driver {} needs one key at this time. For a pause, repeat a position at two times. For a turn, decide when to head back.", pair.driver)
            }
        });
        let local = if matches!(id, "assembly_workspace" | "assembly_move") && step == 0 {
            assembly::placement_reading(world)
                .map(|r| r.guidance())
                .or(local)
        } else {
            local
        };
        let local = planes
            .map(|pair| pair.guidance(step))
            .or_else(|| retry.map(|issue| issue.guidance(step).to_owned()))
            .or_else(|| rim.map(|(r, _)| r.guidance(step)))
            .or_else(||measured.map(|m|match (m.rim,step,m.fraction) {
                (true,0,_)=>"Narrow shows the short way across the projected rim. Try Top and Front. Which gives the full diameter? My view uses the camera direction.",
                (false,0,_)=>"On page follows one shortest line from Measure. Try Top and Front. The model and your picks stay put. Which view hides more?",
                (true,_,n) if n<1e-6=>"The rim is edge on. Its narrow span vanishes. Close Help and try Face on in Measure before sizing the opening.",
                (true,_,n) if n>0.999999=>"The rim faces you. Compare the diameter in Measure. Turn the part and try again. Does the same pin still fit?",
                (true,_,_)=>"The rim projects as an oval. Its narrow span would give the wrong drill size. Close Help and try Face on in Measure.",
                (false,_,n) if n<1e-6=>"The two ends line up in this view. Their marks can coincide even when the parts are apart. Check Minimum before changing the part.",
                (false,_,n) if n>0.999999=>"This line lies across the view. Its full length survives. Try a different angle. Measure still has the original minimum.",
                _=>"Some of the line runs toward you. Its flat drawing is shorter. For two round edges, check centre spacing separately."
            }.to_owned()))
            .or(local);
        let local=match (section,prompt) {
            (Some(check),_)=>Some(check.guidance(step)),
            (_,Some(_))=>Some("In Depth, enter a positive distance in mm. Predict where the pin will stop before you choose Try.".into()),
            _=>local,
        };
        let local = sketch
            .as_ref()
            .map(|trial| trial.instruction.clone())
            .or_else(|| shelf.as_ref().map(|job| job.instruction.clone()))
            .or(local);
        let local = context
            .as_ref()
            .and_then(|(_, _, _, note)| (!note.is_empty()).then(|| (*note).to_owned()))
            .or(local);
        let local = first.as_ref().map(|(_, note)| (*note).to_owned()).or(local);
        let local = block
            .as_ref()
            .map(|view| view.instruction.clone())
            .or(local);
        let local = coupon
            .as_ref()
            .map(|study| study.instruction.clone())
            .or(local);
        // The diagram, live panel and instruction can have different sources.
        // Only attribute a reading to this document when it supplied the text.
        let example = local.is_none() && location.is_none() && projected.is_none();
        let label = if example {
            if guides::in_language(id, language) {
                [
                    "Example   1 / 3    Start",
                    "Example   2 / 3    Action",
                    "Example   3 / 3    Result",
                    "Example    If you get stuck",
                    "New example    Predict",
                    "New example    Compare",
                ][step]
            } else {
                [
                    "English · 1 / 3",
                    "English · 2 / 3",
                    "English · 3 / 3",
                    "English · Hint",
                    "English · Predict",
                    "English · Compare",
                ][step]
            }
        } else if rim.is_some() && step == 2 {
            "3 / 3    Proposed section"
        } else {
            label
        };
        if has_diagram {
            button(
                world,
                widgets,
                camera,
                "Enlarge",
                Choice::Enlarge(true),
                rect(x + w - 90., below + 36., 90., 30.),
            )?;
        }
        widgets.text(
            world,
            camera,
            "task-stage",
            rect(
                x,
                below + 44.,
                if projected.is_some() {
                    52.
                } else if has_diagram {
                    w - 96.
                } else {
                    w
                },
                23.,
            ),
            t(label),
            15.,
            61,
        );
        card::emphasize(world, widgets, "task-stage");
        let body = match step {
            3 => &g.fix,
            4 => &g.change,
            5 => &g.answer,
            _ => &g.steps[step],
        };
        let instruction = guides::label(
            language,
            location
                .as_ref()
                .map_or_else(|| local.as_ref().unwrap_or(body).as_str(), |l| l.step),
        );
        let spoken_step = format!("{}. {}. {instruction} {caption}", g.title, t(label));
        widgets.text(
            world,
            camera,
            "task-step",
            rect(x, below + 70., w, foot - below - 70.),
            instruction,
            if compact || w < 340. { 13. } else { 14. },
            61,
        );
        let left = if step == 0 {
            Choice::Results
        } else {
            Choice::Step(id, if step == 5 { 4 } else { (step - 1).min(2) })
        };
        let left_label = if step == 0 {
            "Back to results"
        } else {
            "Previous"
        };
        let next = [1, 2, 4, back, 5, 0][step];
        let next_label = [
            "Show me",
            if example {
                "See example"
            } else {
                "Check result"
            },
            "Try a change",
            "Resume",
            "Compare",
            "Replay",
        ][step];
        let third = if step == 3 {
            "Start again"
        } else if shelf.is_some() {
            "My trial"
        } else {
            "Stuck?"
        };
        let gap = 6.;
        let col = (w - 2. * gap) / 3.;
        let mut focus = None;
        for (i, (label, choice)) in [
            (
                if step == 3 {
                    "Back to results"
                } else {
                    left_label
                },
                if step == 3 { Choice::Results } else { left },
            ),
            (
                if reviewing { "New forecast" } else { third },
                if reviewing {
                    Choice::Guide(id)
                } else {
                    Choice::Step(id, if step == 3 || shelf.is_some() { 0 } else { 3 })
                },
            ),
            match (shelf.as_ref(), job_kind, step) {
                (Some(_), Some(Shelf::Depth), 5) => ("Narrow case", Choice::Shelf(Shelf::Narrow)),
                (Some(_), Some(Shelf::Narrow), 5) => ("Depth only", Choice::Shelf(Shelf::Depth)),
                _ if reviewing => ("Back to part", Choice::BackToCopy),
                _ if can_try => ("Try on a copy", Choice::TryCopy),
                _ => (next_label, Choice::Step(id, next)),
            },
        ]
        .into_iter()
        .enumerate()
        {
            let e = button(
                world,
                widgets,
                camera,
                label,
                choice,
                rect(x + i as f32 * (col + gap), foot, col, 34.),
            )?;
            if i == 2 {
                focus = Some(e);
            }
        }
        let practice = g.practice.as_deref().filter(|_| {
            (block.is_none() || id == "first_block")
                && conflict.is_none()
                && section.is_none()
                && rim.is_none()
                && prompt.is_none()
        });
        // A workbook page and an editable sample are different destinations.
        // Share the lower row without covering the return or recovery controls.
        let mut actions = Vec::with_capacity(3);
        if can_try {
            actions.push(("Compare two lids".to_owned(), Choice::Step(id, next)));
        } else if can_review && !reviewing {
            actions.push(("Check my copy".to_owned(), Choice::ReviewCopy));
        } else if id == "sketch_try_size"
            && step == 0
            && sketch.as_ref().is_some_and(size_guide::Guide::can_check)
        {
            actions.push(("Test a shelf".to_owned(), Choice::Shelf(Shelf::Depth)));
        } else if step > 0 && step != 3 {
            actions.push(("Back to results".to_owned(), Choice::Results));
        }
        if !samples.is_empty() && !(step == 3 && conflict.is_some()) {
            let short = practice.is_some() && !actions.is_empty();
            actions.push((
                if short {
                    "Practice copy"
                } else {
                    "Open a practice copy"
                }
                .to_owned(),
                Choice::Practice(true),
            ));
        }
        if let Some(key) = practice {
            actions.push(if id == "measure_planes" && matches!(step, 4 | 5) {
                ("Open StepStand".to_owned(), Choice::Stand(step))
            } else {
                (
                    format!("{} {key}", t("Practice")),
                    Choice::Workbook(id, step),
                )
            });
        }
        if !actions.is_empty() {
            let pitch = (w + gap) / actions.len() as f32;
            for (i, (label, action)) in actions.into_iter().enumerate() {
                button(
                    world,
                    widgets,
                    camera,
                    &label,
                    action,
                    rect(x + i as f32 * pitch, foot + 41., pitch - gap, 28.),
                )?;
            }
        } else if let Some(pair) =
            conflict.filter(|p| step == 3 && p.rows.iter().any(|(_, e)| e.is_some()))
        {
            let half = (w - gap) * 0.5;
            for (i, (row, field)) in pair.rows.into_iter().enumerate() {
                if let Some(field) = field {
                    button(
                        world,
                        widgets,
                        camera,
                        &format!("Edit key {row} time"),
                        Choice::EditTime(field, pair.revision),
                        rect(x + i as f32 * (half + gap), foot + 41., half, 28.),
                    )?;
                }
            }
        } else if step == 0 || step == 3 {
            widgets.colored_text(
                world,
                camera,
                "task-safety",
                rect(x, foot + 40., w, 28.),
                if sketch.is_some() {
                    if id == "sketch_dimension_role" {
                        if reviewing {
                            "Help made no edits"
                        } else {
                            "Current rule · No edits"
                        }
                    } else {
                        "Sketch trial · No edits"
                    }
                } else if block.is_some() && id == "first_block" {
                    "Your part · No edits"
                } else if block.is_some() {
                    "Trial · Close to return to the edit"
                } else if first.is_some() {
                    "Your tab · Example art"
                } else if coupon.is_some()
                    || context.is_some()
                    || faces.is_some()
                    || location.is_some()
                    || measured.is_some()
                {
                    t("Live reading · No edits")
                } else if rim.is_some() && step == 2 {
                    "Proposed section   ·   Your part stays unchanged"
                } else if rim.is_some() {
                    "Current section   ·   Your part stays unchanged"
                } else if section.is_some() {
                    "Live reading   ·   Close to return to Depth"
                } else {
                    t("Illustrated example   ·   Your design stays unchanged")
                },
                11.,
                61,
                theme.mute,
            );
        }
        if let Some(e) = focus {
            feature::describe(world, e, &spoken_step);
            feature::focus_control(world, e);
        }
        return Ok(());
    }
    // Rank the whole catalog once, so an empty filter can point directly
    // to another workspace without dropping the user's words.
    let mut results = results(d);
    // A complete authored phrase inside a longer question can still
    // identify a task. Mark these suggestions separately from full hits.
    let mut related = false;
    if results.is_empty() && d.query.split_whitespace().nth(3).is_some() {
        let sentence = format!(" {} ", words(&d.query));
        results.extend(entries().iter().filter(|row| {
            row.intent.iter().any(|phrase| {
                phrase.split_whitespace().nth(2).is_some()
                    && sentence.contains(&format!(" {phrase} "))
            })
        }));
        related = !results.is_empty();
    }
    let outside = results.len();
    if let Some(group) = d.group {
        results.retain(|row| row.group == group);
    }
    let query = d.query.clone();
    let empty_query = query.trim().is_empty();
    let grouped = d.group.is_some();
    let compact = space < 390.;
    let pitch = if compact { 33. } else { 38. };
    let list_y = y + if compact { 140. } else { 158. };
    let rows = (((height - list_y - 73.) / pitch).floor() as usize).clamp(1, 14);
    let start = (d.offset.min(results.len().saturating_sub(1)) / rows) * rows;
    let end = (start + rows).min(results.len());
    let foot =
        list_y + (end - start).max(if results.is_empty() { 2 } else { 1 }) as f32 * pitch + 10.;
    let list = List {
        library: Library::Finder,
        rows,
        len: results.len(),
        start,
        bounds: [card.x, card.y, card.width, foot - card.y + 48.],
    };
    world.resource_mut::<Files>().script.preview.directory.list = Some(list);
    card.paint(
        world,
        camera,
        widgets,
        "tools",
        list.bounds[3],
        t("Find a tool or task"),
        theme,
    )?;
    let mut search = InterfaceControl::button("document/scripts", t("Search Help"));
    search.owned_keys = ["PageUp", "PageDown"]
        .map(limo_cad_interface::KeyChord::plain)
        .into();
    search.field = limo_cad_interface::Field::Text {
        value: query,
        selection: None,
        read_only: false,
    };
    let field = widgets.button(
        world,
        camera,
        "tool-search",
        search,
        None,
        NativeCommand::File(FileCommand::ScriptPreview(Action::Directory(
            Choice::Search,
        ))),
        Node {
            padding: UiRect::axes(px(10.), px(9.)),
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(6.)),
            ..rect(x, y, w - 74., 36.)
        },
        None,
        61,
    )?;
    world
        .entity_mut(field)
        .insert_if_new(interface_shell::fields::LiveValue);
    if empty_query {
        widgets.colored_text(
            world,
            camera,
            "tool-search-hint",
            rect(x + 15., y + 10., w - 95., 20.),
            if w < 330. {
                t("Search tools…")
            } else {
                t("Try “measure”, “fit” or “pocket”")
            },
            13.,
            62,
            theme.mute,
        );
        if let Some(id) = widgets.entity("tool-search-hint") {
            world
                .entity_mut(id)
                .insert_if_new(bevy::picking::Pickable::IGNORE);
        }
    }
    button(
        world,
        widgets,
        camera,
        "Clear",
        Choice::Clear,
        rect(x + w - 66., y, 66., 36.),
    )?;
    for (i, group) in GROUPS.into_iter().enumerate() {
        let col = (w + 6.) / if i < 4 { 4. } else { 3. };
        let top = y + if compact { 43. } else { 48. } + (i / 4) as f32 * 34.;
        button(
            world,
            widgets,
            camera,
            group,
            Choice::Group(group),
            rect(x + (i % 4) as f32 * col, top, col - 6., 28.),
        )?;
    }
    let summary = if results.is_empty() {
        t("No matching guides").to_owned()
    } else if results.len() == 1 && !related {
        t("1 guide").into()
    } else if empty_query && !grouped && start == 0 {
        format!(
            "{}     ·     {} {}",
            t("Start here"),
            results.len(),
            t("guides")
        )
    } else {
        let heading = if related {
            t("Related guides")
        } else {
            t("Guides")
        };
        format!("{heading}   {}–{} / {}", start + 1, end, results.len())
    };
    widgets.colored_text(
        world,
        camera,
        "matches",
        rect(x + 2., list_y - 27., w, 22.),
        &summary,
        12.,
        61,
        theme.mute,
    );
    card::emphasize(world, widgets, "matches");
    card::divider(world, camera, widgets, "results-rule", x, list_y - 4., w);
    use interface_shell::ribbon::Icon;
    for (i, row) in results[start..end].iter().enumerate() {
        let (label, kind, short) = if let Action::Lesson(id) = row.action {
            let title = if id == lesson::Id::Chamfer && lesson::language(world) == "en" {
                "Chamfer the bracket top rim"
            } else {
                id.title(lesson::language(world))
            };
            (title, t("3D example"), t("3D model"))
        } else if let Action::Directory(Choice::Guide(id)) = row.action {
            let title = guides::localized(id, language).map_or(row.title, |g| g.title.as_str());
            let kind = if guides::in_language(id, language) {
                t("Illustrated")
            } else {
                t("English")
            };
            (
                title,
                if guides::in_language(id, language) {
                    t("Illustrated guide")
                } else {
                    t("Illustrated guide in English")
                },
                kind,
            )
        } else {
            unreachable!("finder entry")
        };
        let title = format!("{} · {label} · {kind}", t(row.group));
        let icon = match row.action {
            Action::Lesson(id) => feature::guide_icon(id),
            Action::Directory(Choice::Guide(
                "measure_step" | "measure_border" | "measure_view" | "measure_strip"
                | "measure_rim" | "measure_post" | "measure_precision" | "measure_planes"
                | "measure_delta" | "measure_two_pins" | "measure_swaps" | "measure_sizes"
                | "measure_ovals" | "measure_trials" | "measure_gap_rule" | "measure_depth"
                | "measure_wall" | "measure_lift" | "measure_foot" | "measure_bore_move"
                | "measure_gate" | "measure_inside" | "measure_tilt" | "measure_turn"
                | "measure_target",
            )) => Icon::Measure,
            Action::Directory(Choice::Guide("navigate")) => Icon::Orbit,
            Action::Directory(Choice::Guide("browser")) => Icon::FolderTree,
            Action::Directory(Choice::Guide(
                "history" | "history_edit" | "try_rebuild" | "mass_trial" | "through_cut"
                | "face_levels" | "hole_location",
            )) => Icon::History,
            _ => match row.group {
                "Sketch" => Icon::Sketch,
                "Solid" => Icon::Box,
                "Drawings" => Icon::FileText,
                "Assembly" => Icon::Joint,
                "CAM" => Icon::Activity,
                _ => Icon::Book,
            },
        };
        let top = list_y + i as f32 * pitch;
        let hit = widgets.button(
            world,
            camera,
            &format!("help-hit-{i}"),
            InterfaceControl::button("document/scripts", &title),
            Some(label),
            NativeCommand::File(FileCommand::ScriptPreview(row.action)),
            rect(x, top, w, pitch - 2.),
            None,
            61,
        )?;
        widgets.glyph(
            (world, camera),
            &format!("row-icon-{i}"),
            rect(x + 4., top + (pitch - 18.) * 0.5, 16., 16.),
            icon,
            theme.ink,
            62,
        );
        interface_shell::clip_caption(world, hit, 28., 93.);
        interface_shell::caption_size(world, hit, 13.);
        for (key, text, dy) in [
            (
                format!("row-group-{i}"),
                if grouped { "" } else { t(row.group) },
                -15.,
            ),
            (
                format!("row-kind-{i}"),
                short,
                if grouped { -8. } else { -1. },
            ),
        ] {
            if text.is_empty() {
                continue;
            }
            widgets.colored_text(
                world,
                camera,
                &key,
                rect(x + w - 88., top + pitch * 0.5 + dy, 69., 16.),
                text,
                11.,
                62,
                theme.mute,
            );
            if let Some(id) = widgets.entity(&key) {
                world
                    .entity_mut(id)
                    .insert_if_new(bevy::picking::Pickable::IGNORE);
            }
        }
        widgets.glyph(
            (world, camera),
            &format!("row-arrow-{i}"),
            rect(x + w - 17., top + (pitch - 16.) * 0.5, 14., 14.),
            Icon::ChevronRight,
            theme.mute,
            62,
        );
    }
    if results.is_empty() && outside > 0 {
        let label = format!("{} ({outside})", t("Show matches in all workspaces"));
        button(
            world,
            widgets,
            camera,
            &label,
            Choice::Group("All"),
            rect(x, list_y + 6., w, 36.),
        )?;
    } else if results.is_empty() {
        let message = t("Try a shorter phrase like “hole” or “clearance”.");
        widgets.text(
            world,
            camera,
            "help-none",
            rect(x + 2., list_y + 8., w - 4., 54.),
            message,
            14.,
            61,
        );
    }
    card::divider(world, camera, widgets, "tools-foot-line", x, foot - 8., w);
    button(
        world,
        widgets,
        camera,
        "Back to Help",
        Choice::Exit,
        rect(x, foot, 110., 32.),
    )?;
    if start > 0 {
        button(
            world,
            widgets,
            camera,
            "Previous",
            Choice::Page(list.page(false)),
            rect(x + w - 151., foot, 79., 32.),
        )?;
    }
    if end < results.len() {
        button(
            world,
            widgets,
            camera,
            "Next",
            Choice::Page(list.page(true)),
            rect(x + w - 66., foot, 66., 32.),
        )?;
    }
    let preview = &mut world.resource_mut::<Files>().script.preview;
    if let Some(owner) = preview.focus_owner.take() {
        preview.focus_from_menu = None;
        interface_shell::fields::request_focus(world, field, &owner);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_guide_leaves_room_to_drag_the_dial_at_both_layouts() {
        for (width, height, dial_x) in [
            (1360., 860., 1244.),
            (1200. / 1.5, 760. / 1.5, 540.),
            (1200. / 1.75, 760. / 1.75, 1200. / 1.75 - 260.),
        ] {
            let mut card = card::Card::library(width, height);
            card.beside_dial(dial_x);
            assert!(card.width >= 360.);
            assert!(card.x + card.width + 16. <= dial_x);
        }
    }

    #[test]
    fn native_wheel_belongs_only_to_the_visible_help_list_in_its_current_document() {
        use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
        let (mut app, handle, _, _) = interface_shell::tests::fixture();
        let world = app.world_mut();
        initialize(world, Arc::new(Mutex::new(DocumentWorkspace::default())));
        {
            let p = &mut world.resource_mut::<Files>().script.preview;
            p.open = true;
            p.index_open = true;
            p.directory.open = true;
        }
        let bounds = [200., 100., 360., 460.];
        remember_list(world, Library::Finder, bounds, 4, 0, 12);
        let mut event = NativeHostInput {
            ui_scale: 1.,
            context: handle.presented_context(),
            cursor: Some(Vec2::new(40., 240.)),
            modifiers: default(),
            event: WindowEvent::MouseWheel(MouseWheel {
                window: Entity::PLACEHOLDER,
                unit: MouseScrollUnit::Line,
                phase: bevy::input::touch::TouchPhase::Moved,
                x: 0.,
                y: -1.,
            }),
            consumed: false,
            actions: vec![],
        };
        assert!(!scroll(world, &handle, &event));
        event.cursor = Some(Vec2::new(300., 240.));
        let owner = event.context.take();
        assert!(!scroll(world, &handle, &event));
        event.context = owner;
        assert_eq!(world.resource::<Files>().script.preview.directory.offset, 0);
        assert!(scroll(world, &handle, &event));
        assert_eq!(world.resource::<Files>().script.preview.directory.offset, 4);

        world.resource_mut::<Files>().script.preview.workbook = Some(workshop::View::Contents(0));
        assert!(
            !scroll(world, &handle, &event),
            "The old finder bounds have retired"
        );
        remember_list(world, Library::Workshop, bounds, 3, 0, 12);
        assert!(page_key(world, &handle, true));
        assert_eq!(
            world.resource::<Files>().script.preview.workbook,
            Some(workshop::View::Contents(3))
        );
        world.resource_mut::<Files>().script.preview.workbook = Some(workshop::View::Sheet(3));
        assert!(!scroll(world, &handle, &event));
        {
            let p = &mut world.resource_mut::<Files>().script.preview;
            p.workbook = None;
            p.directory.open = false;
        }
        remember_list(world, Library::Examples, bounds, 4, 0, 12);
        assert!(scroll(world, &handle, &event));
        assert_eq!(world.resource::<Files>().script.preview.index_page, 1);
        let mut frame = handle.frame().unwrap();
        frame.surfaces.push(limo_cad_interface::Surface {
            name: "modal".into(),
            text: None,
        });
        frame.modal_stack = vec!["modal".into()];
        handle.present(frame).unwrap();
        // Modal ownership takes effect with the published Bevy layout.
        app.update();
        assert!(!scroll(app.world_mut(), &handle, &event));
    }

    #[test]
    fn paging_stops_at_both_edges_and_escape_preserves_the_query_first() {
        let mut list = List {
            library: Library::Finder,
            bounds: [0.; 4],
            rows: 5,
            len: 11,
            start: 0,
        };
        assert_eq!(list.page(false), 0);
        list.start = list.page(true);
        assert_eq!(list.start, 5);
        list.start = list.page(true);
        assert_eq!(list.page(true), 10);
        assert_eq!(list.page(false), 5);

        let mut d = Directory {
            query: "joint".into(),
            guide: Some(("assembly_joint", 2)),
            ..Default::default()
        };
        assert_eq!(d.escape(), Choice::Results);
        d.guide = None;
        assert_eq!(d.escape(), Choice::Clear);
        d.query.clear();
        assert_eq!(d.escape(), Choice::Exit);
        d.group = Some("Sketch");
        assert_eq!(d.escape(), Choice::Clear);
    }

    #[test]
    fn every_help_topic_can_be_found_and_the_model_guides_still_open() {
        let mut state = Directory::default();
        let count = entries().len();
        assert_eq!(count, guides::all().len() + lesson::ALL.len());
        for row in entries() {
            state.group = Some(row.group);
            state.query = row.title.to_string();
            assert!(
                results(&state)
                    .iter()
                    .any(|found| found.action == row.action),
                "{}",
                row.title
            );
        }
        state.group = None;
        for (q, id) in [
            ("move a dimension", "drawing_dimension"),
            ("undo a mistake", "undo"),
            ("Measure precision & units", "measure_precision"),
            ("secondary units", "measure_precision"),
            ("radius diameter", "measure_rim"),
            ("XYZ delta", "measure_delta"),
            ("local axes", "measure_delta"),
            ("missing hole", "history"),
            ("hidden body", "browser"),
            ("bolt circle", "drawing_bolt_circle"),
            ("poCKet", "cam_pocket2d"),
            ("chain dimension", "drawing_chain_dimension"),
            ("joint", "assembly_joint"),
        ] {
            state.query = q.into();
            assert_eq!(
                results(&state)[0].action,
                Action::Directory(Choice::Guide(id))
            );
        }
        state.query = "smooth shoulder".into();
        assert_eq!(
            results(&state)[0].action,
            Action::Lesson(lesson::Id::ExternalThread)
        );
        state.query = "no such operation".into();
        assert!(results(&state).is_empty());
    }
}
