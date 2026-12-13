//! Search the same feature Help with Annie off. Choosing a guide only changes
//! the preview. It never activates the tool that owns a book button.
use super::super::super::super::chrome::{self, rect};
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
    Guide(&'static str),
    Step(&'static str, usize),
    Results,
}

#[derive(Default)]
pub(super) struct Directory {
    pub(super) open: bool,
    query: String,
    group: Option<&'static str>,
    offset: usize,
    guide: Option<(&'static str, usize)>,
    pub(super) frame: Option<diagrams::Frame>,
}

struct Entry {
    group: &'static str,
    title: &'static str,
    action: Action,
    terms: String,
    detail: String,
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
            )
            .to_lowercase();
            rows.push(Entry {
                group,
                title,
                terms,
                detail: limo_cad_mcp::lessons::page("en", id).body.to_lowercase(),
                action: Action::Lesson(id),
            });
        }
        for g in guides::all() {
            let terms = format!(
                "{} {} {} {} {}",
                g.group,
                g.id.replace('_', " "),
                g.title,
                g.goal,
                g.steps[1]
            )
            .to_lowercase();
            rows.push(Entry {
                group: &g.group,
                title: &g.title,
                terms,
                detail: g.page().body.to_lowercase(),
                action: Action::Directory(Choice::Guide(&g.id)),
            });
        }
        rows.sort_by_key(|row| row.title.to_lowercase());
        rows
    })
}

fn results(directory: &Directory) -> Vec<&'static Entry> {
    let query = directory.query.to_lowercase().replace(['-', '_'], " ");
    let query = query.trim();
    // Keep live partial search for tool names. In multi-word queries a
    // short term like "no" must not match both "note" and "annotation".
    let multiple = query.split_whitespace().nth(1).is_some();
    let contains = |text: &str, word: &str| {
        if multiple && word.len() <= 2 && word.chars().all(char::is_alphanumeric) {
            text.split(|c: char| !c.is_alphanumeric())
                .any(|part| part == word)
        } else {
            text.contains(word)
        }
    };
    let mut hits = entries()
        .iter()
        .filter(|row| directory.group.is_none_or(|group| group == row.group))
        .filter(|row| {
            query
                .split_whitespace()
                .all(|word| contains(&row.terms, word) || contains(&row.detail, word))
        })
        .collect::<Vec<_>>();
    if !query.is_empty() {
        hits.sort_by_cached_key(|row| {
            let title = row.title.to_lowercase();
            let in_summary = query
                .split_whitespace()
                .all(|word| contains(&row.terms, word));
            (
                !title.starts_with(query),
                !title.contains(query),
                !in_summary,
            )
        });
    }
    hits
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
    let preview = &mut world.resource_mut::<Files>().script.preview;
    if !preview.open || !preview.index_open || preview.workbook.is_some() {
        return Err("Open Help first".into());
    }
    let d = &mut preview.directory;
    if !d.open && !matches!(choice, Choice::Open | Choice::Guide(_)) {
        return Err("Open the tool finder first".into());
    }
    match choice {
        Choice::Open => d.open = true,
        Choice::Exit => *d = Directory::default(),
        Choice::Search => {
            let ControlInput::SetValue(text) = input else {
                return Err("Enter a tool or task".into());
            };
            d.query = text.chars().take(100).collect();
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
        Choice::Guide(id) => {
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
            d.guide = Some((id, step));
        }
        Choice::Results => {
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
    let mut control = InterfaceControl::button("document/scripts", label);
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
    widgets.button(
        world,
        camera,
        &format!("tool-help-{choice:?}-{label}"),
        control,
        Some(label),
        NativeCommand::File(FileCommand::ScriptPreview(Action::Directory(choice))),
        bounds,
        None,
        61,
    )
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    width: f32,
    height: f32,
    theme: ViewportUiTheme,
) -> Result<(), String> {
    let mut card = card::Card::new(width);
    card.width = (width - 32.).clamp(280., 420.);
    card.x = (width - card.width - 16.).max(4.);
    let nav = card::navigation_height(world);
    let (x, y, w) = (card.x + 12., card.y + nav + 43., card.width - 24.);
    let space = (height - y - 12.).max(220.);
    let d = &world.resource::<Files>().script.preview.directory;
    if let Some((id, step)) = d.guide {
        let g = guides::find(id).ok_or("Unknown Help guide")?;
        let compact = space < 355.;
        let img_h = (space - if compact { 203. } else { 248. }).clamp(36., w * 0.4);
        let img_w = img_h * 2.5;
        let top = y + if compact { 0. } else { 42. };
        let below = top + img_h;
        let foot = below + if compact { 122. } else { 134. };
        card.paint(
            world,
            camera,
            widgets,
            "task",
            foot - card.y + 80.,
            &g.title,
            theme,
        )?;
        if !compact {
            widgets.text(
                world,
                camera,
                "task-aim",
                rect(x, y, w, 41.),
                &g.goal,
                13.,
                61,
            );
        }
        let (image, caption) = diagrams::frame(world, &g.art, step)?;
        widgets.illustration(
            world,
            camera,
            "task-diagram",
            rect(x + (w - img_w) * 0.5, top, img_w, img_h),
            image,
        );
        widgets.colored_text(
            world,
            camera,
            "task-caption",
            rect(x, below + 3., w, 28.),
            caption,
            11.,
            61,
            theme.mute,
        );
        let label = [
            "1 / 3    Before you start",
            "2 / 3    What to do",
            "3 / 3    Check the result",
            "If you get stuck",
            "Try a change",
            "Compare your reasoning",
        ][step];
        widgets.text(
            world,
            camera,
            "task-stage",
            rect(x, below + 30., w, 23.),
            label,
            14.,
            61,
        );
        let body = match step {
            3 => &g.fix,
            4 => &g.change,
            5 => &g.answer,
            _ => &g.steps[step],
        };
        widgets.text(
            world,
            camera,
            "task-step",
            rect(x, below + 54., w, foot - below - 54.),
            body,
            13.,
            61,
        );
        let left = if step == 0 {
            Choice::Results
        } else {
            Choice::Step(id, if step == 5 { 4 } else { (step - 1).min(2) })
        };
        let left_label = if step == 0 { "All tools" } else { "Previous" };
        let next = [1, 2, 4, 0, 5, 0][step];
        let next_label = [
            "Show me",
            "Check result",
            "Try a change",
            "Start again",
            "Compare",
            "Replay",
        ][step];
        let third = if step == 3 { "Try a change" } else { "Stuck?" };
        let gap = 6.;
        let col = (w - 2. * gap) / 3.;
        let mut focus = None;
        for (i, (label, choice)) in [
            (left_label, left),
            (next_label, Choice::Step(id, next)),
            (third, Choice::Step(id, if step == 3 { 4 } else { 3 })),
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
                rect(x + i as f32 * (col + gap), foot, col, 30.),
            )?;
            if i == 1 {
                focus = Some(e);
            }
        }
        if step > 0 {
            button(
                world,
                widgets,
                camera,
                "Back to tools",
                Choice::Results,
                rect(x, foot + 36., w, 30.),
            )?;
        } else {
            widgets.colored_text(
                world,
                camera,
                "task-safety",
                rect(x, foot + 40., w, 28.),
                "Illustrated example   ·   Your design stays unchanged",
                11.,
                61,
                theme.mute,
            );
        }
        if let Some(e) = focus {
            feature::focus_control(world, e);
        }
        return Ok(());
    }
    let results = results(d);
    let query = d.query.clone();
    let rows = (((space - 163.) / 33.).floor() as usize).clamp(1, 13);
    let start = (d.offset.min(results.len().saturating_sub(1)) / rows) * rows;
    let end = (start + rows).min(results.len());
    let foot = y + 114. + (end - start).max(1) as f32 * 33.;
    card.paint(
        world,
        camera,
        widgets,
        "tools",
        foot - card.y + 55.,
        "Find a tool or task",
        theme,
    )?;
    let mut search = InterfaceControl::button("document/scripts", "Search Help");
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
        rect(x, y, w - 68., 31.),
        None,
        61,
    )?;
    button(
        world,
        widgets,
        camera,
        "Clear",
        Choice::Clear,
        rect(x + w - 62., y, 62., 31.),
    )?;
    for (i, group) in GROUPS.into_iter().enumerate() {
        let n = if i < 4 { 4. } else { 3. };
        let col = (w + 4.) / n;
        button(
            world,
            widgets,
            camera,
            group,
            Choice::Group(group),
            rect(
                x + (i % 4) as f32 * col,
                y + 38. + (i / 4) as f32 * 33.,
                col - 4.,
                28.,
            ),
        )?;
    }
    for (i, row) in results[start..end].iter().enumerate() {
        let label = if let Action::Lesson(id) = row.action {
            id.title(lesson::language(world))
        } else {
            row.title
        };
        let title = format!("{} · {}", row.group, label);
        widgets.button(
            world,
            camera,
            &format!("help-hit-{i}"),
            InterfaceControl::button("document/scripts", &title),
            Some(&title),
            NativeCommand::File(FileCommand::ScriptPreview(row.action)),
            rect(x, y + 111. + 33. * i as f32, w, 29.),
            Some(interface_shell::ribbon::Icon::Book),
            61,
        )?;
    }
    if results.is_empty() {
        widgets.text(
            world,
            camera,
            "help-none",
            rect(x, y + 108., w, 36.),
            "No match. Try All or clear the search.",
            12.,
            61,
        );
    }
    button(
        world,
        widgets,
        camera,
        "Guided examples",
        Choice::Exit,
        rect(x, foot, w * 0.41, 31.),
    )?;
    if start > 0 {
        button(
            world,
            widgets,
            camera,
            "Earlier",
            Choice::Page(start - rows),
            rect(x + w * 0.43, foot, w * 0.18, 31.),
        )?;
    }
    let count = if results.is_empty() {
        "0".to_owned()
    } else {
        format!("{} / {}", start / rows + 1, results.len().div_ceil(rows))
    };
    widgets.text(
        world,
        camera,
        "help-pages",
        rect(x + w * 0.63, foot + 7., w * 0.18, 23.),
        &count,
        12.,
        61,
    );
    if end < results.len() {
        button(
            world,
            widgets,
            camera,
            "More",
            Choice::Page(end),
            rect(x + w * 0.82, foot, w * 0.18, 31.),
        )?;
    }
    feature::focus_control(world, field);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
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
