//! Native card tokens shared by the demo and its help view.
use super::super::super::super::chrome::{self, rect};
use super::*;

pub(super) fn navigation_height(world: &World) -> f32 {
    if world
        .resource::<Files>()
        .script
        .preview
        .history
        .peek()
        .is_some()
    {
        36.
    } else {
        0.
    }
}

pub(super) struct Card {
    pub x: f32,
    pub y: f32,
    pub width: f32,
}
impl Card {
    pub fn new(width: f32) -> Self {
        let w = (width - 32.).clamp(280., 360.);
        Self {
            x: (width - w - 16.).max(4.),
            y: 44.,
            width: w,
        }
    }
    /// Keep the ribbon and history free whenever there is room. The same
    /// logical bounds drive layout, hit tests and paging at every UI scale.
    pub fn library(width: f32, height: f32) -> Self {
        let w = (width - 32.).clamp(280., 436.);
        Self {
            x: (width - w - 16.).max(4.),
            y: (height - 612.).clamp(40., 132.),
            width: w,
        }
    }

    /// Keep the working dial visible for the entire navigation walkthrough,
    /// including when the short-window dial changes to a horizontal layout.
    pub fn beside_dial(&mut self, dial_x: f32) {
        self.x = 16.;
        self.width = self.width.min((dial_x - self.x - 16.).max(280.));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &self,
        world: &mut World,
        camera: Entity,
        widgets: &mut chrome::Widgets,
        view: &str,
        height: f32,
        title: &str,
        theme: ViewportUiTheme,
    ) -> Result<(), String> {
        let (x, y, w) = (self.x, self.y, self.width);
        let key = |part: &str| format!("show-me-{view}-{part}");
        widgets.panel(
            world,
            camera,
            &key("card"),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(10.)),
                ..rect(x, y, w, height)
            },
            theme.panel.with_alpha(1.),
            60,
        );
        let entity = widgets.entity(&key("card")).unwrap();
        if world
            .get::<interface_shell::InterfaceTabPanel>(entity)
            .is_none()
        {
            world
                .entity_mut(entity)
                .insert(interface_shell::InterfaceTabPanel);
        }
        let shadow = BoxShadow::new(theme.shadow, px(0.), px(4.), px(0.), px(10.));
        if world.get::<BoxShadow>(entity) != Some(&shadow) {
            world.entity_mut(entity).insert(shadow);
        }
        let large = view != "demo" && w >= 380.;
        let inset = if large { 16. } else { 12. };
        let close = lesson::text(
            world,
            if view == "demo" {
                "ui.close"
            } else {
                "ui.closeHelp"
            },
        );
        widgets.text(
            world,
            camera,
            &key("heading"),
            rect(x + inset, y + 9., w - inset - 44., 28.),
            title,
            if large { 18. } else { 15. },
            61,
        );
        emphasize(world, widgets, &key("heading"));
        widgets.button(
            world,
            camera,
            &key("close"),
            InterfaceControl::button("document/scripts", close),
            Some(""),
            NativeCommand::File(FileCommand::ScriptPreview(Action::Close)),
            rect(x + w - 40., y + 6., 30., 30.),
            Some(interface_shell::ribbon::Icon::Cancel),
            61,
        )?;
        if let Some(origin) = world.resource::<Files>().script.preview.history.peek() {
            let label = lesson::text(
                world,
                match origin {
                    navigation::Location::Index { .. }
                        if world.resource::<Files>().script.preview.directory.open =>
                    {
                        "ui.backToResults"
                    }
                    navigation::Location::Index { .. } => "ui.backToGuides",
                    navigation::Location::Lesson(_) => "ui.back",
                },
            );
            let mut control = InterfaceControl::button("document/scripts", label);
            control.disabled = world.resource::<Files>().script.preview.building();
            widgets.button(
                world,
                camera,
                &key("back"),
                control,
                Some(&format!("‹  {label}")),
                NativeCommand::File(FileCommand::ScriptPreview(Action::Back)),
                rect(x + 12., y + 44., w - 24., 28.),
                None,
                61,
            )?;
        }
        Ok(())
    }
}

/// Give a title the actual semibold face without invalidating unchanged text.
pub(super) fn emphasize(world: &mut World, widgets: &chrome::Widgets, key: &str) {
    if let Some(entity) = widgets.entity(key) {
        if let Some(font) = world.get::<TextFont>(entity) {
            if font.weight != FontWeight::SEMIBOLD {
                if let bevy::text::FontSize::Px(size) = font.font_size {
                    let face = crate::native_viewport::ui::theme(world).text(
                        world.resource::<ViewportUiAssets>(),
                        size,
                        FontWeight::SEMIBOLD,
                    );
                    world.entity_mut(entity).insert(face);
                }
            }
        }
    }
}

pub(super) fn action(bounds: Node) -> Node {
    Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(6.)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..bounds
    }
}

pub(super) fn divider(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    key: &str,
    x: f32,
    y: f32,
    w: f32,
) {
    let theme = crate::native_viewport::ui::theme(world);
    widgets.panel(world, camera, key, rect(x, y, w, 1.), theme.edge, 61);
}
