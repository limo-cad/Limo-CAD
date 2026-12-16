//! Session-only teaching order. Sheet identity never depends on its position.
use super::*;

#[derive(serde::Deserialize)]
struct Pathway {
    question: String,
    prompts: [String; 3],
    sheets: Vec<String>,
}

static PATHS: LazyLock<Vec<Pathway>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/workshop-paths.json"
    )))
    .expect("embedded workshop paths")
});

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Browse {
    Questions,
    All,
    Choose(usize),
    Prompt(usize),
    Raise(usize),
    Reset,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Menu {
    #[default]
    All,
    Questions,
    Path(usize),
}

#[derive(Default)]
pub(super) struct Plans {
    menu: Menu,
    pub(super) prompt: usize,
    orders: BTreeMap<usize, Vec<usize>>,
    book_position: usize,
}

impl Plans {
    fn order(&self) -> Option<&[usize]> {
        let Menu::Path(p) = self.menu else {
            return None;
        };
        self.orders.get(&p).map(Vec::as_slice)
    }

    // Freeze all pages, including rows outside the current scroll window.
    pub(super) fn packet(&self) -> Result<Vec<&'static Sheet>, String> {
        self.order()
            .filter(|ids| !ids.is_empty())
            .ok_or("Choose a question first.")?
            .iter()
            .map(|&i| sheet(i))
            .collect()
    }
    pub(super) fn position(&self, id: usize) -> usize {
        self.order()
            .and_then(|row| row.iter().position(|&s| s == id))
            .unwrap_or(id)
    }

    pub(super) fn neighbors(&self, id: usize) -> (Option<usize>, Option<usize>) {
        let at = self.position(id);
        let lookup = |i: usize| match self.order() {
            Some(row) => row.get(i).copied(),
            None => (i < SHEETS.len()).then_some(i),
        };
        (at.checked_sub(1).and_then(lookup), lookup(at + 1))
    }

    pub(super) fn choose(&mut self, cmd: Browse, index: usize) -> Result<usize, String> {
        let reset_order = |p: usize| -> Result<Vec<usize>, String> {
            PATHS
                .get(p)
                .ok_or("Choose a question")?
                .sheets
                .iter()
                .map(|key| {
                    SHEETS
                        .iter()
                        .position(|sheet| sheet.key == key)
                        .ok_or_else(|| format!("Missing worksheet {key}"))
                })
                .collect()
        };
        match cmd {
            Browse::All => {
                self.menu = Menu::All;
                Ok(self.book_position)
            }
            Browse::Questions => {
                let last = match self.menu {
                    Menu::All => {
                        self.book_position = index;
                        0
                    }
                    Menu::Path(p) => p,
                    Menu::Questions => index,
                };
                self.menu = Menu::Questions;
                Ok(last)
            }
            Browse::Choose(p) if self.menu == Menu::Questions => {
                if let std::collections::btree_map::Entry::Vacant(slot) = self.orders.entry(p) {
                    slot.insert(reset_order(p)?);
                }
                self.menu = Menu::Path(p);
                Ok(0)
            }
            _ => {
                let Menu::Path(p) = self.menu else {
                    return Err("Choose a question first".into());
                };
                match cmd {
                    Browse::Prompt(n) if n < 3 => {
                        self.prompt = n;
                        Ok(index)
                    }
                    Browse::Reset => {
                        self.orders.insert(p, reset_order(p)?);
                        Ok(0)
                    }
                    Browse::Raise(id) => {
                        let row = self.orders.get_mut(&p).ok_or("Reopen the plan")?;
                        let from = row
                            .iter()
                            .position(|&s| s == id)
                            .filter(|&i| i > 0)
                            .ok_or("Choose a later sheet")?;
                        row.swap(from, from - 1);
                        Ok(from - 1)
                    }
                    _ => Err("Return to the question list".into()),
                }
            }
        }
    }
}

pub(super) fn escape(world: &World) -> Choice {
    match world.get_resource::<Library>().map(|l| l.plans.menu) {
        Some(Menu::Questions) => Choice::Browse(Browse::All),
        Some(Menu::Path(_)) => Choice::Browse(Browse::Questions),
        _ => Choice::Guides,
    }
}

pub(super) fn active(world: &World) -> bool {
    world
        .get_resource::<Library>()
        .is_some_and(|l| l.plans.menu != Menu::All)
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    card: &card::Card,
    index: usize,
    available: f32,
    theme: ViewportUiTheme,
) -> Result<(), String> {
    let plans = &world.resource::<Library>().plans;
    let prompt = plans.prompt;
    let path = match plans.menu {
        Menu::Path(p) => Some(&PATHS[p]),
        _ => None,
    };
    let order = plans.order().unwrap_or_default().to_vec();
    let len = if path.is_some() {
        order.len()
    } else {
        PATHS.len()
    };
    let x = card.x + 14.;
    let y = card.y + card::navigation_height(world) + 44.;
    let w = card.width - 28.;
    let compact = w < 355.;
    let intro = if path.is_some() {
        if compact {
            104.
        } else {
            90.
        }
    } else {
        28.
    };
    // Fit the entire short list before sending one last choice to another page.
    let save_height = if path.is_some() { 34. } else { 0. };
    let space = available - 125. - intro - save_height;
    let pitch = (space / len as f32).floor().clamp(34., 40.);
    let rows = ((space / pitch).floor() as usize).clamp(1, len);
    let index = index.min(len - 1);
    let start = index / rows * rows;
    let end = (start + rows).min(len);
    let foot = y + intro + pitch * (end - start) as f32 + 6.;
    let height = foot - card.y + 70. + save_height;
    directory::remember_list(
        world,
        directory::Library::Workshop,
        [card.x, card.y, card.width, height],
        rows,
        start,
        len,
    );
    card.paint(
        world,
        camera,
        widgets,
        "plan",
        height,
        path.map_or("Start with a question", |p| p.question.as_str()),
        theme,
    )?;
    if let Some(path) = path {
        let slot = (w + 4.) / 3.;
        for (i, name) in ["Point", "Predict", "Stretch"].into_iter().enumerate() {
            button(
                world,
                widgets,
                camera,
                name,
                Choice::Browse(Browse::Prompt(i)),
                rect(x + i as f32 * slot, y, slot - 4., 28.),
            )?;
        }
        widgets.text(
            world,
            camera,
            "path-prompt",
            rect(x + 4., y + 35., w - 8., intro - 36.),
            &path.prompts[prompt],
            13.,
            61,
        );
    } else {
        widgets.colored_text(
            world,
            camera,
            "path-question",
            rect(x, y, w, 24.),
            if compact {
                "Pick a plan to rearrange."
            } else {
                "Pick a plan. You can change the order."
            },
            13.,
            61,
            theme.mute,
        );
    }
    let mut focus = None;
    for i in start..end {
        let top = y + intro + (i - start) as f32 * pitch;
        let control = if path.is_some() {
            let id = order[i];
            let slot = if compact { 46. } else { 76. };
            let row = button(
                world,
                widgets,
                camera,
                SHEETS[id].title(),
                Choice::Sheet(id),
                rect(x, top, w - slot - 4., pitch - 3.),
            )?;
            if i > 0 {
                button(
                    world,
                    widgets,
                    camera,
                    if compact { "Up" } else { "Move up" },
                    Choice::Browse(Browse::Raise(id)),
                    rect(x + w - slot, top, slot, pitch - 3.),
                )?;
            }
            row
        } else {
            button(
                world,
                widgets,
                camera,
                &PATHS[i].question,
                Choice::Browse(Browse::Choose(i)),
                rect(x, top, w, pitch - 3.),
            )?
        };
        if i == index {
            focus = Some(control);
        }
    }
    card::divider(world, camera, widgets, "path-bottom", x, foot - 5., w);
    if start > 0 {
        button(
            world,
            widgets,
            camera,
            "Earlier",
            Choice::Contents(start - 1),
            rect(x, foot, 78., 26.),
        )?;
    }
    if end < len {
        button(
            world,
            widgets,
            camera,
            "Later",
            Choice::Contents(end),
            rect(x + w - 78., foot, 78., 26.),
        )?;
    }
    widgets.text(
        world,
        camera,
        "path-range",
        rect(x + w * 0.5 - 32., foot + 5., 80., 22.),
        &format!("{}–{} of {}", start + 1, end, len),
        12.,
        61,
    );
    if path.is_some() {
        let slot = (w + 4.) / 3.;
        for (i, (label, action)) in [
            ("Questions", Browse::Questions),
            ("Reset order", Browse::Reset),
            ("All sheets", Browse::All),
        ]
        .into_iter()
        .enumerate()
        {
            button(
                world,
                widgets,
                camera,
                label,
                Choice::Browse(action),
                rect(x + i as f32 * slot, foot + 29., slot - 4., 28.),
            )?;
        }
        let label = format!("Save {len} sheets");
        let save = button(
            world,
            widgets,
            camera,
            &label,
            Choice::SavePlan,
            rect(x, foot + 62., 117., 28.),
        )?;
        interface_shell::caption_size(world, save, 12.);
        let note = world.resource::<Library>().message.clone();
        let msg = if note.is_empty() {
            "PDF in this order"
        } else {
            &note
        };
        widgets.colored_text(
            world,
            camera,
            "plan-save-note",
            rect(x + 124., foot + 61., w - 124., 32.),
            msg,
            11.,
            61,
            theme.mute,
        );
    } else {
        button(
            world,
            widgets,
            camera,
            "All sheets",
            Choice::Browse(Browse::All),
            rect(x, foot + 29., w, 28.),
        )?;
    }
    if let Some(entity) = focus {
        feature::focus_control(world, entity);
    }
    Ok(())
}
