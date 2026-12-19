//! Switch by document identity, including tabs hidden beyond the title strip.
use super::*;

// Start at the filename and reveal only enough of the parent chain
// to tell a pair of saved copies apart, even on different menu pages.
pub(super) fn file_hint(tabs: &[TabSummary], tab: &TabSummary) -> Option<PathBuf> {
    let path = tab.path.as_deref()?;
    let shared = tabs
        .iter()
        .filter_map(|t| t.path.as_deref())
        .filter(|&p| p != path)
        .map(|p| {
            p.components()
                .rev()
                .zip(path.components().rev())
                .take_while(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b.as_os_str()))
                .count()
        })
        .max()
        .unwrap_or(0);
    let skip = path.components().count().saturating_sub(shared + 1);
    Some(path.components().skip(skip).collect())
}

pub(super) fn show(
    world: &mut World,
    state: &mut Widgets,
    live: &mut HashSet<String>,
    camera: Entity,
    tabs: &[TabSummary],
    [width, height]: [f32; 2],
    page: usize,
) -> Result<(), String> {
    let theme = native_viewport::ui::theme(world);
    let assets = world.resource::<ViewportUiAssets>().clone();
    let locale = localization::locale(world);
    let t = |key| dictionary::translate(locale, key);
    let w = (width - 16.).min(488.);
    let x = (width - w - 8.).min(68.);
    let rows = (((height - 76.) / 36.).floor() as usize).clamp(1, 12);
    let last = tabs.len().saturating_sub(1) / rows;
    let page = page.min(last);
    let start = page * rows;
    let end = (start + rows).min(tabs.len());
    let mut panel = node(x, 28., w, 38. + 36. * (end - start) as f32);
    panel.border = UiRect::all(px(1.));
    state.chrome.panel(
        world,
        camera,
        "document-list",
        panel,
        theme.panel.with_alpha(1.),
        61,
    );
    if let Some(entity) = state.chrome.entity("document-list") {
        world
            .entity_mut(entity)
            .insert(BorderColor::all(theme.edge));
    }
    state.chrome.text(
        world,
        camera,
        "document-list-heading",
        node(x + 14., 37., w - 115., 22.),
        &format!(
            "{}  ·  {}–{} / {}",
            t("file.openDocuments"),
            start + 1,
            end,
            tabs.len()
        ),
        12.,
        63,
    );
    for (forward, step, arrow) in [(false, page.saturating_sub(1), "‹"), (true, page + 1, "›")]
    {
        if step == page || step > last {
            continue;
        }
        let first = step * rows;
        button(
            world,
            state,
            live,
            camera,
            theme,
            &assets,
            format!("document-page-{forward}"),
            format!(
                "{}  {}–{}",
                t("file.openDocuments"),
                first + 1,
                (first + rows).min(tabs.len())
            ),
            Some(arrow),
            FileCommand::Documents(Some(step)),
            node(x + w - if forward { 42. } else { 82. }, 30., 36., 28.),
            Some("file-menu"),
            63,
            None,
            false,
        )?;
    }
    for (index, tab) in tabs.iter().enumerate().take(end).skip(start) {
        let y = 61. + 36. * (index - start) as f32;
        let status = match (&tab.path, tab.dirty) {
            (None, _) => t("file.noFileYet"),
            (_, true) => t("file.unsaved"),
            _ => t("file.saved"),
        };
        let file = file_hint(tabs, tab)
            .map(|n| format!("{}  ·  ", n.to_string_lossy()))
            .unwrap_or_default();
        let label = format!("{}   {status}  ·  {file}{}", index + 1, tab.display_name());
        button(
            world,
            state,
            live,
            camera,
            theme,
            &assets,
            format!("file-item-doc-{}", tab.owner.document_id),
            label,
            None,
            FileCommand::Activate(tab.owner.clone()),
            node(x + 5., y, w - 10., 33.),
            Some("file-menu"),
            63,
            Some(tab.active),
            false,
        )?;
        if tab.active {
            state.chrome.panel(
                world,
                camera,
                "document-list-active",
                node(x + 6., y + 4., 3., 25.),
                theme.accent,
                64,
            );
        }
    }
    Ok(())
}
