//! The book is read-only Help. Starting a CAD job still goes through the
//! usual script editor, draft guards and separate practice document.
use super::super::super::super::chrome::{self, rect};
use super::super::super::super::measure;
use super::super::super::printing;
use super::*;
use crate::native_print::Page;
use bevy::{
    asset::RenderAssetUsages as Usage,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[path = "corner.rs"]
mod corner;
#[path = "covers.rs"]
mod covers;
#[path = "delivery.rs"]
mod delivery;
#[path = "disks.rs"]
mod disks;
#[path = "growth.rs"]
mod growth;
#[path = "link_orders.rs"]
mod link_orders;
#[path = "pad.rs"]
mod pad;
#[path = "pin_sections.rs"]
mod pin_sections;
#[path = "plans.rs"]
mod plans;
#[path = "rim_search.rs"]
mod rim_search;
#[path = "rod_orders.rs"]
mod rod_orders;
#[path = "scan_times.rs"]
mod scan_times;
#[path = "shelves.rs"]
pub(super) mod shelves;
#[path = "swap_cards.rs"]
mod swap_cards;
#[path = "trays.rs"]
mod trays;
use plans::Browse;

#[path = "spares.rs"]
mod spares;
use kit::save_kit;

pub(super) fn open_stand(
    world: &mut World,
    owner: &DocumentContext,
    opened: impl FnOnce(&mut World) + Send + 'static,
) -> Result<Value, String> {
    open_workshop_copy(world, owner, "StepStand", opened)
}
use std::{collections::BTreeMap, sync::LazyLock};

// This is a reader, independent of the scored lesson and the print proof.
static STEPS: LazyLock<BTreeMap<String, [String; 6]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/workshop-steps.json"
    )))
    .expect("embedded workshop activities")
});
const STAGES: [&str; 6] = [
    "Predict",
    "Try in CAD",
    "Hint",
    "Show me · starter parts",
    "New problem",
    "Check the result",
];

const BOOK: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../assets/annie/learning/output/pdf/annie-workshop.pdf"
));

struct Sheet {
    key: &'static str,
    svg: &'static str,
    // Supplements print individually and have no page in the bound PDF.
    page: Option<u8>,
    recipe: Option<&'static str>,
}
macro_rules! sheet {
    ($id:literal, $page:literal, $recipe:expr) => {
        sheet!($id, Some($page), $recipe)
    };
    ($id:literal, $page:expr, $recipe:expr) => {
        Sheet {
            key: $id,
            page: $page,
            recipe: $recipe,
            svg: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../assets/annie/learning/sheets/",
                $id,
                ".svg"
            )),
        }
    };
}
static SHEETS: &[Sheet] = &[
    sheet!("A1", 2, Some("annie-look-around")),
    sheet!("A2", 3, Some("annie-select")),
    sheet!("A2c", None, None),
    sheet!("A2d", None, None),
    sheet!("A2e", None, None),
    sheet!("A2f", None, None),
    sheet!("A2g", None, None),
    sheet!("A2h", None, None),
    sheet!("A2i", None, None),
    sheet!("A2j", None, None),
    sheet!("A2k", None, None),
    sheet!("A2l", None, None),
    sheet!("A2m", None, None),
    sheet!("A2n", None, None),
    sheet!("B1", 4, Some("annie-first-design")),
    sheet!("B2", 5, Some("annie-lid")),
    sheet!("B2b", None, Some("annie-shelf")),
    sheet!("B2c", None, None),
    sheet!("B2d", None, None),
    sheet!("B2e", None, None),
    sheet!("B3", 6, Some("annie-hole-size")),
    sheet!("B4", 7, Some("annie-rim")),
    sheet!("B5", 8, Some("annie-history")),
    sheet!("B5b", None, None),
    sheet!("B5c", None, None),
    sheet!("B5d", None, None),
    sheet!("B5e", None, None),
    sheet!("B5f", None, None),
    sheet!("B5g", None, None),
    sheet!("B5h", None, Some("fillet-basics")),
    sheet!("B5i", None, Some("step-stand")),
    sheet!("B5j", None, None),
    sheet!("B5k", None, None),
    sheet!("C1", 9, Some("annie-print-fit")),
    sheet!("C1b", None, None),
    sheet!("C2", 10, Some("annie-wheel")),
    sheet!("C2b", None, None),
    sheet!("C2c", None, None),
    sheet!("C2d", None, None),
    sheet!("C2e", None, None),
    sheet!("C2f", None, None),
    sheet!("C2g", None, None),
    sheet!("C3", 11, Some("annie-ladder")),
    sheet!("C3b", None, Some("annie-print-pose")),
    sheet!("C3c", None, None),
    sheet!("C3d", None, None),
    sheet!("C3e", None, None),
    sheet!("C3f", None, None),
    sheet!("C3g", None, None),
    sheet!("C3h", None, None),
    sheet!("C3i", None, None),
    sheet!("C3j", None, None),
    sheet!("C3k", None, None),
    sheet!("C3l", None, None),
    sheet!("C3m", None, None),
    sheet!("C3n", None, None),
    sheet!("C3p", None, None),
    sheet!("C3q", None, None),
    sheet!("C4", 12, Some("d-screw-vise-fit")),
    sheet!("D1", 13, None),
    sheet!("D1b", None, None),
    sheet!("D1c", None, None),
    sheet!("D1d", None, None),
    sheet!("D1e", None, None),
    sheet!("D1f", None, None),
    sheet!("E1", 14, None),
    sheet!("E2", 15, None),
    sheet!("E3", 16, None),
    sheet!("P1", 17, None),
    sheet!("P2", 18, None),
    sheet!("R1", None, None),
    sheet!("F1", 25, Some("annie-two-pins")),
    sheet!("F1b", None, None),
    sheet!("F1c", None, None),
    sheet!("F1d", None, None),
];
impl Sheet {
    fn visible_samples(&self, library: &Library) -> &'static [&'static str] {
        if self.key == "B2b" && shelves::orders(library.step, library.pad) {
            shelves::parts()
        } else if self.key == "B5h" && library.step == Some(5) && rim_search::neither(library.pad) {
            &["FootA", "FootB", "FootC"]
        } else {
            self.samples(library.step)
        }
    }

    fn offers_kit(&self) -> bool {
        self.recipe.is_none() && !self.samples(None).is_empty()
    }

    fn samples(&self, step: Option<usize>) -> &'static [&'static str] {
        match self.key {
            "A2" if step == Some(5) => &["Strip7", "HeightOnly", "TwoChanges"],
            "A2" | "A2i" if matches!(step, Some(4 | 5)) => &["Strip7", "FitCoupon"],
            "A2" => &["FitCoupon", "OtherEnd"],
            "A2i" => &["FitCoupon"],
            "A2c" => &["OpeningA", "OpeningB", "FitPin"],
            "A2d" | "A2j" => &["QuarterTurn", "TwoStops"],
            "A2k" => &["TwoStops", "QuarterTurn"],
            "A2l" => &["Dune", "Cove", "Shoal"],
            "A2m" if step == Some(4) => &["Reef", "Lagoon"],
            "A2m" if step == Some(5) => &["Reef", "Inlet", "Lagoon"],
            "A2m" => &["Cove", "Lagoon", "Dune"],
            "A2e" if matches!(step, Some(4 | 5) | None) => &["Latch", "Corner"],
            "A2e" => &["Latch"],
            "A2f" if matches!(step, Some(4 | 5)) => &["PostEast", "PostWest", "HighPad"],
            "A2f" => &["StepStand", "Pier"],
            "A2g" => &["BellCrank", "Link25"],
            "A2h" => &["BellCrank", "WideFlag", "ShortFlag"],
            "A2n" if matches!(step, None | Some(3)) => &["KeepTurn", "KeepSpacing", "BellCrank"],
            "A2n" => &["BellCrank"],
            "B1" if step == Some(4) => &["FrontFoot"],
            "B1" if matches!(step, Some(5) | None) => &["FlatFoot", "FrontFoot", "BridgeEnd"],
            "B1" if step == Some(3) => &["FlatFoot", "FrontFoot"],
            "B1" => &["FlatFoot"],
            // Keep the third rule out of the first prediction.
            "B2b" if step == Some(5) => &["Sample 1", "Sample 3", "Sample 4"],
            "B2b" if step == Some(4) => &["Sample 1", "Sample 2", "Sample 3"],
            "B2b" => &["Sample 1", "Sample 2", "Shelf"],
            "B2d" if step == Some(3) => &["MovedDoor", "SmallRecess"],
            "B2d" if step == Some(4) => &["PlateStop"],
            "B2d" if step == Some(5) => &["ShiftedPlate", "NotchedPlate"],
            "B2d" => &["EndTab"],
            "B2e" if step == Some(3) => &["ShiftedPlate", "NewMount"],
            "B2e" => &["ShiftedPlate"],
            "B2c" if step == Some(5) => &["CupboardD", "EndTab"],
            "B2c" => &["CupboardA", "CupboardB", "CupboardC", "CupboardD"],
            "B5h" if matches!(step, Some(0..=2)) => &["EdgeStart"],
            "B5h" if step == Some(4) => &["Runner"],
            "B5h" if step == Some(5) => &["FootA", "FootB"],
            "B5h" => &["EdgeA", "EdgeB"],
            "B5i" if step == Some(5) => &["HighPad", "FixedCover", "LooseCover"],
            "B5i" if step == Some(3) => &["StepStand", "ThickerBridge", "Pier"],
            "B5i" => &["StepStand", "Pier"],
            "B5j" if matches!(step, Some(3 | 4)) => &["NewEdge", "LostEdge"],
            "B5j" if step == Some(5) => &["FixedTab", "NewEdge"],
            "B5j" => &["LostEdge", "LinkedTab"],
            "B5k" if step == Some(4) => &["Kite"],
            "B5k" if step == Some(5) => &["Kite", "Flag"],
            "B5k" => &["Lime", "Plum"],
            "B5" if matches!(step, Some(4 | 5)) => &["LooseCover", "FixedCover"],
            "B5" => &["OpeningB"],
            "B5b" => &["GuideB", "GuideA", "GuideC"],
            "B5c" => &["Maple", "Cedar"],
            "B5g" if step == Some(5) => &["GuideA", "ShoulderPin", "FixedShoulder"],
            "B5g" if step == Some(4) => &["GuideA", "ShoulderPin"],
            "B5g" if matches!(step, Some(2 | 3)) => &["StraightPin", "ShoulderPin"],
            "B5g" => &["GuideB", "GuideC"],
            "B5d" if step == Some(3) => &["mount", "Shifted"],
            "B5d" if step == Some(5) => &["mount", "Smaller"],
            "B5d" => &["mount"],
            "B5e" if step == Some(3) => &["Corner", "Lower"],
            "B5e" if matches!(step, Some(4 | 5)) => &["Latch"],
            "B5e" => &["Corner"],
            "B5f" if matches!(step, Some(4 | 5)) => &["Wren"],
            "B5f" if step.is_none() => &["Robin", "Wren"],
            "B5f" => &["Robin"],
            "C1" => &["FitCoupon", "FitPin"],
            "C1b" => &["FitCoupon", "OpeningA", "OpeningB"],
            "C2" => &["CartWheel", "LowWheel", "FitPin"],
            "C2b" => &["CartWheel", "LowWheel", "FitCoupon"],
            "C2c" => &["FitCoupon", "LargerBore", "SlimPlate"],
            "C2d" if matches!(step, Some(4 | 5)) => &["CartWheel"],
            "C2d" => &["LowWheel", "OffsetCam"],
            "C2e" if matches!(step, Some(4 | 5)) => &["NightCam"],
            "C2e" => &["KeepLift", "KeepSize"],
            "C2f" => &["Reed", "Pebble"],
            "C2g" if step == Some(5) => &["NightCam", "Bird24"],
            "C2g" if step == Some(4) => &["NightCam", "OffsetCam"],
            "C2g" => &["OffsetCam"],
            "C3" | "C3b" => &["pin-fit-ladder", "FitPin"],
            "C3c" => &["SlimPlate", "LargerBore"],
            "C3d" if matches!(step, Some(4 | 5)) => &["LargerBore", "FitCoupon"],
            "C3d" => &["FitCoupon", "FitPin"],
            "C3e" if matches!(step, Some(4 | 5)) => &["WheelPage"],
            "C3e" => &["CirclePage"],
            "C3f" if matches!(step, Some(4 | 5)) => &["WheelPage"],
            "C3q" if step == Some(3) => &["TwoScales", "FirstAngle"],
            "C3q" if step == Some(4) => &["CirclePage"],
            "C3q" if step == Some(5) => &["CirclePage", "ThirdAngle"],
            "C3f" | "C3q" => &["TwoScales"],
            "C3g" if matches!(step, Some(4 | 5)) => &["MovedLayout"],
            "C3g" if step == Some(3) => &["EdgeLocation", "CenterLocation"],
            "C3g" => &["PebblePlan"],
            "C3h" if matches!(step, Some(4 | 5)) => &["CenterTrial"],
            "C3h" if step == Some(3) => &["StockTrial", "ModelOrigin"],
            "C3h" => &["StockTrial"],
            "C3i" if matches!(step, Some(4 | 5)) => &["Strip54", "Triangle54"],
            "C3i" => &["Strip7", "Triangle7"],
            "C3j" if step == Some(3) => &["WallPatch", "WallRing"],
            "C3j" if matches!(step, Some(4 | 5)) => &["LargerBore", "FitCoupon"],
            "C3j" => &["FitCoupon"],
            "C3k" if matches!(step, Some(4 | 5)) => &["MoreHere"],
            "C3k" => &["SameFour"],
            "C3l" if matches!(step, Some(4 | 5)) => &["CartWheel"],
            "C3l" => &["FitCoupon"],
            "C3m" if matches!(step, Some(4 | 5)) => &["BothPads"],
            "C3m" => &["HighOnly"],
            "C3n" if matches!(step, Some(4 | 5)) => &["LargerBore", "FitCoupon"],
            "C3n" => &["FitCoupon", "LargerBore"],
            "C3p" if step == Some(1) => &["FitCoupon", "LimitStrip"],
            "C3p" if matches!(step, Some(4 | 5)) => &["LargerBore", "FitCoupon"],
            "C3p" => &["LimitStrip", "LimitSquare"],
            "D1" => &["slider-stop", "Travel390"],
            "D1b" if matches!(step, Some(4 | 5)) => &["ScanC", "ScanD"],
            "D1b" => &["ScanA", "ScanB", "ScanC"],
            "D1c" if matches!(step, Some(4 | 5)) => &["TwoPasses", "Back"],
            "D1c" => &["Hold", "Back"],
            "D1d" if matches!(step, Some(4 | 5)) => &["Carriage"],
            "D1d" => &["Travel390"],
            "D1e" if matches!(step, Some(4 | 5)) => &["Reach"],
            "D1e" => &["Gate"],
            "D1f" => &["SideShift", "AlongPin"],
            "F1" => &["LidA", "LidD", "LidE"],
            "F1b" if step == Some(5) => &["TwoLids", "StarOrder"],
            "F1b" if step == Some(4) => &["TwoLids"],
            "F1b" => &["LidD"],
            "F1c" if matches!(step, Some(3 | 5)) => &["StarOrder", "MixedSet"],
            "F1c" => &["StarOrder"],
            "F1d" => &["Matched", "Sliding"],
            _ => &[],
        }
    }

    fn title(&self) -> &'static str {
        self.svg
            .split_once("<title>")
            .and_then(|(_, s)| s.split_once("</title>"))
            .map_or(self.key, |(s, _)| s)
    }
    fn description(&self) -> &'static str {
        self.svg
            .split_once("<desc>")
            .and_then(|(_, s)| s.split_once("</desc>"))
            .map_or(self.key, |(s, _)| s)
    }
    fn prepare(&self) -> Result<(Page, Image), String> {
        Self::render(self.title(), self.svg)
    }

    fn render(title: &str, svg: &str) -> Result<(Page, Image), String> {
        Page::prepare_workbook(title.into(), svg, |tree| {
            let (width, height) = (1020, 1320);
            let mut pixels = resvg::tiny_skia::Pixmap::new(width, height)
                .ok_or("Workbook image allocation failed")?;
            let scale = width as f32 / tree.size().width();
            resvg::render(
                tree,
                resvg::tiny_skia::Transform::from_scale(scale, scale),
                &mut pixels.as_mut(),
            );
            Ok(Image::new(
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pixels.take(),
                TextureFormat::Rgba8UnormSrgb,
                Usage::RENDER_WORLD,
            ))
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    Guides,
    Practice(&'static str),
    Browse(Browse),
    Contents(usize),
    Sheet(usize),
    Detail(usize, usize),
    Print(usize),
    SaveSheet(usize),
    Model(usize),
    FootScript(usize),
    TryGate(usize, usize, usize, u64),
    Save,
    SavePlan,
    Kit,
    Companions(usize),
    Sample(usize, &'static str),
    Read(usize, Option<usize>),
    Pair(usize, usize),
    Grow(usize, usize),
    Pad(usize, usize, usize),
    Disk(usize, bool, usize),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum View {
    Contents(usize),
    Sheet(usize),
    Detail(usize, usize),
}

struct Prepared {
    index: usize,
    page: Page,
    image: Handle<Image>,
}
#[derive(Resource, Default)]
struct Library {
    plans: plans::Plans,
    shelf: Option<crate::session_bridge::native_interface::controller::annie::WidthPlan>,
    resume: Option<(usize, directory::Directory)>,
    step: Option<usize>,
    before_challenge: Option<usize>,
    order: Option<usize>,
    growth: usize,
    pad: usize,
    corners: [Option<usize>; 3],
    link: link_orders::Trial,
    disk: Option<usize>,
    ready: Option<Prepared>,
    loading: Option<ResultChannel<(Page, Image)>>,
    pending: Option<usize>,
    saving: Option<ResultChannel<String>>,
    message: String,
    failed: Option<usize>,
}

fn open(world: &World) -> Option<View> {
    let p = &world.resource::<Files>().script.preview;
    p.workbook.filter(|_| p.open && p.index_open)
}
// The book can stay open across repeated trips to CAD. Keep just the
// reader's place, never a selection, measurement, focus or document handle.
pub(super) fn remember_reading(world: &mut World) {
    let Some(View::Sheet(i)) = open(world) else {
        return;
    };
    if world.resource::<Library>().step.is_some() {
        let place = world
            .resource::<Files>()
            .script
            .preview
            .directory
            .bookmark();
        world.resource_mut::<Library>().resume = Some((i, place));
    }
}

pub(super) fn return_sheet(world: &World) -> Option<&'static str> {
    let (i, _) = world.get_resource::<Library>()?.resume.as_ref()?;
    Some(SHEETS.get(*i)?.key)
}

fn sheet(index: usize) -> Result<&'static Sheet, String> {
    SHEETS
        .get(index)
        .ok_or_else(|| "Choose a workbook page".into())
}

pub(super) fn choose(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    choice: Choice,
) -> Result<Value, String> {
    let p = &world.resource::<Files>().script.preview;
    if !p.open || !p.index_open {
        return Err("Open Help first".into());
    }
    let previous = p.workbook;
    if let Choice::Practice(key) = choice {
        if previous.is_some() || !p.directory.open || p.directory.practice() != Some(key) {
            return Err("Reopen the matching guide".into());
        }
    } else if previous.is_none() && choice != Choice::Contents(0) {
        return Err("Open the workbook first".into());
    }
    let challenge = matches!(choice, Choice::Practice(key) if STEPS.contains_key(key))
        && p.directory.practice_challenge();
    world.init_resource::<Library>();
    let next = match choice {
        Choice::Practice(key) => {
            let index = SHEETS
                .iter()
                .position(|s| s.key == key)
                .ok_or("Practice sheet unavailable")?;
            world.resource_mut::<Library>().resume = None;
            Some(View::Sheet(index))
        }
        Choice::Browse(command) => {
            let Some(View::Contents(index)) = previous else {
                return Err("Return to workshop contents first".into());
            };
            let at = world
                .resource_mut::<Library>()
                .plans
                .choose(command, index)?;
            if matches!(command, Browse::Prompt(_)) {
                handle.request_redraw();
                return Ok(json!({"workshop":true}));
            }
            Some(View::Contents(at))
        }
        Choice::Pad(i, step, n) => {
            if previous != Some(View::Sheet(i))
                || world.resource::<Library>().step != Some(step)
                || !match sheet(i)?.key {
                    "A2i" => corner::available(step, n),
                    "A2f" => world.resource::<Library>().link.available(step, n),
                    "B5h" => rim_search::available(step, n),
                    "B5i" => covers::available(step, n),
                    "C3d" => matches!(step, 0 | 4) && n <= 3,
                    "B2b" => {
                        (step <= 5 && n < 4)
                            || (step == 4 && n == 4)
                            || shelves::orders(Some(step), n)
                    }
                    "F1" => {
                        matches!(step, 1..=3)
                            && (1..=3).contains(&n)
                            && lid_trial::current(world).is_some_and(|t| t.separate())
                    }
                    "F1d" => (1..=5).contains(&step) && (1..=3).contains(&n),
                    "A2m" if step == 5 => rod_orders::available(world.resource::<Library>().pad, n),
                    "A2" => matches!(step, 0 | 4) && delivery::available(world, n),
                    "A2m" | "C3i" => matches!(step, 0 | 4) && n < 6,
                    "D1b" => matches!(step, 0 | 2 | 4) && (1..=4).contains(&n),
                    "B5g" => pin_sections::available(step, world.resource::<Library>().pad, n),
                    "C2f" => matches!((step, n), (4, 0..=1) | (5, 0..=2)),
                    "C3g" | "C3h" => step <= 5 && (n <= 2 || (step == 5 && n == 3)),
                    _ => false,
                }
            {
                return Err("Return to the matching paper activity first".into());
            }
            if sheet(i)?.key == "B2b" && shelves::orders(Some(5), n) {
                // From New problem, open the unanswered pair directly. Go back
                // returns to the challenge, just as it does from See answer.
                world.resource_mut::<Library>().step = Some(5);
                shelves::read(world, n);
            }
            if sheet(i)?.key == "A2i" {
                world.resource_mut::<Library>().corners[n / 3] = Some(n % 3);
            } else if sheet(i)?.key == "A2f" {
                world.resource_mut::<Library>().link.select(n);
            } else {
                world.resource_mut::<Library>().pad = n;
            }
            handle.request_redraw();
            return Ok(json!({"paper":true,"choice":n}));
        }
        Choice::Disk(i, size, n) => {
            if previous != Some(View::Sheet(i)) {
                return Err("Return to the plate first".into());
            }
            return disks::pick(world, i, size, n);
        }
        Choice::Grow(i, order) => {
            if previous != Some(View::Sheet(i))
                || !growth::available(sheet(i)?.key, world.resource::<Library>().step, order)
            {
                return Err("Return to the guide comparison first".into());
            }
            world.resource_mut::<Library>().growth = order;
            return Ok(json!({"diagram":order,"read_only":true}));
        }
        Choice::Pair(i, order) => {
            if previous != Some(View::Sheet(i)) {
                return Err("Return to the worksheet first".into());
            }
            return spares::pick(world, i, order);
        }
        Choice::Read(i, step) => {
            if previous != Some(View::Sheet(i))
                || !STEPS.contains_key(sheet(i)?.key)
                || step.is_some_and(|s| s >= STAGES.len())
            {
                return Err("Return to the worksheet first".into());
            }
            let mut library = world.resource_mut::<Library>();
            if step == Some(0) && library.step == Some(5) {
                library.corners = Default::default();
            }
            if step == Some(4) && library.step.is_some_and(|s| s < 4) {
                library.before_challenge = library.step;
            }
            if step == Some(3) && spares::active(sheet(i)?.key, step) {
                library.order = Some(1);
            } else if step == Some(0) && library.step == Some(5) {
                library.order = None;
            }
            if step.is_none()
                || step == Some(0)
                || step == Some(4)
                || (step < Some(4) && library.step >= Some(4))
            {
                library.disk = None;
                library.link = Default::default();
            }
            // The answer is about the cover they just lowered. Keep it on
            // the same stand while checking. A new order starts clear.
            if !(sheet(i)?.key == "B5i" && library.step == Some(4) && step == Some(5)) {
                // Reuse the same selection for rendering and the accessible
                // button state. Only Show me starts with an answer.
                library.pad = match (sheet(i)?.key, step) {
                    ("B2b", Some(3)) => 1,
                    ("F1", Some(3)) => 3,
                    ("F1d", Some(3)) => 2,
                    ("F1d", Some(5)) => 3,
                    _ => 0,
                };
            }
            library.growth = match step {
                Some(3) => 1,
                Some(5) => 2,
                _ => 0,
            };
            library.step = step;
            Some(View::Sheet(i))
        }
        Choice::TryGate(i, step, pad, generation) => {
            if previous != Some(View::Sheet(i))
                || sheet(i)?.key != "A2"
                || world.resource::<Library>().saving.is_some()
            {
                return Err("Return to the parcel activity first.".into());
            }
            delivery::open_gate(world, step, pad, generation)?;
            remember_reading(world);
            close_to_origin(world);
            return Ok(json!({"measure":"gate","read_only":true}));
        }
        Choice::FootScript(i) => {
            if previous != Some(View::Sheet(i))
                || sheet(i)?.key != "B5h"
                || !matches!(world.resource::<Library>().step, Some(4 | 5))
            {
                return Err("Return to the lifted foot challenge first".into());
            }
            let place = world
                .resource::<Files>()
                .script
                .preview
                .directory
                .bookmark();
            close_to_origin(world);
            world.resource_mut::<Library>().resume = Some((i, place));
            return super::super::catalog::open_recipe(world, "lifted-foot");
        }
        Choice::Sample(i, name) => {
            if previous != Some(View::Sheet(i)) {
                return Err("Return to the worksheet first".into());
            }
            if world.resource::<Library>().saving.is_some() {
                return Err("Finish the current save first".into());
            }
            if !sheet(i)?
                .visible_samples(world.resource::<Library>())
                .contains(&name)
            {
                return Err("Choose a model on this step".into());
            }
            let owner = handle
                .presented_context()
                .ok_or("Return to the current tab")?;
            return open_workshop_copy(world, &owner, name, move |world| {
                if open(world) == Some(View::Sheet(i)) {
                    let place = world
                        .resource::<Files>()
                        .script
                        .preview
                        .directory
                        .bookmark();
                    close_to_origin(world);
                    world.resource_mut::<Library>().resume = Some((i, place));
                }
            });
        }
        Choice::Guides => None,
        Choice::Contents(0) if previous.is_none() => {
            let resume = world.resource_mut::<Library>().resume.take();
            if let Some((index, place)) = resume {
                world.resource_mut::<Files>().script.preview.directory = place;
                let library = world.resource::<Library>();
                if sheet(index)?.key == "B2b" && shelves::orders(library.step, library.pad) {
                    let pick = library.pad;
                    shelves::read(world, pick);
                }
                Some(View::Sheet(index))
            } else {
                Some(View::Contents(0))
            }
        }
        Choice::Contents(i) => {
            sheet(i)?;
            let at = if matches!(previous, Some(View::Sheet(_))) {
                world.resource::<Library>().plans.position(i)
            } else {
                i
            };
            Some(View::Contents(at))
        }
        Choice::Detail(i, part) => {
            let open_sheet = matches!(previous, Some(View::Sheet(at)|View::Detail(at,_)) if at==i);
            let library = world.resource::<Library>();
            if !open_sheet
                || library.step.is_some()
                || library.ready.as_ref().is_none_or(|p| p.index != i)
            {
                return Err("Open the sheet before enlarging it".into());
            }
            Some(View::Detail(i, part))
        }
        Choice::Sheet(i) => {
            sheet(i)?;
            Some(View::Sheet(i))
        }
        Choice::Print(i) | Choice::SaveSheet(i) | Choice::Model(i) => {
            if previous != Some(View::Sheet(i)) {
                return Err("The active worksheet changed".into());
            }
            let sheet = sheet(i)?;
            if matches!(choice, Choice::Model(_)) {
                let recipe = sheet.recipe.ok_or("This is a paper activity")?;
                close_to_origin(world);
                return super::super::catalog::open_recipe(world, recipe);
            }
            if matches!(choice, Choice::SaveSheet(_)) {
                let export = prepared_sheet(world.resource::<Library>(), i)?;
                return save_workshop(world, handle, export);
            }
            return world.resource_scope(|world, library: Mut<Library>| {
                let page = library
                    .ready
                    .as_ref()
                    .filter(|p| p.index == i)
                    .ok_or("Wait for this worksheet to finish loading")?;
                printing::workshop_page(world, handle, sheet.key, &page.page)
            });
        }
        Choice::Companions(i) => {
            if previous != Some(View::Sheet(i)) {
                return Err("Return to the worksheet first".into());
            }
            let entry = sheet(i)?;
            let export = match entry.key {
                "B2b" | "B2c" | "B2d" | "B2e" => Export::Shelves,
                "F1" | "F1b" | "F1c" | "F1d" => Export::Lids,
                _ if entry.offers_kit() => Export::Cart,
                _ => return Err("Choose a worksheet with companion models".into()),
            };
            return save_workshop(world, handle, export);
        }
        Choice::SavePlan if matches!(previous, Some(View::Contents(_))) => {
            let sheets = world.resource::<Library>().plans.packet()?;
            return save_workshop(world, handle, Export::Plan(sheets));
        }
        Choice::Save => return save_workshop(world, handle, Export::Book),
        Choice::Kit if matches!(previous, Some(View::Contents(_))) => {
            return save_workshop(world, handle, Export::Cart)
        }
        Choice::Kit | Choice::SavePlan => return Err("Return to workshop contents first".into()),
    };
    let preview = &mut world.resource_mut::<Files>().script.preview;
    preview.workbook = next;
    preview.focus_owner = handle.presented_context();
    let mut library = world.resource_mut::<Library>();
    if matches!(
        choice,
        Choice::Sheet(_) | Choice::Guides | Choice::Practice(_)
    ) || matches!(next, Some(View::Contents(_)))
    {
        library.step = challenge.then_some(4);
        library.before_challenge = challenge.then_some(0);
        library.order = None;
        library.pad = 0;
        library.shelf = None;
        library.corners = Default::default();
        library.link = Default::default();
        library.growth = 0;
        library.disk = None;
    }
    library.failed = None;
    library.message.clear();
    let info = if let Some(View::Sheet(i) | View::Detail(i, _)) = next {
        let s = sheet(i)?;
        Some(json!({"page":s.page,"id":s.key,"description":s.description(),"recipe":s.recipe}))
    } else {
        None
    };
    Ok(json!({"workshop":next.is_some(),"sheet":info}))
}

enum Export {
    Book,
    Plan(Vec<&'static Sheet>),
    Sheet { key: &'static str, pdf: Vec<u8> },
    Cart,
    Lids,
    Shelves,
}

// Freeze the exact preview before the picker opens. A page change while
// the dialog is pending must not substitute a different sheet or the book.
fn prepared_sheet(library: &Library, index: usize) -> Result<Export, String> {
    let entry = sheet(index)?;
    let page = library
        .ready
        .as_ref()
        .filter(|p| p.index == index)
        .ok_or("Wait for this worksheet to finish loading")?;
    Ok(Export::Sheet {
        key: entry.key,
        pdf: page.page.pdf.clone(),
    })
}

fn save_workshop(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    export: Export,
) -> Result<Value, String> {
    if world.resource::<Library>().saving.is_some() {
        return Err("Finish the current save first".into());
    }
    let kit = matches!(export, Export::Cart | Export::Lids | Export::Shelves);
    let (picker, parent) = super::super::dialog::parented(
        world,
        if matches!(export, Export::Lids) {
            rfd::FileDialog::new().set_title("Choose where to create Annie Lids")
        } else if matches!(export, Export::Shelves) {
            rfd::FileDialog::new().set_title("Choose where to create Annie Shelves")
        } else if kit {
            rfd::FileDialog::new().set_title("Choose where to create Annie Cart Shop")
        } else if let Export::Plan(entries) = &export {
            rfd::FileDialog::new()
                .set_title(format!("Save these {} sheets in this order", entries.len()))
                .set_file_name(format!("annie-plan-{}.pdf", entries[0].key))
                .add_filter("PDF", &["pdf"])
        } else if let Export::Sheet { key, .. } = &export {
            rfd::FileDialog::new()
                .set_title(format!("Save worksheet {key}"))
                .set_file_name(format!("annie-{key}.pdf"))
                .add_filter("PDF", &["pdf"])
        } else {
            rfd::FileDialog::new()
                .set_title("Save the 26-page workshop book")
                .set_file_name("annie-workshop.pdf")
                .add_filter("PDF", &["pdf"])
        },
    )?;
    let (tx, rx) = mpsc::channel();
    let wake = handle.clone();
    std::thread::Builder::new()
        .name("annie-save-book".into())
        .spawn(move || {
            let _parent = parent;
            let selected = if kit {
                picker.pick_folder()
            } else {
                super::super::dialog::pick(picker, true)
            };
            let result = match (selected, export) {
                (None, _) => Ok("Save cancelled".into()),
                (Some(path), Export::Lids) => {
                    kit::save_lids(&path).map(|_| "Saved Annie Lids in the chosen folder".into())
                }
                (Some(path), Export::Shelves) => kit::save_shelves(&path)
                    .map(|_| "Saved Annie Shelves in the chosen folder".into()),
                (Some(path), Export::Cart) => {
                    save_kit(&path).map(|_| "Saved Annie Cart Shop in the chosen folder".into())
                }
                (Some(path), Export::Sheet { key, pdf }) => {
                    save_pdf(&path, &pdf).map(|_| format!("Saved worksheet {key}"))
                }
                (Some(path), Export::Plan(entries)) => {
                    Page::workshop_plan(entries.iter().map(|entry| entry.svg))
                        .and_then(|pdf| save_pdf(&path, &pdf))
                        .map(|_| {
                            format!("Saved {} sheets · {} first", entries.len(), entries[0].key)
                        })
                }
                (Some(path), Export::Book) => {
                    save_pdf(&path, BOOK).map(|_| "Saved the 26-page book".into())
                }
            };
            let _ = tx.send(result);
            wake.request_redraw();
        })
        .map_err(|e| e.to_string())?;
    let mut library = world.resource_mut::<Library>();
    library.saving = Some(Mutex::new(rx));
    library.message = if kit {
        "Choose a parent folder"
    } else {
        "Choose a new PDF file"
    }
    .into();
    Ok(json!({"workbook_save_pending":true}))
}

fn save_pdf(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let with_extension;
    let path = if path.extension().is_none() {
        with_extension = path.with_extension("pdf");
        with_extension.as_path()
    } else {
        path
    };
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
    {
        return Err("Choose a PDF filename".into());
    }
    limo_cad_project_file::write_binary_file_new(path, bytes)
        .map_err(|_| "Choose a new name in a writable folder".into())
}

// At most one bounded render in flight. Rapid page changes discard any
// obsolete result, and closing releases the last texture.
pub(super) fn poll(world: &mut World) {
    if !world.contains_resource::<Library>() {
        return;
    }
    let current = match open(world) {
        Some(View::Sheet(i) | View::Detail(i, _)) => Some(i),
        _ => None,
    };
    world.resource_scope(|world, mut library: Mut<Library>| {
        if let Some(result) = receive(&library.saving) {
            library.saving = None;
            library.message = result.unwrap_or_else(|e| e);
        }
        if library
            .ready
            .as_ref()
            .is_some_and(|p| Some(p.index) != current)
        {
            library.ready = None;
        }
        if let Some(result) = receive(&library.loading) {
            library.loading = None;
            if let Some(index) = library.pending.take().filter(|i| Some(*i) == current) {
                match result {
                    Ok((page, image)) => {
                        let image = world.resource_mut::<Assets<Image>>().add(image);
                        library.ready = Some(Prepared { index, page, image });
                    }
                    Err(e) => {
                        library.failed = Some(index);
                        library.message = e;
                    }
                }
            }
        }
        let Some(index) = current else {
            return;
        };
        if library.ready.is_some() || library.loading.is_some() || library.failed == current {
            return;
        }
        let wake = world.resource::<NativeInterfaceHandle>().clone();
        let (tx, rx) = mpsc::channel();
        match std::thread::Builder::new()
            .name("annie-workbook".into())
            .spawn(move || {
                let _ = tx.send(SHEETS[index].prepare());
                wake.request_redraw();
            }) {
            Ok(_) => {
                library.pending = current;
                library.loading = Some(Mutex::new(rx));
            }
            Err(e) => {
                library.message = e.to_string();
                library.failed = current;
            }
        }
    });
}

// Commands are bound to an entry, not an editable title. The displayed
// page must still match for either printing or opening a practice script.
fn button(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    label: &str,
    choice: Choice,
    bounds: Node,
) -> Result<Entity, String> {
    let row = matches!(choice, Choice::Sheet(_)) && matches!(open(world), Some(View::Contents(_)));
    // The same Sheet choice can be a contents row or a Previous/Next
    // button. Only rows have a clip reserving 94 px for the type badge.
    let role = if row && plans::active(world) {
        "plan"
    } else if row {
        "row"
    } else {
        "action"
    };
    let accessible = if let Choice::Pad(i, _, n) = choice {
        match sheet(i)?.key {
            "A2i" => corner::label(n),
            "A2f" => match choice {
                Choice::Pad(_, _, 0) => "See the plan without a link".to_owned(),
                Choice::Pad(_, 0 | 2, 1) => "Look from the side".to_owned(),
                Choice::Pad(_, _, 1 | 2) => format!("See {label} from the side"),
                Choice::Pad(_, _, 5) => "Lay the link flat".to_owned(),
                Choice::Pad(_, _, 6) => "Aim at the second dot".to_owned(),
                Choice::Pad(_, _, 7) => "Turn the link upright".to_owned(),
                _ => format!("Try the {label} link"),
            },
            _ => label.to_owned(),
        }
    } else if matches!(choice, Choice::Sample(_, "LostEdge" | "NewEdge")) {
        format!("Open a copy of {label} in a new tab with a deliberate rebuild error")
    } else if matches!(choice, Choice::Sample(_, _)) {
        format!("Open a copy of {label} in a new tab")
    } else if choice == Choice::SavePlan {
        "Save the current plan as a PDF in this order".to_owned()
    } else if matches!(choice, Choice::TryGate(..)) {
        "Try this opening and pose in Measure Gate".to_owned()
    } else if matches!(choice, Choice::FootScript(_)) {
        "Review the foot script without running it".to_owned()
    } else if let Choice::Browse(Browse::Raise(id)) = choice {
        format!("Move {} up", sheet(id)?.key)
    } else {
        label.to_owned()
    };
    let mut control = InterfaceControl::button("document/scripts", &accessible);
    if choice == Choice::SavePlan {
        control.disabled = world.resource::<Library>().saving.is_some();
    }
    if let Choice::Browse(Browse::Prompt(n)) = choice {
        control.selected = Some(world.resource::<Library>().plans.prompt == n);
    }
    if let Choice::Pad(i, _, n) = choice {
        let picked = world.resource::<Library>().pad;
        control.selected = if sheet(i)?.key == "A2i" {
            Some(world.resource::<Library>().corners[n / 3] == Some(n % 3))
        } else if sheet(i)?.key == "A2f" {
            Some(world.resource::<Library>().link.selected(n))
        } else if sheet(i)?.key == "B5g" {
            pin_sections::selected(picked, n)
        } else if sheet(i)?.key == "B2b" && matches!(label, "Two orders" | "Samples") {
            None
        } else if sheet(i)?.key == "A2m" {
            if matches!(choice, Choice::Pad(_, 5, _)) {
                None
            } else {
                (picked / 3 == n / 3).then_some(picked == n)
            }
        } else {
            Some(picked == n)
        };
    }
    if let Choice::Disk(_, _, n) = choice {
        control.selected = Some(world.resource::<Library>().disk == Some(n));
    }
    if let Choice::Grow(_, n) = choice {
        control.selected = Some(world.resource::<Library>().growth == n);
    }
    if let Choice::Pair(_, n) = choice {
        control.selected = Some(world.resource::<Library>().order == Some(n));
    }
    let hit = widgets.button(
        world,
        camera,
        &format!("annie-workshop-{role}-{choice:?}"),
        control,
        Some(match choice {
            Choice::Sample(_, "CupboardA") => "Door A",
            Choice::Sample(_, "CupboardB") => "Door B",
            Choice::Sample(_, "CupboardC") => "Door C",
            Choice::Sample(_, "CupboardD") => "Door D",
            Choice::Sample(_, "EndTab") => "End tab",
            Choice::Sample(_, "MovedDoor") => "A · moved",
            Choice::Sample(_, "SmallRecess") => "B · cut",
            Choice::Sample(_, "PlateStop") => "Plate stop",
            Choice::Sample(_, "ShiftedPlate") => "Shifted",
            Choice::Sample(_, "NotchedPlate") => "Notched",
            Choice::Sample(_, "NewMount") => "New mount",
            Choice::Sample(_, "ScanA") => "Scan A",
            Choice::Sample(_, "ScanB") => "Scan B",
            Choice::Sample(_, "ScanC") => "Scan C",
            Choice::Sample(_, "ScanD") => "Scan D",
            Choice::Save if label == "Save workbook PDF" => "Book · 26 pages",
            Choice::Sample(_, "Hold") => "Hold short",
            Choice::Sample(_, "Back") => "Slide back",
            Choice::Sample(_, "FixedCover") => "Fixed lip",
            Choice::Sample(_, "LooseCover") => "Spacer",
            Choice::Sample(_, "TwoPasses") => "Two passes",
            Choice::Sample(_, "LostEdge") => "LostEdge · broken",
            Choice::Sample(_, "NewEdge") => "NewEdge · broken",
            _ => label,
        }),
        NativeCommand::File(FileCommand::ScriptPreview(Action::Workshop(choice))),
        if row { bounds } else { card::action(bounds) },
        None,
        61,
    )?;
    if matches!(choice, Choice::Model(_)) {
        interface_shell::primary_button(world, hit);
    }
    if matches!(choice, Choice::Sample(_, _)) {
        interface_shell::caption_size(world, hit, 12.);
    }
    if row {
        interface_shell::caption_size(world, hit, 13.);
    }
    Ok(hit)
}

// Compare the current model, including a changed or home-made disk.
// Opening the answer or following a hint never writes a learner result.
fn foot_question(world: &World, step: usize) -> Option<String> {
    let c = measure::workshop_foot(world)?;
    static NOTES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/foot.json"
        )))
        .expect("C2g contact prompts")
    });
    let situation = if step == 4
        && c.height.is_some()
        && (c.allowance - c.limit).abs() <= 1e-6
        && c.limit < -1e-6
    {
        "foot_farthest"
    } else if step == 4 && c.height.is_some() {
        c.full()
    } else {
        c.position()
    };
    let number = measure::gate_number;
    let title = NOTES
        .get("title")?
        .replace("{angle}", &c.angle.to_string())
        .replace("{width}", &number(c.width));
    let question = NOTES
        .get(situation)?
        .replace("{gap}", &number(c.allowance.abs()))
        .replace("{margin}", &number(c.limit.abs()));
    Some(format!("{title}\n{question}"))
}

#[path = "lid_trial.rs"]
mod lid_trial;
#[path = "pin_map.rs"]
mod pin_map;

fn read_step(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w, h]: [f32; 4],
    i: usize,
    step: usize,
) -> Result<Entity, String> {
    let theme = native_viewport::ui::theme(world);
    let margin = if w >= 380. { 20. } else { 8. };
    let left = x + margin;
    let width = w - 2. * margin;
    let strips = h >= 264. && width >= 290. && spares::active(sheet(i)?.key, Some(step));
    let guides = h >= 264. && width >= 290. && growth::available(sheet(i)?.key, Some(step), 0);
    let disks = h >= 264. && width >= 290. && sheet(i)?.key == "B5d" && matches!(step, 0 | 2 | 4);
    let walk = h >= 270. && width >= 290. && sheet(i)?.key == "C3g";
    let zero = h >= 266. && width >= 290. && sheet(i)?.key == "C3h";
    let pins = h >= 266. && width >= 290. && sheet(i)?.key == "B5g";
    let shelves = h >= 266. && width >= 290. && sheet(i)?.key == "B2b";
    let two_orders =
        sheet(i)?.key == "B2b" && shelves::orders(Some(step), world.resource::<Library>().pad);
    let rods = matches!(step, 0 | 4 | 5) && h >= 262. && width >= 290. && sheet(i)?.key == "A2m";
    let trays = matches!(step, 0 | 4) && h >= 262. && width >= 290. && sheet(i)?.key == "C3i";
    let scanner = matches!(step, 0 | 2 | 4) && h >= 262. && width >= 290. && sheet(i)?.key == "D1b";
    let delivery = matches!(step, 0 | 4) && h >= 262. && width >= 290. && sheet(i)?.key == "A2";
    let parcel = delivery.then(|| delivery::trial(world, step));
    let rim =
        h >= 262. && width >= 290. && sheet(i)?.key == "B5h" && rim_search::available(step, 1);
    let cover = h >= 262. && width >= 290. && sheet(i)?.key == "B5i" && covers::available(step, 0);
    let swaps = matches!(step, 0 | 4) && h >= 262. && width >= 290. && sheet(i)?.key == "C3d";
    let links = h >= 262.
        && width >= 290.
        && sheet(i)?.key == "A2f"
        && world.resource::<Library>().link.available(step, 0);
    let corners = matches!(step, 0..=2 | 4) && h >= 262. && width >= 290. && sheet(i)?.key == "A2i";
    let lid = if matches!(step, 1..=3) && h >= 262. && width >= 266. && sheet(i)?.key == "F1" {
        lid_trial::current(world)
    } else {
        None
    };
    let pin_map = matches!(step, 1..=5) && h >= 262. && width >= 266. && sheet(i)?.key == "F1d";
    let order = if pin_map {
        Some(pin_map::prompt(step))
    } else {
        lid.as_ref().map(|_| lid_trial::prompt(step))
    };
    let contact = if shelves && matches!(step, 1..=3) {
        shelves::current(world)
    } else if matches!(step, 1..=4) && h >= 262. && width >= 290. && sheet(i)?.key == "C3j" {
        super::super::super::super::print_intent::workshop_zone(world)
    } else if matches!(step, 1..=3) && h >= 262. && width >= 290. && sheet(i)?.key == "C3k" {
        super::super::super::super::print_intent::workshop_walls(world)
    } else if matches!(step, 1..=3) && h >= 262. && width >= 290. && sheet(i)?.key == "C3l" {
        super::super::super::super::print_intent::workshop_band(world)
    } else if matches!(step, 1..=3) && h >= 262. && width >= 290. && sheet(i)?.key == "C3m" {
        super::super::super::super::print_intent::workshop_repair(world)
    } else if matches!(step, 1 | 2 | 4) && h >= 262. && width >= 290. && sheet(i)?.key == "C2g" {
        foot_question(world, step)
    } else {
        None
    };
    let pad = lid.is_some()
        || pin_map
        || contact.is_some()
        || corners
        || rim
        || links
        || swaps
        || cover
        || delivery
        || scanner
        || rods
        || trays
        || shelves
        || pins
        || walk
        || zero
        || (h >= 264. && width >= 290. && sheet(i)?.key == "C2f");
    let size = if strips || guides || disks || pad {
        14.
    } else if h > 280. && w >= 380. {
        18.
    } else if h >= 204. {
        15.
    } else {
        13.
    };
    let start = if strips || guides || disks || pad {
        y
    } else {
        y + ((h - 260.) * 0.30).max(0.)
    };
    let bottom = y + h - 36.;
    widgets.colored_text(
        world,
        camera,
        "workshop-step-heading",
        rect(left, start, width, 26.),
        &format!(
            "{} / {}    {}",
            step + 1,
            STAGES.len(),
            if two_orders {
                "Two orders"
            } else {
                STAGES[step]
            }
        ),
        14.,
        61,
        theme.ink,
    );
    card::emphasize(world, widgets, "workshop-step-heading");
    let prompt = &STEPS[sheet(i)?.key][step];
    let message = if two_orders {
        shelves::prompt(world, world.resource::<Library>().pad)
    } else if let Some(text) = &order {
        text
    } else if let Some(trial) = parcel {
        delivery::prompt(world, step, prompt, trial)
    } else if guides {
        growth::message(step, world.resource::<Library>().growth, prompt)
    } else {
        prompt
    };
    let text_end = if pin_map {
        let top = bottom - 120.;
        pin_map::paint(world, widgets, camera, [left, top, width], i, step)?;
        if h >= 308.
            && width >= 266.
            && pin_map::maps(world, widgets, camera, [left, top - 65., width], step)
        {
            top - 66.
        } else {
            top
        }
    } else if let Some(trial) = lid {
        let top = bottom - 122.;
        trial.paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if let Some(observation) = contact {
        let top = bottom - 81.;
        widgets.text(
            world,
            camera,
            "foot-question",
            rect(left, top, width, 79.),
            &observation.replace(" mm", "\u{a0}mm"),
            13.,
            62,
        );
        top
    } else if corners {
        let top = bottom - if step == 4 { 125. } else { 93. };
        corner::paint(world, widgets, camera, [left, top, width, bottom], i, step)?;
        top
    } else if links {
        let top = bottom - (h - 148.).clamp(114., 152.);
        link_orders::paint(world, widgets, camera, [left, top, width, bottom], i, step)?;
        top
    } else if swaps {
        let top = bottom - 114.;
        swap_cards::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if cover {
        let top = bottom - 114.;
        covers::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if rim {
        let top = bottom - 114.;
        rim_search::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if let Some(trial) = parcel {
        let top = bottom - 114.;
        delivery::paint(world, widgets, camera, [left, top, width], i, step, trial)?;
        top
    } else if scanner {
        let top = bottom - 114.;
        scan_times::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if rods && step == 5 {
        let area = if h >= 306. { 154. } else { 116. };
        rod_orders::redesign(
            world,
            widgets,
            camera,
            [left, bottom - area, width, area],
            i,
        )?;
        bottom - area
    } else if rods {
        let top = bottom - 114.;
        let band = if h >= 306. { 62. } else { 0. };
        rod_orders::paint(world, widgets, camera, [left, top, width, band], i, step)?;
        top - band
    } else if trays {
        let top = bottom - 114.;
        trays::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if shelves && two_orders {
        let top = bottom - 118.;
        shelves::compare(world, widgets, camera, [left, top, width], i)?;
        top
    } else if shelves {
        // Keep the first prediction open. On the solution card label
        // the outcomes only after the learner has tried a wider front.
        let outcome = step == 5 && world.resource::<Library>().pad != 0 && h >= 290.;
        let top = bottom - if outcome { 136. } else { 114. };
        shelves::paint(world, widgets, camera, [left, top, width, bottom], i, step)?;
        top
    } else if pins {
        let top = bottom - 114.;
        pin_sections::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if zero {
        let top = bottom - 112.;
        pad::zero::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if walk {
        let top = bottom - 118.;
        pad::walk(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if pad {
        let top = bottom - if step >= 4 { 118. } else { 84. };
        pad::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if disks {
        let top = bottom - 118.;
        disks::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if guides {
        let top = bottom - 110.;
        growth::paint(world, widgets, camera, [left, top, width], i, step)?;
        top
    } else if strips {
        let top = bottom - 108.;
        spares::paint(world, widgets, camera, [left, top, width], i)?;
        top
    } else {
        bottom
    };
    widgets.text(
        world,
        camera,
        "workshop-step-body",
        rect(left, start + 30., width, text_end - start - 32.),
        &message.replace(" mm", "\u{a0}mm"),
        size,
        61,
    );
    let col = (w - 8.) / 3.;
    if step > 0 {
        let previous = if step == 4 {
            world.resource::<Library>().before_challenge.unwrap_or(3)
        } else {
            step - 1
        };
        button(
            world,
            widgets,
            camera,
            "Go back",
            Choice::Read(i, Some(previous)),
            rect(x, bottom, col, 28.),
        )?;
    }
    // A learner can skip the hints and the demonstration entirely.
    if step < 3 {
        button(
            world,
            widgets,
            camera,
            "New problem",
            Choice::Read(i, Some(4)),
            rect(x + col + 4., bottom, col, 28.),
        )?;
    }
    if sheet(i)?.key == "B2b" && matches!(step, 4 | 5) {
        button(
            world,
            widgets,
            camera,
            if two_orders { "Samples" } else { "Two orders" },
            Choice::Pad(i, step, if two_orders { 0 } else { 4 }),
            rect(x + col + 4., bottom, col, 28.),
        )?;
    }
    let next = (step + 1) % STAGES.len();
    let caption = [
        "Start again",
        "Try in CAD",
        "Get a hint",
        "Show me",
        "New problem",
        "See answer",
    ][next];
    let caption = if delivery && delivery::using_measure(world) {
        delivery::next(step)
    } else {
        caption
    };
    let (caption, action) =
        if let Some(action) = parcel.and_then(|trial| delivery::offer(world, i, step, trial)) {
            ("Try in Gate", action)
        } else {
            (caption, Choice::Read(i, Some(next)))
        };
    let advance = button(
        world,
        widgets,
        camera,
        caption,
        action,
        rect(x + 2. * (col + 4.), bottom, col, 28.),
    )?;
    interface_shell::primary_button(world, advance);
    Ok(advance)
}

pub(super) fn escape_contents(world: &World) -> Choice {
    plans::escape(world)
}
pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    width: f32,
    height: f32,
    theme: ViewportUiTheme,
    view: View,
) -> Result<(), String> {
    let mut card = if matches!(view, View::Contents(_)) {
        card::Card::library(width, height)
    } else {
        card::Card::new(width)
    };
    if measure::help_on_left(world, width, card.width) {
        card.x = 16.;
    }
    let nav = card::navigation_height(world);
    let available = (height - card.y - nav - 14.).max(194.);
    let message = world
        .get_resource::<Library>()
        .map(|r| r.message.clone())
        .unwrap_or_default();
    let (x, y, w) = (card.x + 10., card.y + nav + 44., card.width - 20.);
    let action = match view {
        View::Detail(i, requested) => {
            // Share the prepared Letter page with the overview. Overlap the
            // visible bands so a line cut by the edge is whole on the next turn.
            let entry = sheet(i)?;
            let image = world
                .resource::<Library>()
                .ready
                .as_ref()
                .filter(|p| p.index == i)
                .map(|p| p.image.clone())
                .ok_or("Return to the sheet and try again")?;
            card.width = (width - 32.).clamp(280., 904.);
            card.x = ((width - card.width) * 0.5).max(4.);
            let w = card.width - 24.;
            let x = card.x + 12.;
            let whole = w * 22. / 17.;
            let h = whole.min((available - 94.).max(90.));
            let travel = whole - h;
            let turns = (travel / (h * 0.76)).ceil() as usize;
            let part = requested.min(turns);
            let y0 = travel * part as f32 / turns.max(1) as f32;
            let foot = y + h + 8.;
            let title = format!("{}    ·    {} / {}", entry.title(), part + 1, turns + 1);
            card.paint(
                world,
                camera,
                widgets,
                "detail",
                foot - card.y + 42.,
                &title,
                theme,
            )?;
            widgets.illustration(world, camera, "reader-detail", rect(x, y, w, h), image);
            if let Some(entity) = widgets.entity("reader-detail") {
                let factor = 1020. / w;
                let crop = Some(Rect::new(
                    0.,
                    y0 * factor,
                    1020.,
                    ((y0 + h) * factor).min(1320.),
                ));
                if let Some(mut node) = world
                    .get_mut::<bevy::prelude::ImageNode>(entity)
                    .filter(|n| n.rect != crop)
                {
                    node.rect = crop;
                }
            }
            directory::remember_list(
                world,
                directory::Library::Detail(i),
                [x, y, w, h],
                1,
                part,
                turns + 1,
            );
            let col = (w - 12.) / 3.;
            if part > 0 {
                button(
                    world,
                    widgets,
                    camera,
                    "Move up",
                    Choice::Detail(i, part - 1),
                    rect(x, foot, col, 30.),
                )?;
            }
            let back = button(
                world,
                widgets,
                camera,
                "Whole sheet",
                Choice::Sheet(i),
                rect(x + col + 6., foot, col, 30.),
            )?;
            Some(if part < turns {
                button(
                    world,
                    widgets,
                    camera,
                    "Move down",
                    Choice::Detail(i, part + 1),
                    rect(x + w - col, foot, col, 30.),
                )?
            } else {
                back
            })
        }
        View::Contents(index) => {
            if plans::active(world) {
                return plans::paint(world, camera, widgets, &card, index, available, theme);
            }
            let x = x + 6.;
            let w = w - 12.;
            let pitch = if w >= 350. { 40. } else { 34. };
            let rows = (((available - 180.) / pitch).floor() as usize).clamp(1, SHEETS.len());
            let start = index / rows * rows;
            let end = (start + rows).min(SHEETS.len());
            let foot = y + 40. + (end - start) as f32 * pitch;
            directory::remember_list(
                world,
                directory::Library::Workshop,
                [card.x, card.y, card.width, foot - card.y + 96.],
                rows,
                start,
                SHEETS.len(),
            );
            card.paint(
                world,
                camera,
                widgets,
                "workbook",
                foot - card.y + 96.,
                "Annie’s workshop",
                theme,
            )?;
            widgets.colored_text(
                world,
                camera,
                "workshop-info",
                rect(x, y, w - 116., 28.),
                if w >= 350. {
                    "Choose a sheet or plan a lesson."
                } else {
                    "Choose a sheet."
                },
                13.,
                61,
                theme.mute,
            );
            let by_question = button(
                world,
                widgets,
                camera,
                "By question",
                Choice::Browse(Browse::Questions),
                rect(x + w - 110., y - 6., 110., 27.),
            )?;
            interface_shell::primary_button(world, by_question);
            card::divider(world, camera, widgets, "workshop-top", x, y + 24., w);
            let mut first = None;
            for (row, i) in (start..end).enumerate() {
                let entry = button(
                    world,
                    widgets,
                    camera,
                    SHEETS[i].title(),
                    Choice::Sheet(i),
                    rect(x, y + 30. + row as f32 * pitch, w, pitch - 2.),
                )?;
                if w >= 350. {
                    let top = y + 30. + row as f32 * pitch;
                    let (mode, glyph) = if SHEETS[i].recipe.is_some() {
                        ("CAD job", interface_shell::ribbon::Icon::Box)
                    } else if SHEETS[i].offers_kit() {
                        ("3D kit", interface_shell::ribbon::Icon::Box)
                    } else if SHEETS[i].key.starts_with('P') {
                        ("Cutout", interface_shell::ribbon::Icon::Scissors)
                    } else {
                        ("Paper", interface_shell::ribbon::Icon::FileText)
                    };
                    interface_shell::clip_caption(world, entry, 6., 94.);
                    widgets.glyph(
                        (world, camera),
                        &format!("sheet-kind-{row}"),
                        rect(x + w - 86., top + 11., 16., 16.),
                        glyph,
                        theme.mute,
                        62,
                    );
                    widgets.colored_text(
                        world,
                        camera,
                        &format!("sheet-label-{row}"),
                        rect(x + w - 62., top + 11., 61., 20.),
                        mode,
                        12.,
                        62,
                        theme.mute,
                    );
                }
                if let Some(id) = widgets.entity(&format!("sheet-label-{row}")) {
                    world
                        .entity_mut(id)
                        .insert_if_new(bevy::picking::Pickable::IGNORE);
                }
                if i == index {
                    first = Some(entry);
                }
            }
            card::divider(world, camera, widgets, "workshop-bottom", x, foot - 6., w);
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
            if end < SHEETS.len() {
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
                "workshop-range",
                rect(x + w * 0.5 - 37., foot + 5., 84., 24.),
                &format!("{}–{} of {}", start + 1, end, SHEETS.len()),
                12.,
                61,
            );
            button(
                world,
                widgets,
                camera,
                "Help guides",
                Choice::Guides,
                rect(x, foot + 30., w * 0.27, 28.),
            )?;
            button(
                world,
                widgets,
                camera,
                "Save workbook PDF",
                Choice::Save,
                rect(x + w * 0.27 + 4., foot + 30., w * 0.43 - 8., 28.),
            )?;
            button(
                world,
                widgets,
                camera,
                "Save 3D kit",
                Choice::Kit,
                rect(x + w * 0.70, foot + 30., w * 0.30, 28.),
            )?;
            let kit_summary = kit::summary();
            widgets.colored_text(
                world,
                camera,
                "workshop-save-status",
                rect(x, foot + 61., w, 23.),
                if message.is_empty() {
                    &kit_summary
                } else {
                    &message
                },
                11.,
                61,
                theme.mute,
            );
            first
        }
        View::Sheet(i) => {
            let entry = sheet(i)?;
            let readable = STEPS.contains_key(entry.key);
            let step = world
                .get_resource::<Library>()
                .and_then(|l| l.step)
                .filter(|_| readable);
            let samples = entry.visible_samples(world.resource::<Library>());
            let extra = if samples.is_empty() { 0. } else { 32. };
            let h = (available - 152. - extra)
                .min((width - 58.) * 22. / 17.)
                .clamp(42., 1080.);
            let image_w = h * 17. / 22.;
            // The reading does not paint the printed sheet. Leave the
            // slot and both rims visible beside the controls at high scale.
            card.width = if step.is_some() && matches!(entry.key, "F1" | "F1d") {
                (width * 0.36).clamp(302., 386.).min(card.width)
            } else {
                card.width.max(image_w + 24.)
            };
            card.x = if measure::help_on_left(world, width, card.width) {
                16.
            } else {
                (width - card.width - 16.).max(4.)
            };
            let x = card.x + 10.;
            let w = card.width - 20.;
            // During a reading, leave room for the current problem and the
            // models. See sheet returns to print, kit and page navigation.
            let h = if step.is_some() {
                (available - 122.).clamp(166., 314.)
            } else {
                h
            };
            let foot = y + h + 6.;
            card.paint(
                world,
                camera,
                widgets,
                "sheet",
                foot - card.y + if step.is_some() { 72. } else { 98. + extra },
                entry.title(),
                theme,
            )?;
            let image = world
                .get_resource::<Library>()
                .and_then(|l| l.ready.as_ref())
                .filter(|s| s.index == i)
                .map(|r| r.image.clone());
            let ready = image.is_some();

            let mut focus = None;
            if let Some(s) = step {
                focus = Some(read_step(world, widgets, camera, [x, y, w, h], i, s)?);
            } else if let Some(image) = image {
                widgets.illustration(
                    world,
                    camera,
                    "workshop-illustration",
                    rect(x + (w - image_w) / 2., y, image_w, h),
                    image,
                );
            } else {
                widgets.text(
                    world,
                    camera,
                    "workshop-loading",
                    rect(x, y, w, h),
                    if message.is_empty() {
                        "Opening page…"
                    } else {
                        &message
                    },
                    12.,
                    61,
                );
            }
            let col = (w - 8.) / 3.;
            let linked = world.resource::<Files>().script.preview.directory.open;
            let contents = button(
                world,
                widgets,
                camera,
                if linked { "Back to guide" } else { "Contents" },
                if linked {
                    Choice::Guides
                } else {
                    Choice::Contents(i)
                },
                rect(x, foot, col, 28.),
            )?;
            if step.is_some() {
                button(
                    world,
                    widgets,
                    camera,
                    "See sheet",
                    Choice::Read(i, None),
                    rect(x + col + 4., foot, col, 28.),
                )?;
                widgets.colored_text(
                    world,
                    camera,
                    "workshop-new-tab",
                    rect(x + 2. * (col + 4.), foot, col, 28.),
                    "Open a copy ↓",
                    11.,
                    61,
                    theme.ink,
                );
            } else {
                let (prev, next) = world.resource::<Library>().plans.neighbors(i);
                if let Some(id) = prev {
                    button(
                        world,
                        widgets,
                        camera,
                        "Previous sheet",
                        Choice::Sheet(id),
                        rect(x + col + 4., foot, col, 28.),
                    )?;
                }
                if let Some(id) = next {
                    button(
                        world,
                        widgets,
                        camera,
                        "Next sheet",
                        Choice::Sheet(id),
                        rect(x + 2. * col + 8., foot, col, 28.),
                    )?;
                } else if entry.key == "F1" {
                    button(
                        world,
                        widgets,
                        camera,
                        "Save lids",
                        Choice::Companions(i),
                        rect(x + 2. * col + 8., foot, col, 28.),
                    )?;
                }
                if ready {
                    button(
                        world,
                        widgets,
                        camera,
                        "Print sheet",
                        Choice::Print(i),
                        rect(x, foot + 32., col, 28.),
                    )?;
                }
                let (caption, choice) = match entry.key {
                    "F1b" | "F1c" | "F1d" => ("Save lids", Choice::Companions(i)),
                    "F1" if next.is_some() => ("Save lids", Choice::Companions(i)),
                    "B2b" | "B2c" | "B2d" | "B2e" => ("Save shelves", Choice::Companions(i)),
                    _ if entry.offers_kit() => ("Save 3D kit", Choice::Companions(i)),
                    "R1" | "C3b" | "B5h" | "B5i" => ("Save sheet PDF", Choice::SaveSheet(i)),
                    _ => ("Save book", Choice::Save),
                };
                if ready || !matches!(choice, Choice::SaveSheet(_)) {
                    button(
                        world,
                        widgets,
                        camera,
                        caption,
                        choice,
                        rect(x + col + 4., foot + 32., col, 28.),
                    )?;
                }
                if ready && entry.offers_kit() && entry.page.is_none() {
                    button(
                        world,
                        widgets,
                        camera,
                        "Save sheet PDF",
                        Choice::SaveSheet(i),
                        rect(x + 2. * col + 8., foot + 32., col, 28.),
                    )?;
                }
                if entry.recipe.is_some() {
                    button(
                        world,
                        widgets,
                        camera,
                        "Open CAD job",
                        Choice::Model(i),
                        rect(x + 2. * col + 8., foot + 32., col, 28.),
                    )?;
                }
            }
            if !samples.is_empty() {
                let model_y = foot + if step.is_some() { 32. } else { 64. };
                let foot_script = entry.key == "B5h" && matches!(step, Some(4 | 5));
                let slots = samples.len() + usize::from(foot_script);
                let pitch = (w + 4.) / slots as f32;
                if foot_script {
                    button(
                        world,
                        widgets,
                        camera,
                        if samples.len() > 2 {
                            "Script"
                        } else {
                            "Foot script"
                        },
                        Choice::FootScript(i),
                        rect(x + samples.len() as f32 * pitch, model_y, pitch - 4., 28.),
                    )?;
                }
                for (slot, name) in samples.iter().enumerate() {
                    button(
                        world,
                        widgets,
                        camera,
                        name,
                        Choice::Sample(i, name),
                        rect(x + slot as f32 * pitch, model_y, pitch - 4., 28.),
                    )?;
                }
            }
            if step.is_none() {
                let info = if !message.is_empty() {
                    message.clone()
                } else if entry.key == "R1" {
                    "Blank partner record. Keep notes private.".into()
                } else if !samples.is_empty() {
                    "Choose a part for a new tab. Return here through Help.".into()
                } else if let Some(page) = entry.page {
                    format!(
                        "Page {page}   ·   Letter   ·   Match scales. An adult cuts the pieces."
                    )
                } else {
                    "Extra sheet   ·   Letter   ·   Print separately from the book.".into()
                };
                let inset = if readable {
                    let toggle = button(
                        world,
                        widgets,
                        camera,
                        "Read steps",
                        Choice::Read(i, Some(0)),
                        rect(x, foot + 64. + extra, col, 28.),
                    )?;
                    focus.get_or_insert(toggle);
                    col + 8.
                } else {
                    0.
                };
                let mut left = inset;
                let mut caption = info.as_str();
                if ready && message.is_empty() {
                    let zoom = button(
                        world,
                        widgets,
                        camera,
                        "Enlarge sheet",
                        Choice::Detail(i, 0),
                        rect(
                            x + if readable { col + 4. } else { 0. },
                            foot + 64. + extra,
                            col,
                            28.,
                        ),
                    )?;
                    focus.get_or_insert(zoom);
                    left = if readable { 2. * (col + 4.) } else { col + 8. };
                    if readable {
                        caption = if samples.is_empty() {
                            "Letter · 1 page"
                        } else {
                            "Open a copy ↑"
                        };
                    }
                }
                widgets.colored_text(
                    world,
                    camera,
                    "workshop-caption",
                    rect(x + left, foot + 63. + extra, w - left, 29.),
                    caption,
                    11.,
                    61,
                    theme.mute,
                );
            }
            Some(focus.unwrap_or(contents))
        }
    };
    if let Some(entity) = action {
        feature::focus_control(world, entity);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_workbook_is_a_complete_embedded_pdf_and_never_overwrites_a_design() {
        let path = std::env::temp_dir().join(format!("annie-{}.pdf", uuid::Uuid::new_v4()));
        assert!(BOOK.starts_with(b"%PDF-"));
        assert!(save_pdf(&path.with_extension("limo"), BOOK).is_err());
        save_pdf(&path, BOOK).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), BOOK);
        assert!(save_pdf(&path, BOOK).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn sheet_export_keeps_the_active_proof_and_rejects_stale_pages_and_overwrites() {
        let _lock = crate::session_bridge::tests::TEST_LOCK.lock().unwrap();
        let handle = NativeInterfaceHandle::new(|| {});
        let mut world = World::new();
        world.init_resource::<Library>();
        let path = std::env::temp_dir().join(format!("annie-{}.pdf", uuid::Uuid::new_v4()));
        let save = |world: &mut World, export: Export, choice| {
            super::super::super::dialog::prepare(choice);
            save_workshop(world, &handle, export).unwrap();
            // Closing the preview must not replace a page already sent for saving.
            let mut library = world.resource_mut::<Library>();
            library.ready = None;
            let rx = library.saving.take().unwrap().into_inner().unwrap();
            rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap()
        };
        for key in ["A2c", "A2d", "C3b", "R1"] {
            let index = SHEETS.iter().position(|s| s.key == key).unwrap();
            let (page, _) = SHEETS[index].prepare().unwrap();
            let pdf = page.pdf.clone();
            assert_ne!(pdf, BOOK);
            world.resource_mut::<Library>().ready = Some(Prepared {
                index,
                page,
                image: Handle::default(),
            });
            let library = world.resource::<Library>();
            assert!(prepared_sheet(library, index + 1).is_err());
            let export = prepared_sheet(library, index).unwrap();
            let saved = save(&mut world, export, Some(path.with_extension(""))).unwrap();
            assert!(saved.contains(key));
            assert_eq!(std::fs::read(&path).unwrap(), pdf);
            assert!(save(&mut world, Export::Book, Some(path.clone())).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), pdf);
            std::fs::remove_file(&path).unwrap();
        }
        assert_eq!(
            save(&mut world, Export::Book, None).unwrap(),
            "Save cancelled"
        );
        assert!(!path.exists());
    }

    #[test]
    fn shelf_cutout_has_one_grid_space_to_spare_and_one_of_overhang() {
        let s = SHEETS.iter().find(|s| s.key == "B2b").unwrap();
        assert_eq!(s.recipe, Some("annie-shelf"));
        assert_eq!(s.page, None);
        let sheet = resvg::usvg::roxmltree::Document::parse(s.svg).unwrap();
        let measure = |id: &str, dim: &str| {
            sheet
                .descendants()
                .find(|n| n.attribute("id") == Some(id))
                .unwrap()
                .attribute(dim)
                .unwrap()
                .parse::<i32>()
                .unwrap()
        };
        let step = 8;
        // A pattern declared with the right pitch produced only 21 rows in
        // the prepared PDF. Check every line in the shared print tree.
        let x = measure("space", "x");
        let y = measure("space", "y");
        Page::prepare_workbook(s.title().into(), s.svg, |tree| {
            let Some(resvg::usvg::Node::Path(grid)) = tree.node_by_id("grid") else {
                panic!("The measurable grid must use explicit lines");
            };
            let mut expected = Vec::new();
            for i in 1..31 {
                let column = x + i * step;
                expected.extend([[column, y], [column, y + 26 * step]]);
            }
            for i in 1..26 {
                let row = y + i * step;
                expected.extend([[x, row], [x + 31 * step, row]]);
            }
            let actual = grid.data().points();
            assert_eq!(actual.len(), expected.len());
            for (point, [x, y]) in actual.iter().zip(expected) {
                assert_eq!([point.x, point.y], [x as f32, y as f32]);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(measure("space", "width"), 31 * step);
        assert_eq!(measure("space", "height"), 26 * step);
        assert_eq!(measure("shelf", "width"), 27 * step);
        assert_eq!(measure("shelf", "height"), 25 * step);
    }
    #[test]
    fn annie_workbook_resolves_each_local_page_and_cad_recipe() {
        let catalog = limo_cad_mcp::script_examples();
        for s in SHEETS {
            assert!(s.title().starts_with(s.key) && s.title().len() > 3);
            assert!(s.description().len() > 3);
            if let Some(id) = s.recipe {
                assert!(
                    catalog
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|item| item["id"] == id),
                    "{id}"
                );
            }
            check_page(s, s.svg);
        }
    }

    #[test]
    fn annie_workbook_keeps_lines_on_paper_with_wide_fallback_fonts() {
        // Reproduce a machine without the three faces used for layout,
        // including pages that need multiple font runs for one line.
        for s in SHEETS {
            let fallback = s
                .svg
                .replace("Arial,", "Fira Mono,")
                .replace("Calibri,", "Fira Mono,")
                .replace("Corbel,", "Fira Mono,")
                .replace("Consolas,", "Fira Mono,");
            check_page(s, &fallback);
        }
    }

    fn check_page(s: &Sheet, svg: &str) {
        let (page, image) =
            Sheet::render(s.title(), svg).unwrap_or_else(|e| panic!("{}: {e}", s.key));
        assert!((page.size_mm[0] - 215.9).abs() < 0.01 && (page.size_mm[1] - 279.4).abs() < 0.01);
        assert!(page.pdf.starts_with(b"%PDF-") && page.pdf.len() > 1000);
        assert_eq!((image.width(), image.height()), (1020, 1320));
        let pixels = image.data.unwrap();
        let (rgba, remainder) = pixels.as_chunks::<4>();
        assert!(remainder.is_empty(), "partial RGBA pixel on {}", s.key);
        // C3b passed the ink-count test with the ends of sentences cut
        // off. Check the rendered page after font substitution. Leave
        // at least 12 points (20 px at this preview scale) clear.
        for (index, p) in rgba.iter().enumerate() {
            if p[0] < 100 && p[3] > 128 {
                let (x, y) = (index % 1020, index / 1020);
                assert!(
                    (20..1000).contains(&x) && (20..1300).contains(&y),
                    "ink at ({x}, {y}) in the print margin on {}",
                    s.key
                );
            }
        }
        assert!(
            rgba.iter().filter(|p| p[0] < 100).count() > 1000,
            "{}",
            s.key
        );
    }
}
