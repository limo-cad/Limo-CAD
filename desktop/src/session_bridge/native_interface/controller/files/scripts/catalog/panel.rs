use super::super::super::super::chrome::{self, rect};
use super::*;

pub(crate) fn paint_library(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    width: f32,
    height: f32,
    theme: ViewportUiTheme,
    busy: bool,
) -> Result<(), String> {
    let w = (width - 40.).clamp(280., 540.);
    let h = (height - 80.).clamp(330., 760.);
    let x = (width - w - 20.).max(4.);
    let y = 32.;
    let query = world.resource::<Files>().script.library.query.clone();
    let entries = matches_for(&query);
    let pitch = if w < 420. { 122. } else { 106. };
    let per_page = ((h - 146.) / pitch).floor().max(1.) as usize;
    let pages = entries.len().div_ceil(per_page).max(1);
    let page = world.resource::<Files>().script.library.page.min(pages - 1);
    widgets.panel(
        world,
        camera,
        "scripts-card",
        rect(x, y, w, h),
        theme.panel.with_alpha(1.),
        60,
    );
    widgets.text(
        world,
        camera,
        "scripts-library-title",
        rect(x + 12., y + 8., w - 98., 24.),
        &format!("Script examples    ·    {}", entries.len()),
        15.,
        61,
    );
    widgets.text(
        world,
        camera,
        "scripts-library-purpose",
        rect(x + 12., y + 78., w - 24., 24.),
        if entries.is_empty() {
            "No matches. Try a tool name or clear the search."
        } else {
            "Open to review. Run creates a new design."
        },
        11.,
        61,
    );
    let guide = InterfaceControl::button("document/scripts", "Help finding script examples");
    widgets.button(
        world,
        camera,
        "scripts-library-help",
        guide,
        Some("Help"),
        NativeCommand::File(FileCommand::ScriptPreview(preview::Action::panel_help(
            "scripts",
        ))),
        rect(x + w - 80., y + 5., 68., 26.),
        None,
        61,
    )?;
    let mut search = InterfaceControl::button("document/scripts", "Search script examples");
    search.field = limo_cad_interface::Field::Text {
        value: query.clone(),
        selection: None,
        read_only: false,
    };
    let field = widgets.button(
        world,
        camera,
        "scripts-library-search",
        search,
        None,
        NativeCommand::File(FileCommand::SearchExamples),
        Node {
            padding: UiRect::axes(px(9.), px(8.)),
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(6.)),
            ..rect(x + 12., y + 36., w - 100., 34.)
        },
        None,
        61,
    )?;
    world
        .entity_mut(field)
        .insert_if_new(interface_shell::fields::LiveValue);
    if query.is_empty() {
        widgets.colored_text(
            world,
            camera,
            "scripts-search-clue",
            rect(x + 22., y + 44., w - 122., 21.),
            if w < 400. {
                "Tool or task…"
            } else {
                "Find a tool or task, like “round corners”"
            },
            12.,
            62,
            theme.mute,
        );
        if let Some(e) = widgets.entity("scripts-search-clue") {
            world
                .entity_mut(e)
                .insert_if_new(bevy::picking::Pickable::IGNORE);
        }
    }
    let mut clear = InterfaceControl::button("document/scripts", "Clear example search");
    clear.disabled = query.is_empty();
    widgets.button(
        world,
        camera,
        "scripts-library-clear",
        clear,
        Some("Clear"),
        NativeCommand::File(FileCommand::ClearExampleSearch),
        rect(x + w - 80., y + 36., 68., 34.),
        None,
        61,
    )?;
    for (index, example) in entries
        .iter()
        .skip(page * per_page)
        .take(per_page)
        .enumerate()
    {
        let top = y + 104. + index as f32 * pitch;
        widgets.text(
            world,
            camera,
            &format!("scripts-example-group-{index}"),
            rect(x + 12., top, w - 24., 16.),
            example.group(),
            10.,
            61,
        );
        let mut control = InterfaceControl::button("document/scripts", &example.name);
        control.disabled = busy;
        control.selected = Some(
            world
                .resource::<Files>()
                .script
                .example
                .is_some_and(|current| current.id == example.id),
        );
        widgets.button(
            world,
            camera,
            &format!("scripts-example-{index}"),
            control,
            Some(&example.name),
            NativeCommand::File(FileCommand::OpenExample(example.id.clone())),
            rect(x + 12., top + 20., w - 24., 26.),
            None,
            61,
        )?;
        widgets.text(
            world,
            camera,
            &format!("scripts-example-summary-{index}"),
            Node {
                overflow: Overflow::clip(),
                ..rect(x + 12., top + 50., w - 24., pitch - 52.)
            },
            &example.summary,
            11.,
            61,
        );
    }
    let third = (w - 40.) / 3.;
    for (key, label, command, left, disabled) in [
        (
            "scripts-library-back",
            "Back to Scripts".to_owned(),
            FileCommand::BrowseExamples,
            x + 12.,
            false,
        ),
        (
            "scripts-library-previous",
            "Previous examples".to_owned(),
            FileCommand::ExamplePage(page.saturating_sub(1)),
            x + 20. + third,
            page == 0,
        ),
        (
            "scripts-library-next",
            format!("Next examples ({}/{pages})", page + 1),
            FileCommand::ExamplePage(page + 1),
            x + 28. + third * 2.,
            page + 1 >= pages,
        ),
    ] {
        let mut control = InterfaceControl::button("document/scripts", &label);
        control.disabled = disabled;
        widgets.button(
            world,
            camera,
            key,
            control,
            Some(if third < 147. {
                match key {
                    "scripts-library-back" => "Back",
                    "scripts-library-previous" => "Previous",
                    _ => "Next",
                }
            } else {
                &label
            }),
            NativeCommand::File(command),
            rect(left, y + h - 36., third, 26.),
            None,
            61,
        )?;
    }
    Ok(())
}
