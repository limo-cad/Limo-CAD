//! Check a vertically guided, level foot on a bored disk. The high point
//! sweeps from -e to +e relative to the fixed axle. Outside the foot the
//! nearest endpoint can still meet the rim, at a different height.
use super::*;
use limo_cad_interface::ControlInput;
const EPS: f64 = 1e-6;
#[path = "cam_bore.rs"]
pub(in super::super) mod bore;

#[derive(Default)]
pub(in super::super) struct Draft {
    fields: [String; 2],
    applied: bool,
    trial: Option<bore::Trial>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Width,
    Shift,
    Check,
    Back,
    Start,
    Advance,
    Worst,
    Center,
    Bore,
    Offset,
    Compare,
}

#[derive(Clone, Copy)]
pub(crate) struct Contact {
    pub shift: f64,
    pub width: f64,
    pub reach: f64,
    pub allowance: f64,
    pub limit: f64,
    pub angle: u16,
    pub height: Option<f64>,
    radius: f64,
    cx: f64,
    cy: f64,
    point: f64,
}

impl Draft {
    fn sizes(&self) -> Option<[f64; 2]> {
        let width = fit::dimension(&self.fields[0]).filter(|v| *v > 0.)?;
        let raw = self.fields[1].trim();
        let shift = if raw.is_empty() {
            0.
        } else if let Some(neg) = raw.strip_prefix('-') {
            -fit::dimension(neg)?
        } else {
            fit::dimension(raw.strip_prefix('+').unwrap_or(raw))?
        };
        Some([width, shift])
    }
}

pub(in super::super) fn active(state: &State) -> bool {
    state.cam.as_ref().is_some_and(|c| c.foot_open) && eligible(state)
}

pub(in super::super) fn checked(state: &State) -> bool {
    state
        .cam
        .as_ref()
        .is_some_and(|c| c.foot_open && c.foot.applied && c.foot.trial.is_none())
}

pub(in super::super) fn contact(state: &State) -> Option<Contact> {
    if !checked(state) || !active(state) {
        return None;
    }
    let rim = state.rim?;
    let cam = state.cam.as_ref()?;
    let [width, shift] = cam.foot.sizes()?;
    let angle = u16::from(cam.step) * 45;
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    let cx = rim.offset * sin;
    let cy = -rim.offset * cos;
    let half = 0.5 * width;
    let point = cx.clamp(shift - half, shift + half);
    let miss = (cx - point).abs();
    let radius = rim.outer;
    // At a side tangent there is no upward normal. Do not claim support.
    let height = (miss + EPS < radius).then(|| cy + ((radius - miss) * (radius + miss)).sqrt());
    Some(Contact {
        width,
        shift,
        angle,
        cx,
        cy,
        point,
        radius,
        height,
        reach: rim.offset,
        allowance: half - (shift - cx).abs(),
        limit: half - (shift.abs() + rim.offset),
    })
}

impl Contact {
    pub fn position(&self) -> &'static str {
        if self.height.is_none() {
            "foot_unsupported"
        } else if self.allowance < -EPS {
            "foot_corner"
        } else if self.allowance <= EPS {
            "foot_end"
        } else {
            "foot_top"
        }
    }
    pub fn full(&self) -> &'static str {
        if self.limit > EPS {
            "foot_covers"
        } else if self.limit >= -EPS {
            "foot_limit"
        } else {
            "foot_short"
        }
    }
    fn reading(&self) -> String {
        let spot = match self.position() {
            "foot_unsupported" => "No support",
            "foot_corner" => "On corner",
            "foot_end" => "At edge",
            _ => "On flat",
        };
        let now = self.height.map_or_else(
            || "Try Center, then Check".to_owned(),
            |y| format!("Height  {} mm", fit::number(y)),
        );
        let all = if self.limit > EPS {
            format!("At worst · {} mm spare", fit::number(self.limit))
        } else if self.limit >= -EPS {
            "Top reaches the edge".to_owned()
        } else {
            format!("At worst · {} mm past end", fit::number(-self.limit))
        };
        format!("{}° · {spot}\n{now}\n{all}", self.angle)
    }
}

pub(in super::super) fn act(
    state: &mut State,
    action: Action,
    input: &ControlInput,
) -> Result<Value, String> {
    if !active(state) {
        return Err("Open Foot from Cam lift".into());
    }
    let cam = state.cam.as_mut().ok_or("Open Cam lift")?;
    let draft = &mut cam.foot;
    let activate = crate::session_bridge::native_interface::is_activation(input);
    if let Some(trial) = draft.trial.as_mut() {
        if action == Action::Back && activate {
            draft.trial = None;
            state.generation = state.generation.saturating_add(1);
            return Ok(json!({"handled":true,"read_only":true}));
        }
        let result = bore::act(trial, action, input)?;
        if bore::checked(state) && !matches!(input, ControlInput::SetValue(_)) {
            state.generation = state.generation.saturating_add(1);
        }
        return Ok(result);
    }
    if matches!(action, Action::Width | Action::Shift) {
        if let ControlInput::SetValue(value) = input {
            let field = &mut draft.fields[usize::from(action == Action::Shift)];
            if field != value {
                field.clone_from(value);
                draft.applied = false;
            }
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if !matches!(input,ControlInput::Key(k) if k==&KeyChord::plain("Enter")) {
            return Ok(json!({"handled":false}));
        }
    } else if !activate {
        return Err("Activate a foot control".into());
    }
    match action {
        Action::Back => cam.foot_open = false,
        Action::Center => {
            draft.fields[1] = "0".to_owned();
            draft.applied = false;
        }
        Action::Width | Action::Shift | Action::Check => {
            draft
                .sizes()
                .ok_or("Use a positive width and a signed shift in millimeters")?;
            draft.applied = true;
        }
        _ if !draft.applied => return Err("Check the foot dimensions first".into()),
        Action::Bore => draft.trial = Some(bore::Trial::default()),
        Action::Compare | Action::Offset => return Err("Open Bore first".into()),
        Action::Start => cam.step = 0,
        Action::Advance => cam.step = cam.step % 8 + 1,
        Action::Worst => {
            let [_, shift] = draft.sizes().ok_or("Check the shift")?;
            cam.step = if shift > 0. { 6 } else { 2 };
        }
    }
    cam.visited |= 1 << cam.step;
    state.generation = state.generation.saturating_add(1);
    Ok(json!({"handled":true,"read_only":true}))
}

// Use one scale throughout the turn. The ring marks the actual tangent or
// corner, the small dot on the moving rim marks the top of the disk.
fn draw(world: &mut World, camera: Entity, state: &mut State, [x, y, w, h]: [f32; 4], c: Contact) {
    let theme = native_viewport::ui::theme(world);
    let z = MEASURE_CONTENT;
    let span = c.radius + c.reach;
    let extent = span.max(c.shift.abs() + c.width * 0.5);
    let k = (((w - 16.) as f64 * 0.5) / extent).min((h - 24.).max(8.) as f64 * 0.5 / span);
    let scale = |d: f64| (k * d) as f32;
    let at = |u: f64, v: f64| Vec2::new(x + w * 0.5 + scale(u), y + h * 0.5 + 3. - scale(v));
    let Some(rim) = state.rim else {
        return;
    };
    let mut dot = |name: &str, center: Vec2, r: f32, color, layer| {
        state.widgets.panel(
            world,
            camera,
            name,
            Node {
                border_radius: BorderRadius::all(px(r)),
                ..chrome::rect(center.x - r, center.y - r, r * 2., r * 2.)
            },
            color,
            z + layer,
        );
    };
    dot(
        "foot-disk",
        at(c.cx, c.cy),
        scale(c.radius),
        theme.accent,
        0,
    );
    dot(
        "foot-bore",
        at(0., 0.),
        scale(rim.inner),
        theme.panel.with_alpha(1.),
        1,
    );
    dot("foot-pivot", at(0., 0.), 2., theme.ink, 2);
    dot("foot-top", at(c.cx, c.cy + c.radius), 2.6, theme.ink, 2);
    if let Some(height) = c.height {
        dot("foot-contact", at(c.point, height), 5., theme.ink, 2);
        dot(
            "foot-center",
            at(c.point, height),
            2.5,
            theme.panel.with_alpha(1.),
            3,
        );
    }
    let left = at(c.shift - c.width * 0.5, c.height.unwrap_or(span));
    state.widgets.panel(
        world,
        camera,
        "foot-card",
        chrome::rect(left.x, left.y - 5., scale(c.width).max(1.), 5.),
        theme.ink,
        z + 1,
    );
}

// A magnified comparison along the foot. The dark mark travels with
// the disk's top. Its track shows all horizontal positions in one turn.
fn track(world: &mut World, camera: Entity, state: &mut State, [x, y, w]: [f32; 3], c: Contact) {
    let theme = native_viewport::ui::theme(world);
    let z = MEASURE_CONTENT;
    let (left, right) = (c.shift - c.width * 0.5, c.shift + c.width * 0.5);
    let lo = left.min(-c.reach);
    let hi = right.max(c.reach);
    let at = |u: f64| x + 43. + (w - 50.) * ((u - lo) / (hi - lo).max(f64::EPSILON)) as f32;
    for (name, label, dy, from, to, color) in [
        ("span", "Foot", 0., left, right, theme.ink),
        ("sweep", "Top", 16., -c.reach, c.reach, theme.accent),
    ] {
        state.widgets.text(
            world,
            camera,
            &format!("foot-{name}-name"),
            chrome::rect(x, y + dy, 40., 16.),
            label,
            11.,
            z,
        );
        state.widgets.panel(
            world,
            camera,
            &format!("foot-{name}"),
            chrome::rect(at(from), y + dy + 5., (at(to) - at(from)).max(1.), 5.),
            color,
            z,
        );
    }
    state.widgets.panel(
        world,
        camera,
        "foot-here",
        chrome::rect(at(c.cx) - 1., y + 11., 2., 19.),
        theme.ink,
        z + 1,
    );
}

pub(in super::super) fn caption(state: &State) -> Option<String> {
    if bore::active(state) {
        return bore::caption(state);
    }
    let d = &state.cam.as_ref()?.foot;
    if let Some(c) = contact(state) {
        return Some(format!(
            "Cam follower · Width {} mm · Shift {} mm\n{}",
            fit::number(c.width),
            fit::number(c.shift),
            c.reading()
        ));
    }
    Some(if d.sizes().is_some() {
        "Check the new dimensions.".to_owned()
    } else {
        "Enter a positive width. Use a minus sign for left.".to_owned()
    })
}

pub(in super::super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let z = MEASURE_CONTENT;
    if bore::active(state) {
        return bore::paint(world, camera, state, [x, y, w, h]);
    }
    let generation = state.generation;
    let inner = w - 20.;
    let size = if w < 252. { 11. } else { 12. };
    let draft = &state.cam.as_ref().ok_or("Open Foot first")?.foot;
    let valid = draft.sizes().is_some();
    let node = |dx, dy, width, height| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..chrome::rect(x + 10. + dx, y + dy, width, height)
    };
    let command = |action| NativeCommand::Measure(generation, Command::Foot(action));
    for (i, (caption, label, action)) in [
        ("Width (mm)", "Follower width in millimeters", Action::Width),
        (
            "Shift (mm)",
            "Follower center shift in millimeters, positive right",
            Action::Shift,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let dy = 40. + i as f32 * 30.;
        state.widgets.text(
            world,
            camera,
            &format!("cam-input-{i}"),
            chrome::rect(x + 10., y + dy + 5., 72., 21.),
            caption,
            size,
            z,
        );
        let mut control = InterfaceControl::button("solid/measure", label);
        control.field = ControlField::Text {
            value: draft.fields[i].clone(),
            read_only: false,
            selection: None,
        };
        control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
        state.widgets.button(
            world,
            camera,
            label,
            control,
            None,
            command(action),
            Node {
                padding: UiRect::axes(px(5.), px(3.)),
                ..node(74., dy, inner - 74., 26.)
            },
            None,
            z,
        )?;
    }
    let foot = h - 66.;
    let check = contact(state);
    let mut pos = 105.;
    let note = if let Some(c) = check {
        pos = foot - 53.;
        let mut room = pos - 102.;
        if room >= 106. {
            track(world, camera, state, [x + 10., y + pos - 36., inner], c);
            room -= 38.;
        }
        draw(world, camera, state, [x + 10., y + 101., inner, room], c);
        c.reading()
    } else if valid {
        "Will the top stay under the foot all the way around? Check, then turn by 45°.".to_owned()
    } else {
        "Enter a positive foot width.\nShift from the axle.\nLeft is negative.\nBlank stays centered.".to_owned()
    };
    state.widgets.text(
        world,
        camera,
        "cam-compare",
        chrome::rect(x + 10., y + pos, inner, foot - pos - 1.),
        &note,
        size,
        z,
    );
    let col = (inner - 8.) / 3.;
    for (i, (action, key, label)) in [
        (Action::Start, "Low", "Show the low pose"),
        (Action::Advance, "+45°", "Turn under the foot by 45 degrees"),
        (
            Action::Worst,
            "Farthest",
            "Move the top farthest from the foot center",
        ),
        (Action::Back, "Back", "Back to Cam lift"),
        (Action::Center, "Center", "Center the foot above the axle"),
        if check.is_some() {
            (
                Action::Bore,
                "Bore",
                "Compare a different cam bore position",
            )
        } else {
            (Action::Check, "Check", "Check follower dimensions")
        },
    ]
    .into_iter()
    .enumerate()
    {
        let mut control = InterfaceControl::button("solid/measure", label);
        control.disabled = match action {
            Action::Check => !valid,
            Action::Back | Action::Center => false,
            _ => check.is_none(),
        };
        let hit = state.widgets.button(
            world,
            camera,
            &format!("foot-{i}"),
            control,
            Some(key),
            command(action),
            node(
                (col + 4.) * (i % 3) as f32,
                foot + 30. * (i / 3) as f32,
                col,
                26.,
            ),
            None,
            z,
        )?;
        interface_shell::caption_size(world, hit, size);
    }
    Ok(())
}
