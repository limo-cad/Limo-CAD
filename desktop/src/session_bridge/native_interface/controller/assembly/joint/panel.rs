//! Joint dialog geometry follows the original 380 px side form. Its controls
//! remain ordinary native fields while connector picks stay on the live canvas.
use super::*;
use crate::native_viewport::interface_shell::{
    self, ribbon::Icon, InterfaceCamera, InterfaceControl,
};
use limo_cad_interface::{ChoiceOption, Field as ValueField, KeyChord};
struct Paint<'a> {
    world: &'a mut World,
    widgets: &'a mut chrome::Widgets,
    camera: Entity,
    x: f32,
    top: f32,
    bottom: f32,
    width: f32,
    scroll: f32,
    id: u64,
}
impl Paint<'_> {
    fn card(&mut self, key: &str, x: f32, y: f32, w: f32, h: f32, accent: bool) {
        let y = self.top + y - self.scroll;
        if y < self.top || y + h > self.bottom {
            return;
        }
        let theme = crate::native_viewport::ui::theme(self.world);
        let mut bounds = chrome::rect(self.x + x, y, w, h);
        bounds.border = UiRect::all(px(1.));
        self.widgets.panel(
            self.world,
            self.camera,
            key,
            bounds,
            if accent {
                theme.accent_soft
            } else {
                theme.header
            },
            42,
        );
        if let Some(entity) = self.widgets.entity(key) {
            self.world
                .entity_mut(entity)
                .insert(BorderColor::all(if accent {
                    theme.accent
                } else {
                    theme.edge
                }));
        }
    }
    fn text(&mut self, key: &str, value: &str, (x, y, w, h): (f32, f32, f32, f32), size: f32) {
        let y = self.top + y - self.scroll;
        if y < self.top || y + h > self.bottom {
            return;
        }
        self.widgets.text(
            self.world,
            self.camera,
            key,
            chrome::rect(self.x + x, y, w, h),
            value,
            size,
            43,
        );
    }
    fn button(
        &mut self,
        (key, label, caption): (&str, &str, Option<&str>),
        action: Action,
        (x, y, w, h): (f32, f32, f32, f32),
        field: ValueField,
        selected: Option<bool>,
        disabled: bool,
    ) -> Result<Entity, String> {
        let y = self.top + y - self.scroll;
        if y < self.top || y + h > self.bottom {
            return Ok(Entity::PLACEHOLDER);
        }
        let mut control = InterfaceControl::button("assembly/joints", label);
        control.field = field;
        control.selected = selected;
        control.disabled = disabled;
        let choice = matches!(control.field, ValueField::Choice { .. });
        let text = matches!(control.field, ValueField::Text { .. });
        let toggle = if let ValueField::Toggle(v) = control.field {
            Some(v)
        } else {
            None
        };
        let mut bounds = chrome::rect(self.x + x, y, w, h);
        bounds.border = UiRect::all(px(1.));
        if text {
            bounds.padding = UiRect::axes(px(7.), px(3.));
        }
        if toggle.is_some() {
            control.role = "checkbox".into();
            control.selected = toggle;
            bounds.border = default();
        }
        if choice {
            control.role = "combobox".into();
            control.expanded = selected;
            control.selected = None;
            control.owned_keys = ["ArrowUp", "ArrowDown", "Home", "End"]
                .map(KeyChord::plain)
                .into();
        }
        if action == Action::Orientation {
            control.expanded = selected;
            control.selected = None;
        }
        let current = if let ValueField::Choice { value, options } = &control.field {
            Some(
                options
                    .iter()
                    .find(|o| o.value == *value)
                    .map_or(value.clone(), |o| o.label.clone()),
            )
        } else {
            None
        };
        let fresh = self.widgets.entity(key).is_none();
        let entity = self.widgets.button(
            self.world,
            self.camera,
            key,
            control,
            current.as_deref().or(caption),
            NativeCommand::Assembly(super::super::Command::Joint(Command::Control {
                id: self.id,
                action,
            })),
            bounds,
            None,
            44,
        )?;
        if let Some(checked) = toggle {
            interface_shell::checkbox_button(self.world, entity, self.camera, checked);
        }
        if !text {
            interface_shell::caption_size(self.world, entity, 12.);
        }
        if choice && fresh {
            let icon =
                interface_shell::ribbon::compact_glyph(self.world, entity, Icon::Chevron, 0., 10.);
            let mut n = self.world.get::<Node>(icon).unwrap().clone();
            n.left = Val::Auto;
            n.right = px(8.);
            n.top = px(11.);
            self.world.entity_mut(icon).insert(n);
        }
        Ok(entity)
    }
    fn input(
        &mut self,
        key: &str,
        label: &str,
        value: &str,
        field: form::Field,
        (x, y, w): (f32, f32, f32),
    ) -> Result<(), String> {
        self.button(
            (key, label, None),
            Action::Field(field),
            (x, y, w, 32.),
            ValueField::Text {
                value: value.into(),
                read_only: false,
                selection: None,
            },
            None,
            false,
        )?;
        Ok(())
    }
    fn label(&mut self, key: &str, label: &str, y: f32) {
        self.text(key, label, (12., y, self.width - 24., 18.), 10.);
    }
}
fn gap_line(e: &Editor, invalid: Option<&str>) -> String {
    if let Some(fix) = invalid.or(e.error.as_deref()) {
        return if fix.chars().count() <= 85 {
            fix.into()
        } else {
            "Check the draft. Scroll down for the full reason.".into()
        };
    }
    if e.form.original.as_ref().is_some_and(|j| !j.enabled) {
        return "This joint is off. Cancel and enable it first to test a pose.".into();
    }
    match &e.gap {
        None => {
            "Check gap measures the two connector solids in this pose. Cancel restores the model."
                .into()
        }
        Some(Err(_)) => {
            "No gap result. Show both solids and check the connectors. Scroll down for details."
                .into()
        }
        Some(Ok(pair)) => {
            use super::reading;
            if pair.interfering {
                format!(
                    "A–B overlap ≈ {} mm³ · this pose only",
                    reading(pair.overlap_volume_mm3)
                )
            } else if pair.below_clearance {
                "A–B · no measurable gap or overlap in this pose".into()
            } else if let Some(axis) = super::gap_axis(pair) {
                let bounds = format!(
                    "Model {} ≈ {} to {} mm",
                    axis.name,
                    reading(axis.low),
                    reading(axis.high)
                );
                let detail = if bounds.len() > 43 {
                    format!("Along model {}", axis.name)
                } else {
                    bounds
                };
                format!(
                    "A–B gap ≈ {} mm · this pose only\n{detail}",
                    reading(pair.minimum_clearance_mm)
                )
            } else {
                format!(
                    "A–B minimum gap ≈ {} mm · this pose only",
                    reading(pair.minimum_clearance_mm)
                )
            }
        }
    }
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    e: &mut Editor,
    a: &AssemblyDocumentDto,
    bounds: InterfaceRect,
) -> Result<(), String> {
    let camera = world
        .query_filtered::<Entity, With<InterfaceCamera>>()
        .single(world)
        .map_err(|_| "Interface camera unavailable")?;
    let (x, top, w, h) = (
        bounds.x as f32,
        bounds.y as f32,
        bounds.width as f32,
        bounds.height as f32,
    );
    let theme = crate::native_viewport::ui::theme(world);
    let mut background = chrome::rect(x, top, w, h);
    background.border = UiRect::all(px(1.));
    background.border_radius = BorderRadius::all(px(12.));
    widgets.panel(
        world,
        camera,
        "joint-background",
        background,
        theme.panel.with_alpha(1.),
        41,
    );
    if let Some(entity) = widgets.entity("joint-background") {
        world
            .entity_mut(entity)
            .insert(BorderColor::all(theme.accent));
    }
    let header_h = if h < 245. { 70. } else { 80. };
    let mut header = chrome::rect(x + 1., top + 1., w - 2., header_h - 1.);
    header.border_radius = BorderRadius::px(11., 11., 0., 0.);
    widgets.panel(world, camera, "joint-header", header, theme.header, 42);
    let mut footer_bounds = chrome::rect(x + 1., top + h - 44., w - 2., 43.);
    footer_bounds.border_radius = BorderRadius::px(0., 0., 11., 11.);
    widgets.panel(
        world,
        camera,
        "joint-footer",
        footer_bounds,
        theme.header,
        42,
    );
    widgets.glyph(
        (world, camera),
        "joint-title-icon",
        chrome::rect(x + 12., top + 15., 16., 16.),
        Icon::Joint,
        theme.accent,
        43,
    );
    let mut p = Paint {
        world,
        widgets,
        camera,
        x,
        top,
        bottom: top + h,
        width: w,
        scroll: 0.,
        id: e.id,
    };
    p.text(
        "title",
        if w < 314. {
            "Joint"
        } else if e.form.original.is_some() {
            "Edit joint"
        } else {
            "Create joint"
        },
        (36., 10., (w - 240.).max(66.), 24.),
        12.,
    );
    p.button(
        ("close", "Close joint editor", Some("×")),
        Action::Cancel,
        (w - 36., 6., 28., 28.),
        ValueField::None,
        None,
        false,
    )?;
    let mut help = InterfaceControl::button("assembly/joints", "Joint editor help");
    help.disabled = worker::busy(p.world);
    let full = w >= 314.;
    p.widgets.button(
        p.world,
        p.camera,
        "joint-help",
        help,
        Some(if full { "Help" } else { "?" }),
        NativeCommand::File(files::FileCommand::ScriptPreview(
            files::TutorPreviewAction::panel_help("assembly_joint"),
        )),
        chrome::rect(
            x + w - if full { 207. } else { 170. },
            top + 6.,
            if full { 64. } else { 28. },
            28.,
        ),
        full.then_some(Icon::Book),
        44,
    )?;
    let footer = h - 37.;
    p.button(
        ("cancel", "Cancel joint", Some("Cancel")),
        Action::Cancel,
        (w - 192., footer, 78., 28.),
        ValueField::None,
        None,
        false,
    )?;
    let invalid = e.form.request(a).err();
    let disabled = invalid.is_some() || e.error.is_some();
    p.button(
        ("gap", "Check joint gap", Some("Check gap")),
        Action::CheckGap,
        (w - 138., 6., 94., 28.),
        ValueField::None,
        None,
        disabled || e.form.original.as_ref().is_some_and(|j| !j.enabled),
    )?;
    p.text(
        "status",
        &gap_line(e, invalid.as_deref()),
        (12., 39., w - 24., header_h - 40.),
        11.,
    );
    if e.max_scroll > 0. && w >= 326. {
        let back = e.scroll >= e.offsets.min(e.max_scroll) - 2.;
        let label = if back { "Picks" } else { "Offsets" };
        p.button(
            (
                "jump",
                if back {
                    "Show joint connectors"
                } else {
                    "Show joint offsets"
                },
                Some(label),
            ),
            Action::Jump,
            (65., footer, w - 261., 28.),
            ValueField::None,
            None,
            false,
        )?;
    }
    let apply = p.button(
        (
            "apply",
            "Apply joint",
            Some(if e.form.original.is_some() {
                "Save joint"
            } else {
                "Create joint"
            }),
        ),
        Action::Apply,
        (w - 106., footer, 94., 28.),
        ValueField::None,
        None,
        invalid.is_some() || e.error.is_some(),
    )?;
    if apply != Entity::PLACEHOLDER {
        interface_shell::primary_button(p.world, apply);
    }
    for (key, label, action, offset, disabled) in [
        (
            "up",
            "Scroll joint up",
            Action::Scroll(-((h - header_h - 95.).clamp(40., 160.) as i32)),
            12.,
            e.scroll <= 0.,
        ),
        (
            "down",
            "Scroll joint down",
            Action::Scroll((h - header_h - 95.).clamp(40., 160.) as i32),
            38.,
            e.scroll >= e.max_scroll,
        ),
    ] {
        if e.max_scroll > 0. {
            p.button(
                (key, label, Some(if key == "up" { "↑" } else { "↓" })),
                action,
                (offset, footer, 24., 28.),
                ValueField::None,
                None,
                disabled,
            )?;
        }
    }
    p.top += header_h;
    p.bottom -= 44.;
    p.scroll = e.scroll;
    let mut y = 10.;
    p.card("hint-card", 12., y, w - 24., 84., true);
    p.text(
        "hint-title",
        if e.pick.is_some() {
            "Pick a connector"
        } else {
            "Where is zero?"
        },
        (22., y + 9., w - 80., 18.),
        11.,
    );
    p.text(
        "hint-count",
        &format!("{}/2", e.form.connectors.iter().flatten().count()),
        (w - 46., y + 9., 28., 18.),
        10.,
    );
    p.text("hint",
        if e.pick.is_some() {"Pick a flat face, cylinder or circular edge on each of two different instances in the same assembly."}else{"Offset starts at the connectors. At zero, will the solids touch? Look at the blue and orange marks, then check the gap."},
        (22., y + 29., w - 44., 48.),
        11.);
    y += 96.;
    let cw = (w - 32.) * 0.5;
    for i in 0..2 {
        let label = format!("Connector {}", ["A", "B"][i]);
        p.text(
            &format!("connector-{i}-label"),
            &label.to_uppercase(),
            (12. + i as f32 * (cw + 8.), y, cw, 18.),
            10.,
        );
        let caption = e.form.connectors[i]
            .as_ref()
            .map_or("Pick connector", |c| c.label.as_str());
        let entity = p.button(
            (
                &format!("connector-{i}"),
                &format!("Pick {label}"),
                Some(caption),
            ),
            Action::Pick(i),
            (12. + i as f32 * (cw + 8.), y + 20., cw, 36.),
            ValueField::None,
            Some(e.pick == Some(i)),
            false,
        )?;
        if entity != Entity::PLACEHOLDER {
            interface_shell::caption_size(p.world, entity, 11.);
        }
    }
    y += 66.;
    p.button(
        ("clear", "Clear joint connectors", Some("Clear selection")),
        Action::Clear,
        (12., y, 118., 28.),
        ValueField::None,
        None,
        false,
    )?;
    y += 40.;
    if e.form.connectors.iter().all(Option::is_some) {
        p.label("fixed-label", "FIXED COMPONENT", y);
        y += 20.;
        for i in 0..2 {
            let entity = p.button(
                (
                    &format!("fixed-{i}"),
                    &format!("Fix connector {}", ["A", "B"][i]),
                    e.form.connectors[i].as_ref().map(|c| c.label.as_str()),
                ),
                Action::Ground(i),
                (12. + i as f32 * (cw + 8.), y, cw, 38.),
                ValueField::None,
                Some(e.form.fixed == Some(i)),
                false,
            )?;
            if entity != Entity::PLACEHOLDER {
                interface_shell::radio_card(p.world, entity, p.camera, e.form.fixed == Some(i));
            }
        }
        y += 44.;
        p.text(
            "ground-hint",
            if e.form.fixed.is_none() {
                "The existing fixed component is preserved."
            } else {
                "The fixed component stays in place when the joint solves."
            },
            (12., y, w - 24., 32.),
            10.,
        );
        y += 40.;
    }
    p.label("name-label", "NAME", y);
    y += 20.;
    p.input(
        "name",
        "Joint name",
        &e.form.name,
        form::Field::Name,
        (12., y, w - 24.),
    )?;
    y += 42.;
    p.label("kind-label", "JOINT TYPE", y);
    y += 20.;
    let value = form::KINDS
        .iter()
        .find(|(k, _, _)| *k == e.form.kind)
        .unwrap()
        .1;
    p.button(
        ("kind", "Joint type", None),
        Action::Field(form::Field::Kind),
        (12., y, w - 24., 32.),
        ValueField::Choice {
            value: value.into(),
            options: form::KINDS
                .iter()
                .map(|(_, v, l)| ChoiceOption {
                    value: (*v).into(),
                    label: (*l).into(),
                    disabled: false,
                })
                .collect(),
        },
        Some(e.choice),
        false,
    )?;
    y += 38.;
    if e.choice {
        for (i, (kind, _, label)) in form::KINDS.iter().enumerate() {
            p.button(
                (
                    &format!("kind-{i}"),
                    &format!("Joint type {label}"),
                    Some(label),
                ),
                Action::ChooseKind(i),
                (12., y, w - 24., 28.),
                ValueField::None,
                Some(*kind == e.form.kind),
                false,
            )?;
            y += 30.;
        }
    }
    use limo_cad_sketch::JointKindDto;
    let help = match e.form.kind {
        JointKindDto::Rigid => "Locks every relative degree of freedom.",
        JointKindDto::Revolute => "Allows rotation around the connector axis.",
        JointKindDto::Slider => "Allows travel along the connector axis.",
        JointKindDto::Cylindrical => "Allows rotation and travel along one axis.",
        JointKindDto::Planar => "Allows two in-plane translations and one rotation.",
        JointKindDto::Ball => "Allows three rotations around a common origin.",
        JointKindDto::PinSlot => "Allows a pin to rotate and slide along a slot.",
        JointKindDto::Screw => "Couples rotation to axial travel using the thread pitch.",
        JointKindDto::Universal => "Allows two rotations around perpendicular axes.",
    };
    p.text("kind-help", help, (12., y, w - 24., 28.), 10.);
    y += 34.;
    e.offsets = y;
    for (index, title) in e.form.axes() {
        let coord = &e.form.coordinates[index];
        y += 4.;
        let unit = if matches!(index, 1 | 4) {
            match e.form.units {
                UnitSystem::Mm => "mm",
                UnitSystem::Cm => "cm",
                UnitSystem::In => "in",
            }
        } else {
            "deg"
        };
        p.text(
            &format!("offset-{index}-label"),
            &format!("{title} offset ({unit})"),
            (12., y, w - 24., 18.),
            12.,
        );
        y += 20.;
        p.input(
            &format!("coordinate-{index}"),
            &format!("{title} offset"),
            coord.values[0].text(),
            form::Field::Coordinate(index, 0),
            (12., y, w - 24.),
        )?;
        y += 36.;
        p.button(
            (
                &format!("limit-{index}"),
                &format!("Limit {title}"),
                Some("Limit motion"),
            ),
            Action::Field(form::Field::Limited(index)),
            (12., y, w - 24., 28.),
            ValueField::Toggle(coord.limited),
            None,
            false,
        )?;
        y += 34.;
        if coord.limited {
            for j in 1..3 {
                let label = if j == 1 { "Minimum" } else { "Maximum" };
                let x = 12. + (j - 1) as f32 * (cw + 8.);
                p.text(
                    &format!("limit-{index}-{j}-label"),
                    label,
                    (x, y, cw, 18.),
                    10.,
                );
                p.input(
                    &format!("limit-{index}-{j}"),
                    &format!("{title} {label}"),
                    coord.values[j].text(),
                    form::Field::Coordinate(index, j),
                    (x, y + 20., cw),
                )?;
            }
            y += 62.;
            if matches!(e.form.kind, JointKindDto::Revolute | JointKindDto::Slider) {
                let width = (w - 36.) / 3.;
                let stops = coord.stops(e.form.units);
                for (position, caption) in ["Try min", "Halfway", "Try max"].into_iter().enumerate()
                {
                    p.button(
                        (
                            &format!("stop-{index}-{position}"),
                            &format!("{caption} · {title}"),
                            Some(caption),
                        ),
                        Action::TryStop(index, position),
                        (12. + (width + 6.) * position as f32, y, width, 30.),
                        ValueField::None,
                        None,
                        stops.is_none(),
                    )?;
                }
                y += 36.;
            }
        }
    }
    if e.form.kind == limo_cad_sketch::JointKindDto::Screw {
        p.label("pitch-label", "SCREW PITCH · DISTANCE PER REVOLUTION", y);
        y += 20.;
        p.input(
            "pitch",
            "Screw pitch",
            e.form.pitch.text(),
            form::Field::Pitch,
            (12., y, w - 24.),
        )?;
        y += 42.;
    }
    p.button(
        ("orientation", "Connector orientation", None),
        Action::Orientation,
        (12., y, w - 24., 30.),
        ValueField::None,
        Some(e.orientation),
        false,
    )?;
    y += 36.;
    if e.orientation {
        for i in 0..2 {
            let x = 12. + i as f32 * (cw + 8.);
            let label = format!("Connector {} twist", ["A", "B"][i]);
            p.text(
                &format!("twist-{i}-label"),
                &format!("{label} (deg)"),
                (x, y, cw, 18.),
                10.,
            );
            p.input(
                &format!("twist-{i}"),
                &label,
                e.form.twists[i].text(),
                form::Field::Twist(i),
                (x, y + 20., cw),
            )?;
        }
        y += 62.;
    }
    p.button(
        ("flip", "Flip joint direction", Some("Flip direction")),
        Action::Field(form::Field::Flipped),
        (12., y, w - 24., 28.),
        ValueField::Toggle(e.form.flipped),
        None,
        false,
    )?;
    y += 34.;
    p.text("preview-note",
        "Check gap tests one pose. To look for trouble between stops, use Assembly → Inspect → Swept study with a motion study.",
        (12., y, w-24., 45.),
        10.);
    y += 51.;
    if let Some(error) = e
        .error
        .as_ref()
        .or(invalid.as_ref())
        .or_else(|| e.gap.as_ref().and_then(|r| r.as_ref().err()))
    {
        p.text("error", error, (12., y, w - 24., 44.), 11.);
        y += 50.;
    }
    e.max_scroll = (y - (h - header_h - 44.)).max(0.);
    e.scroll = e.scroll.min(e.max_scroll);
    Ok(())
}
