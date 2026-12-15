//! Compare predictions before opening any result in Measure. Trying a
//! different swap changes just this paper card and awards no credit.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Question {
    left: String,
    right: String,
    ask: String,
}

#[derive(Deserialize)]
struct Cards {
    first: Question,
    later: Question,
    equal: String,
    different: String,
    pass: String,
    catch: String,
    again: String,
}
static CARDS: LazyLock<Cards> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/swap-cards.json"
    )))
    .expect("C3d predictions")
});

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let choice = world.resource::<Library>().pad;
    let c = &*CARDS;
    let q = if step == 0 { &c.first } else { &c.later };
    let (pair, passes) = measure::swap_predictions(step == 4, choice);
    let theme = native_viewport::ui::theme(world);
    for (i, label) in [&q.left, &q.right].into_iter().enumerate() {
        let top = y + 23. * i as f32;
        widgets.text(
            world,
            camera,
            &format!("swap-idea-{i}"),
            rect(x, top, w - 115., 22.),
            label,
            12.,
            61,
        );
        let result = if choice == 0 {
            "?".into()
        } else {
            let name = if passes[i] { &c.pass } else { &c.catch };
            format!("{pair}  ·  {name}")
        };
        widgets.colored_text(
            world,
            camera,
            &format!("swap-predict-{i}"),
            rect(x + w - 110., top, 110., 22.),
            &result,
            12.,
            61,
            theme.ink,
        );
        if choice != 0 {
            card::emphasize(world, widgets, &format!("swap-predict-{i}"));
        }
    }
    let next = if choice == 0 {
        &q.ask
    } else if passes[0] == passes[1] {
        &c.equal
    } else {
        &c.different
    };
    widgets.text(
        world,
        camera,
        "swap-question",
        rect(x, y + 49., w, 30.),
        next,
        12.,
        61,
    );
    let col = (w + 4.) / 4.;
    for (j, n) in [1, 2, 3, 0].into_iter().enumerate() {
        let label = if n == 0 {
            c.again.as_str()
        } else {
            measure::swap_predictions(step == 4, n).0
        };
        let e = button(
            world,
            widgets,
            camera,
            label,
            Choice::Pad(sheet, step, n),
            rect(x + col * j as f32, y + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    Ok(())
}
