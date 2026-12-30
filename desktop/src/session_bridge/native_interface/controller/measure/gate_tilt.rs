//! Roll about the chosen travel axis in free space, then hold that angle.
//! Maximize the smaller of the two full gaps on the 91 displayed settings.
//! A miss on this dial does not rule out intermediate angles.
use super::*;
use inside::{Pose, Turn};

pub(super) fn search(pass: Pass) -> Pose {
    let mut winner = Pose::Hold {
        half_degrees: 0,
        searched: true,
    };
    let mut spare = pass.limit();
    for degrees in 1..=90 {
        let next = Pose::Hold {
            half_degrees: 2 * degrees,
            searched: true,
        };
        let [a, b] = next.check(pass).room;
        if a.min(b) > spare {
            winner = next;
            spare = a.min(b);
        }
    }
    winner
}

pub(super) fn reading(pass: Pass, turn: Turn) -> String {
    let [w, h] = pass.opening.map(fit::number);
    let [a, b] = turn.span.map(fit::number);
    let [x, y] = turn.room.map(margin);
    let step = if turn.held == Some(true) {
        "Best whole degree"
    } else {
        "Hold"
    };
    format!(
        "{step} {}° along {} · Gate {w} × {h} mm\nWidth {a} mm · {x}\nHeight {b} mm · {y}",
        fit::number(turn.angle.to_degrees()),
        pass.along
    )
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
    pass: Pass,
    pose: Pose,
) -> Result<(), String> {
    let Pose::Hold {
        half_degrees,
        searched,
    } = pose
    else {
        return Err("Start with Tilt".into());
    };
    let degrees = fit::number(f64::from(half_degrees) * 0.5);
    let turn = pose.check(pass);
    let gate = state.gate.as_ref().ok_or("Open Gate first")?;
    let [across, up] = gate.axes().map(|i| AXES[i]);
    let [width, height] = pass.opening.map(fit::number);
    let [a, b] = pass.body.map(fit::number);
    let widgets = &mut state.widgets;
    let command = |action| NativeCommand::Measure(state.generation, Command::Gate(action));
    let z = MEASURE_CONTENT;
    let inner = w - 20.;
    let left = x + 10.;
    let font = if w < 250. { 11. } else { 12. };
    let area = |dx, dy, w, h| chrome::rect(left + dx, y + dy, w, h);
    let info = format!(
        "Travel {} · Gate {width} × {height} mm\nStart   {across} {a} × {up} {b} mm",
        pass.along
    );
    widgets.text(
        world,
        camera,
        "tilt-start",
        area(0., 39., inner, 35.),
        &info,
        font,
        z,
    );
    let rows = h - 66.;
    let space = (rows - 132.).clamp(35., 220.);
    draw_frame(
        world,
        widgets,
        camera,
        [left, y + 75., inner, space],
        Frame {
            body: pass.body,
            opening: Some(pass.opening),
            turn: Some(turn),
        },
        z,
    );
    let [dx, dy] = turn.room.map(margin);
    let action = if searched {
        "Best 1° step"
    } else {
        "Hold before entry"
    };
    let answer = format!("{action}   {degrees}°\nWidth   {dx}\nHeight  {dy}");
    widgets.text(
        world,
        camera,
        "tilt-result",
        area(0., rows - 53., inner, 52.),
        &answer,
        font,
        z,
    );
    let mut push = |key: &str,
                    label: String,
                    caption: &str,
                    act: Action,
                    cell: [f32; 3],
                    disabled|
     -> Result<(), String> {
        let mut ctrl = InterfaceControl::button("solid/measure", label);
        ctrl.disabled = disabled;
        let [start, top, len] = cell;
        let node = Node {
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(5.)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(start, top, len, 26.)
        };
        let e = widgets.button(
            world,
            camera,
            key,
            ctrl,
            Some(caption),
            command(act),
            node,
            None,
            z,
        )?;
        interface_shell::caption_size(world, e, font);
        Ok(())
    };
    let col = (inner + 4.) / 4.;
    for (i, (step, caption)) in [(-10, "−5°"), (-1, "−0.5°"), (1, "+0.5°"), (10, "+5°")]
        .into_iter()
        .enumerate()
    {
        let n = i16::from(half_degrees) + step;
        let disabled = !(0..=180).contains(&n);
        push(
            &format!("tilt-nudge-{i}"),
            format!("Change entry angle by {:+} degrees", f64::from(step) / 2.),
            caption,
            Action::Inside(Some(Pose::Hold {
                half_degrees: n.clamp(0, 180) as u8,
                searched: false,
            })),
            [col * i as f32, rows, col - 4.],
            disabled,
        )?;
    }
    push(
        "tilt-search",
        "Compare whole degrees from 0 to 90".into(),
        "Best 1° step",
        Action::SearchAngles,
        [0., rows + 30., 2. * col - 4.],
        false,
    )?;
    push(
        "tilt-back",
        "Back to six straight passes".into(),
        "Back to six",
        Action::Compare,
        [2. * col, rows + 30., 2. * col - 4.],
        false,
    )
}
