//! The sidebar is shared with the Browser. Keep answers readable without
//! taking more space from the model or cutting off a word at a hard limit.
use super::Command::*;
use super::*;
use limo_cad_interface::{Field, KeyChord};
use NativeCommand::Annie;

pub(super) fn discuss(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    action: &NativeInterfaceAction,
    command: Command,
) -> Result<Value, String> {
    let local = world.contains_resource::<bench::Session>();
    let mut current = world.resource_mut::<Interaction>();
    let topic = match command {
        Discuss(Some(Topic::Order)) if current.coupon.is_none() => {
            return Err("Finish a fit coupon first".into())
        }
        Discuss(t) => {
            current.query = Default::default();
            t
        }
        Ask if current.topic == Some(Topic::Order) && current.coupon.is_some() => {
            Some(Topic::Quote)
        }
        OrderInput(index) if current.topic == Some(Topic::Order) => {
            let ControlInput::SetValue(value) = &action.control.input else {
                return Ok(json!({"draft":true}));
            };
            let entry = current.order.get_mut(index).ok_or("Unknown wheel size")?;
            *entry = annie_creative::order::number(value);
            let mut control = world
                .get_mut::<InterfaceControl>(Entity::from_bits(action.control.key.0))
                .ok_or("Order closed")?;
            let Field::Text { value: field, .. } = &mut control.field else {
                return Err("Wheel field changed".into());
            };
            field.clone_from(value);
            return Ok(json!({"draft":true}));
        }
        QuestionInput | Ask if current.topic == Some(Topic::Write) => {
            if let ControlInput::SetValue(value) = &action.control.input {
                current.query = if local {
                    bench::parse(value)
                } else {
                    annie_tutor::Query::read(value)
                };
                let mut control = world
                    .get_mut::<InterfaceControl>(Entity::from_bits(action.control.key.0))
                    .ok_or("Question field closed")?;
                let Field::Text { value: field, .. } = &mut control.field else {
                    return Err("Question field changed".into());
                };
                field.clone_from(value);
                return Ok(json!({"draft":true}));
            }
            Some(Topic::Reply)
        }
        _ => return Err("That question has closed".into()),
    };
    current.job = None;
    current.status = "";
    current.topic = topic;
    current.auto_read =
        topic.is_some() && !matches!(topic, Some(Topic::Write | Topic::Order | Topic::Recap(_)));
    if !local {
        annie_tutor::requested_question(world, &action.context, topic);
    }
    handle.request_redraw();
    Ok(json!({"question":topic}))
}

fn split(text: &str, limit: usize) -> Vec<&str> {
    let mut rest = text;
    let mut chunks = Vec::new();
    while let Some((end, _)) = rest.char_indices().nth(limit) {
        let cut = rest[..end]
            .rfind(char::is_whitespace)
            .filter(|&n| n >= end / 2)
            .unwrap_or(end);
        chunks.push(&rest[..cut]);
        rest = rest[cut..].trim_start();
    }
    chunks.push(rest);
    chunks
}

pub(super) fn pages(
    finding: &Finding,
    in_lesson: bool,
    coaching: Option<&Finding>,
) -> Vec<Vec<String>> {
    let mut pages = Vec::new();
    if in_lesson {
        pages.push(vec![
            "Annie".into(),
            finding.title.clone(),
            finding.observation.clone(),
            finding.action.clone(),
        ]);
    }
    if let Some(note) = if in_lesson { coaching } else { Some(finding) } {
        for (heading, sentence) in [
            ("Observed", &note.observation),
            ("Next check", &note.action),
        ] {
            let text = format!("{heading} · {sentence}");
            for piece in split(&text, 86) {
                if pages.last().is_some_and(|p| p.len() == 3) {
                    pages.last_mut().unwrap().push(piece.into());
                } else {
                    pages.push(vec!["Annie".into(), note.title.clone(), piece.into()]);
                }
            }
        }
    }
    let n = pages.len();
    if n > 1 {
        for (i, page) in pages.iter_mut().enumerate() {
            page[0] = format!("Annie  ·  {} / {n}", i + 1);
        }
    }
    pages
}

type Row = Vec<(&'static str, NativeCommand)>;
pub(super) fn controls(v: &Visual) -> Vec<Row> {
    let mut rows = Vec::new();
    if v.local {
        let bore_choices = |separate: Option<bool>| {
            let mut row = vec![if separate.is_some() {
                ("Back to plan", Annie(Here(Local::PlanLinks)))
            } else {
                ("Use rim sizes", Annie(Here(Local::MatchBores)))
            }];
            if separate != Some(false) {
                row.push(("Build both", Annie(Here(Local::BuildLinks))));
            }
            row
        };
        if v.topic == Some(Topic::Write) {
            return vec![vec![
                ("Ask locally", Annie(Ask)),
                ("Cancel", Annie(Discuss(None))),
            ]];
        }
        let mut first = vec![("Close answer", Annie(Here(Local::Close)))];
        if annie_voice::AVAILABLE {
            first.push(if v.voice_active {
                ("Stop voice", Annie(Stop))
            } else {
                ("Read aloud", Annie(Read))
            });
        }
        rows.push(first);
        if let Some([result, limits, next]) = v.fit {
            rows.push(vec![
                (result, Annie(Here(Local::FitResult))),
                (limits, Annie(Here(Local::FitLimits))),
            ]);
            let mut trial = vec![(next, Annie(Here(Local::FitNext)))];
            match v.turn {
                Some(bench::Turn::PlanArms) => {
                    trial.push(("Plan arms", Annie(Here(Local::PlanLinks))))
                }
                Some(bench::Turn::CheckBores) => trial = bore_choices(None),
                Some(bench::Turn::Bores { separate }) => trial = bore_choices(Some(separate)),
                Some(bench::Turn::BuildLinks) => {
                    trial.push(("Build both", Annie(Here(Local::BuildLinks))))
                }
                Some(bench::Turn::PlanCoupon) => {
                    trial.push(("Plan coupons", Annie(Here(Local::PlanCoupon))))
                }
                Some(bench::Turn::Coupons) => {
                    trial.push(("Build both", Annie(Here(Local::BuildCoupons))))
                }
                _ => {}
            }
            rows.push(trial);
            return rows;
        }
        if let Some(sweep) = v.sweep {
            rows.push(vec![
                ("This sweep", Annie(Here(Local::Sweep))),
                ("What next?", Annie(Here(Local::BeforeFlag))),
            ]);
            let mut trip = vec![if sweep.show_timing {
                ("How long?", Annie(Here(Local::HowLong)))
            } else {
                ("Trip result", Annie(Here(Local::TripResult)))
            }];
            if let Some((label, reviewed)) = sweep.plan {
                trip.push(if reviewed {
                    ("Build in Creative", Annie(BuildDrives))
                } else {
                    (label, Annie(Here(Local::PlanDrives)))
                });
            }
            rows.push(trip);
            if let Some((i, peak)) = sweep.show_extreme {
                let caption = if peak {
                    "View peak overlap"
                } else {
                    "View closest gap"
                };
                rows.push(vec![(
                    caption,
                    NativeCommand::Assembly(assembly::Command::ViewSample {
                        generation: sweep.generation,
                        target: assembly::Sample::Extreme(i),
                    }),
                )]);
            }
            if sweep.offer_rate {
                rows.push(vec![(
                    "Try that rate",
                    NativeCommand::Assembly(assembly::Command::refine_sweep(sweep.generation)),
                )]);
            }
            if sweep.flag {
                let pose = |earlier| {
                    NativeCommand::Assembly(assembly::Command::ViewSample {
                        generation: sweep.generation,
                        target: if earlier {
                            assembly::Sample::Before
                        } else {
                            assembly::Sample::First
                        },
                    })
                };
                let mut pair = Vec::new();
                if sweep.before {
                    pair.push(("View before", pose(true)));
                }
                pair.push(("View flag", pose(false)));
                rows.push(pair);
            }
            return rows;
        }
        let proposal_choice = |page| {
            let title = if page == Local::PlanLinks {
                "Compare links"
            } else if page == Local::PlanCovers {
                "Compare covers"
            } else {
                "Try a cover"
            };
            (title, Annie(Here(page)))
        };
        let angles = v.turn == Some(bench::Turn::Angles);
        rows.push(vec![
            (
                if angles { "Back to pick" } else { "My pick" },
                Annie(Here(Local::Pick)),
            ),
            ("Last measure", Annie(Here(Local::Report))),
        ]);
        let mut checks = vec![("History", Annie(Here(Local::History)))];
        if v.inspectable {
            checks.push(("Measure pick", Annie(Here(Local::Measure))));
        }
        rows.push(checks);
        if let Some(turn) = v.turn {
            rows.push(match turn {
                bench::Turn::PlanArms => vec![("Plan arms", Annie(Here(Local::PlanLinks)))],
                bench::Turn::CheckBores => bore_choices(None),
                bench::Turn::Bores { separate } => bore_choices(Some(separate)),
                bench::Turn::BuildLinks => {
                    vec![("Build in Creative", Annie(Here(Local::BuildLinks)))]
                }
                bench::Turn::CompareShelves => {
                    vec![("Both cupboards?", Annie(Here(Local::CompareShelves)))]
                }
                bench::Turn::BuildShelves => {
                    vec![("Build in Creative", Annie(Here(Local::BuildShelves)))]
                }
                bench::Turn::BuildCovers => vec![
                    ("Try a cover", Annie(Here(Local::Cover))),
                    ("Build in Creative", Annie(Here(Local::BuildCovers))),
                ],
                bench::Turn::Cover => vec![
                    ("Use minimum", Annie(Here(Local::UseMinimum))),
                    ("Use spacing", Annie(Here(Local::UseSpacing))),
                ],
                bench::Turn::Pair {
                    digits,
                    review,
                    proposal,
                } => {
                    let label = match review {
                        measure::Revisit::Rim => "See this rim",
                        measure::Revisit::Plane => "See this face",
                        measure::Revisit::Snap => "See this point",
                        measure::Revisit::Planes => "See both faces",
                        measure::Revisit::Strip => "See both picks",
                        measure::Revisit::Pins => "Try both pins",
                        measure::Revisit::Points => "See both points",
                    };
                    let mut row = vec![(label, Annie(Here(Local::Pair)))];
                    if digits {
                        row.push(("Explain the digits", Annie(Here(Local::ExplainReading))));
                    } else if let Some(page) = proposal {
                        row.push(proposal_choice(page));
                    }
                    row
                }
                bench::Turn::Pin { compare } => {
                    let mut row = vec![("Try tolerances", Annie(Here(Local::Pin)))];
                    if compare {
                        row.push(("Compare pins", Annie(Here(Local::PlanPins))));
                    }
                    row
                }
                bench::Turn::PlanCoupon => {
                    vec![("Plan test holes", Annie(Here(Local::PlanCoupon)))]
                }
                bench::Turn::Coupons => {
                    vec![("Build both coupons", Annie(Here(Local::BuildCoupons)))]
                }
                bench::Turn::BuildPins => {
                    vec![("Build in Creative", Annie(Here(Local::BuildPins)))]
                }
                bench::Turn::Mass => vec![("Compare materials", Annie(Here(Local::Mass)))],
                bench::Turn::Rim { width } => {
                    let mut row = vec![("Turn this rim", Annie(Here(Local::Sight)))];
                    if width {
                        row.push(("Rim width", Annie(Here(Local::Band))));
                    }
                    row
                }
                bench::Turn::Band => vec![("Rim width", Annie(Here(Local::Band)))],
                bench::Turn::Cams => vec![
                    ("Rim width", Annie(Here(Local::Band))),
                    ("Keep my rim", Annie(Here(Local::PlanCams))),
                ],
                bench::Turn::BuildCams => {
                    vec![("Build in Creative", Annie(Here(Local::BuildCams)))]
                }
                bench::Turn::Widen => vec![("Try a 1 mm wider hole", Annie(Here(Local::Widen)))],
                bench::Turn::Angles => vec![
                    ("Look straight", Annie(Here(Local::Square))),
                    ("Tilt 60°", Annie(Here(Local::Tilt))),
                ],
                bench::Turn::Trial(label) => vec![(label, Annie(Here(Local::TryCut)))],
                bench::Turn::Gap => vec![("Check against rim", Annie(Here(Local::Gap)))],
                bench::Turn::Rounds { trace } => {
                    let mut row = vec![("Check in profile", Annie(Here(Local::Profile)))];
                    if trace {
                        row.push(("Trace dependencies", Annie(Here(Local::Trace))));
                    }
                    row
                }
                bench::Turn::BlockOffer { trace } => {
                    use bench::{BlockAim::*, Guess::Ask};
                    let second = if trace {
                        ("Trace dependencies", Annie(Here(Local::Trace)))
                    } else {
                        ("Reach across?", Annie(Here(Local::Block(Reach, Ask))))
                    };
                    vec![
                        ("Make taller?", Annie(Here(Local::Block(Height, Ask)))),
                        second,
                    ]
                }
                bench::Turn::BlockChoice(aim) => vec![
                    (
                        "The sketch",
                        Annie(Here(Local::Block(aim, bench::Guess::Sketch))),
                    ),
                    (
                        "The pull",
                        Annie(Here(Local::Block(aim, bench::Guess::Pull))),
                    ),
                ],
                bench::Turn::BlockCheck { next, edit } => {
                    let label = match (next, edit) {
                        (_, None) => "Try again",
                        (bench::BlockAim::Height, _) => "Make taller?",
                        (bench::BlockAim::Reach, _) => "Reach across?",
                    };
                    let mut row = vec![(label, Annie(Here(Local::Block(next, bench::Guess::Ask))))];
                    if let Some(label) = edit {
                        row.push((label, Annie(Here(Local::Edit))));
                    }
                    row
                }
                bench::Turn::Trace => vec![("Trace dependencies", Annie(Here(Local::Trace)))],
                bench::Turn::ExplainReading => {
                    vec![("Explain the digits", Annie(Here(Local::ExplainReading)))]
                }
                bench::Turn::Offer => vec![("Predict edit", Annie(Here(Local::Predict)))],
                bench::Turn::Choose => vec![
                    ("Both change", Annie(Here(Local::Both))),
                    ("Width only", Annie(Here(Local::Only))),
                ],
                bench::Turn::Track => vec![("Track width", Annie(Here(Local::Track)))],
                bench::Turn::Edit(label) => vec![
                    (label, Annie(Here(Local::Edit))),
                    ("Forget", Annie(Here(Local::Forget))),
                ],
                bench::Turn::Check => vec![
                    ("Check edit", Annie(Here(Local::Compare))),
                    ("Forget", Annie(Here(Local::Forget))),
                ],
            });
        }
        if angles {
            return rows;
        }
        let mut questions = vec![("Type a question", Annie(Discuss(Some(Topic::Write))))];
        if v.last_cut {
            questions.push(("Last section", Annie(Here(Local::LastCut))));
        } else if let Some(bench::Turn::Pair {
            digits: true,
            proposal: Some(page),
            ..
        }) = v.turn
        {
            questions.push(proposal_choice(page));
        }
        rows.push(questions);
        return rows;
    }
    if v.topic == Some(Topic::Order) {
        return vec![vec![
            ("Check order", Annie(Ask)),
            ("Back to task", Annie(Discuss(None))),
        ]];
    }
    if v.topic == Some(Topic::Write) {
        return vec![vec![
            ("Ask locally", Annie(Ask)),
            ("Back to task", Annie(Discuss(None))),
        ]];
    }
    let mut voice = Vec::new();
    if !v.tutor && !v.practice {
        voice.push(("Dismiss", Annie(Dismiss)));
    }
    if annie_voice::AVAILABLE {
        if v.voice_active {
            voice.push(("Stop voice", Annie(Stop)));
        } else if v.tutor {
            voice.push(("Read aloud", Annie(Read)));
        } else {
            voice.push(("Read note", Annie(Read)));
            if !v.practice && voice_input_enabled() {
                voice.push(("Listen", Annie(Listen)));
            }
        }
        if v.tutor {
            voice.push((
                if v.muted {
                    "Unmute lesson"
                } else {
                    "Mute lesson"
                },
                Annie(TutorAudio),
            ));
        }
    }
    if !voice.is_empty() {
        rows.push(voice);
    }
    if let Some(topic) = v.topic {
        let ask = |topic| Annie(Discuss(Some(topic)));
        match topic {
            Topic::Recap(page) => {
                use annie_tutor::recap::Page as Review;
                let show = |page| ask(Topic::Recap(page));
                let mut previous = vec![("Prediction", show(Review::Prediction))];
                if v.has_reading {
                    previous.push(("Reading", show(Review::Reading)));
                }
                rows.push(previous);
                rows.push(vec![
                    ("Follow-up", show(Review::FollowUp)),
                    ("New case", show(Review::Case)),
                ]);
                let mut end = Vec::new();
                if page == Review::Case {
                    end.push(("See answer", show(Review::Compare)));
                }
                end.push(("Back to task", Annie(Discuss(None))));
                rows.push(end);
            }
            Topic::Quote => {
                if v.can_build {
                    rows.push(vec![("Build in Creative", Annie(BuildOrder))]);
                }
                rows.push(vec![
                    ("Edit order", ask(Topic::Order)),
                    ("Back to task", Annie(Discuss(None))),
                ]);
            }
            Topic::Menu => {
                rows.push(vec![
                    ("My part", ask(Topic::Part)),
                    ("Try by hand", ask(Topic::Hands)),
                ]);
                rows.push(vec![("Type a question", ask(Topic::Write))]);
                rows.push(vec![(v.wonder, ask(Topic::Wonder))]);
                rows.push(vec![
                    ("Harder case", ask(Topic::Challenge)),
                    ("Back to task", Annie(Discuss(None))),
                ]);
            }
            _ => {
                if topic == Topic::Reply {
                    rows.push(vec![("Ask another", ask(Topic::Write))]);
                }
                if topic == Topic::Challenge {
                    rows.push(vec![("Compare ideas", ask(Topic::Compare))]);
                }
                rows.push(vec![
                    ("Questions", ask(Topic::Menu)),
                    ("Back to task", Annie(Discuss(None))),
                ]);
            }
        }
        return rows;
    }
    if v.pages > 1 {
        let mut turn = Vec::new();
        if v.page > 0 {
            turn.push(("Previous", Annie(Page(v.page - 1))));
        }
        if v.page + 1 < v.pages {
            turn.push((
                if v.tutor && !v.interrupted && v.page == 0 {
                    "Coach reply"
                } else {
                    "More text"
                },
                Annie(Page(v.page + 1)),
            ));
        }
        rows.push(turn);
        if v.tutor && !v.interrupted && v.page > 0 {
            rows.push(vec![("Back to task", Annie(Page(0)))]);
            return rows;
        }
    }
    if let Some(annie_creative::Kind::Compare {
        pass,
        movement,
        recess,
    }) = v.draft_kind
    {
        let mut options = Vec::new();
        if movement {
            options.push(("Open move", Annie(OpenClearance { pass, cut: false })));
        }
        if recess {
            options.push(("Open cut", Annie(OpenClearance { pass, cut: true })));
        }
        rows.push(options);
        return rows;
    }
    if let Some(source) = &v.draft_source {
        rows.push(vec![(
            "Back to source",
            NativeCommand::File(files::FileCommand::Activate(source.clone())),
        )]);
    }
    if matches!(v.draft_kind, Some(annie_creative::Kind::Clearance { .. })) {
        let mut tools = vec![(
            "Same line",
            NativeCommand::SectionReview(0, section_review::Command::OpenDraft),
        )];
        if v.inspectable {
            tools.push(("Inspect", Annie(Inspect)));
        }
        rows.push(tools);
        return rows;
    }
    if matches!(v.draft_kind, Some(annie_creative::Kind::Arm(_))) {
        rows.push(vec![("Check travel", Annie(ViewArm))]);
        return rows;
    }
    if v.draft_kind == Some(annie_creative::Kind::Cam) {
        rows.push(vec![("Test cam lift", Annie(ViewCam))]);
        return rows;
    }
    if v.draft_kind == Some(annie_creative::Kind::Drive) {
        rows.push(vec![("View motion", Annie(ViewDrive))]);
        return rows;
    }
    let mut actions = Vec::new();
    if v.interrupted {
        actions.push(("Back to lesson", Annie(ResumeLesson)));
    } else if let Some(([left, right], step)) = v.choices {
        actions.extend([
            (left, Annie(TutorAnswer(step, 0))),
            (right, Annie(TutorAnswer(step, 1))),
        ]);
    } else if v.restored_rim && v.inspectable {
        actions.push(("Measure rim", Annie(Opening(0))));
    } else if v.openings && v.inspectable {
        actions.extend([
            ("Left", Annie(Opening(0))),
            ("Middle", Annie(Opening(1))),
            ("Right", Annie(Opening(2))),
        ]);
    } else if v.inspectable {
        actions.push(("Inspect", Annie(Inspect)));
    }
    if !v.tutor {
        actions.push(if v.practice {
            ("End practice", Annie(EndPractice))
        } else {
            ("Copy feedback", Annie(CopyFeedback))
        });
    }
    let open = |id: &'static str| NativeCommand::File(files::FileCommand::OpenExample(id.into()));
    if v.explanation.is_some() && !v.interrupted {
        // Share the Inspect row so the speech controls stay in reach on short displays.
        if let Some(name) = v.transfer_copy {
            actions.push(("Open a copy", Annie(OpenTransfer(name))));
        }
        if !actions.is_empty() {
            rows.push(std::mem::take(&mut actions));
        }
        actions.push((
            "First choices",
            Annie(Discuss(Some(Topic::Recap(
                annie_tutor::recap::Page::Prediction,
            )))),
        ));
    }
    if let Some(id) = v.next_lesson {
        actions.push(("Next lesson", open(id)));
    }
    if !actions.is_empty() {
        rows.push(actions);
    }
    if v.wheel_order && v.page == 0 {
        rows.push(vec![("Wheel order", Annie(Discuss(Some(Topic::Order))))]);
    }
    if let Some(demo) = v.demonstration {
        let mut help = vec![("Questions", Annie(Discuss(Some(Topic::Menu))))];
        if let Some(label) = v.explanation {
            help.push((label, Annie(ExplainLesson)));
        } else if let Some(name) = v.transfer_copy {
            help.push(("Open a copy", Annie(OpenTransfer(name))));
        }
        if !v.interrupted {
            rows.push(help);
        }
        rows.push(vec![
            ("Show me", demo.command()),
            ("End lesson", Annie(EndPractice)),
        ]);
    }
    if let Some(id) = v.lesson {
        rows.push(vec![("Open practice lesson", open(id))]);
    }
    rows
}

pub(super) fn spawn_panel(world: &mut World, theme: ViewportUiTheme, visual: &Visual) -> Entity {
    let assets = world.resource::<ViewportUiAssets>().clone();
    let compact = (visual.tutor || visual.local || visual.draft_kind.is_some())
        && visual.bounds.height() < 340.;
    let panel = world
        .spawn((
            Name::new("Annie review"),
            UiTargetCamera(visual.camera),
            Node {
                position_type: PositionType::Absolute,
                left: px(visual.bounds.min.x),
                top: px(visual.bounds.min.y),
                width: px(visual.bounds.width()),
                height: px(visual.bounds.height()),
                border: UiRect::all(px(1.)),
                padding: UiRect::all(px(if compact { 6. } else { 10. })),
                border_radius: BorderRadius::all(px(9.)),
                flex_direction: FlexDirection::Column,
                row_gap: px(if compact { 2. } else { 5. }),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme.panel.with_alpha(1.)),
            BorderColor::all(theme.edge),
            ZIndex(18),
            bevy::picking::Pickable::IGNORE,
        ))
        .id();
    for (index, line) in visual.lines.iter().enumerate() {
        if compact && index == 0 {
            continue;
        }
        let emphasized = index <= 1;
        world.spawn((
            ChildOf(panel),
            Node {
                overflow: Overflow::clip(),
                flex_shrink: 0.,
                max_height: px([18., 36., 78., 78.][index]),
                ..default()
            },
            Text::new(if index == 0 && visual.tutor && visual.topic.is_none() {
                format!(
                    "{line}   ·   {}",
                    if visual.next_lesson.is_some() {
                        "Result"
                    } else if visual.choices.is_some() {
                        "Your turn"
                    } else {
                        "Practice"
                    }
                )
            } else {
                line.clone()
            }),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            theme.text(
                &assets,
                if compact {
                    if index == 1 {
                        14.
                    } else {
                        12.
                    }
                } else if index == 1 {
                    15.
                } else if index == 0 {
                    12.
                } else {
                    12.5
                },
                if emphasized {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                },
            ),
            TextColor(if index == 0 { theme.mute } else { theme.ink }),
            bevy::picking::Pickable::IGNORE,
        ));
    }
    if !visual.voice_status.is_empty() {
        world.spawn((
            ChildOf(panel),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Text::new(visual.voice_status),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            theme.text(&assets, 11., FontWeight::NORMAL),
            TextColor(theme.mute),
            bevy::picking::Pickable::IGNORE,
        ));
    }
    let order = visual.topic == Some(Topic::Order);
    let count = if order {
        3
    } else {
        usize::from(visual.topic == Some(Topic::Write))
    };
    for index in 0..count {
        let (mut control, command, value) = if order {
            let label = &annie_creative::order::fields()[index];
            world.spawn((
                ChildOf(panel),
                Text::new(label.clone()),
                theme.text(&assets, 12., FontWeight::NORMAL),
                TextColor(theme.ink),
                bevy::picking::Pickable::IGNORE,
            ));
            let number = world.resource::<Interaction>().order[index];
            (
                InterfaceControl::button(SURFACE, label.as_str()),
                OrderInput(index),
                number
                    .map(|v| (f64::from(v) / 100.).to_string())
                    .unwrap_or_default(),
            )
        } else {
            let mut control = InterfaceControl::button(SURFACE, "Your question");
            control.owned_keys = vec![KeyChord::plain("Enter")];
            (control, QuestionInput, String::new())
        };
        control.field = Field::Text {
            value,
            selection: None,
            read_only: false,
        };
        let input = interface_shell::fields::spawn_text_field(
            &mut world.commands(),
            visual.camera,
            Node {
                width: percent(100.),
                height: px(32.),
                flex_shrink: 0.,
                border: UiRect::all(px(1.)),
                padding: UiRect::all(px(5.)),
                overflow: Overflow::clip(),
                ..default()
            },
            control,
            theme,
            &assets,
        )
        .expect("question is a text field");
        world.flush();
        world.entity_mut(input).insert(ChildOf(panel));
        if bind_command(world, input, Annie(command)).is_err() {
            world.despawn(input);
        } else if let Some(owner) = world
            .resource::<NativeInterfaceHandle>()
            .presented_context()
            .filter(|_| index == 0)
        {
            interface_shell::fields::request_focus(world, input, &owner);
        }
    }
    let mut rows = controls(visual);
    if visual.tutor
        && rows
            .first()
            .is_some_and(|row| row.iter().any(|(_, cmd)| matches!(cmd, Annie(TutorAudio))))
    {
        // Keep audio available without putting it before the learner's decision.
        rows.rotate_left(1);
    }
    for buttons in rows {
        let row = world
            .spawn((
                ChildOf(panel),
                Node {
                    width: percent(100.),
                    column_gap: px(4.),
                    flex_shrink: 0.,
                    ..default()
                },
                bevy::picking::Pickable::IGNORE,
            ))
            .id();
        for (label, command) in buttons {
            let decision = matches!(&command, Annie(TutorAnswer(..)));
            let primary = decision
                || matches!(
                    &command,
                    Annie(
                        Ask | ResumeLesson
                            | BuildOrder
                            | BuildDrives
                            | Here(Local::Predict | Local::Compare)
                    ) | NativeCommand::File(files::FileCommand::OpenExample(_))
                );
            let voice = matches!(&command, Annie(TutorAudio | Stop | Read));
            let button = spawn_button(
                &mut world.commands(),
                visual.camera,
                Node {
                    flex_grow: 1.,
                    height: px(if compact {
                        if decision {
                            27.
                        } else {
                            23.
                        }
                    } else if decision {
                        33.
                    } else if voice {
                        25.
                    } else {
                        28.
                    }),
                    border_radius: BorderRadius::all(px(5.)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1.)),
                    ..default()
                },
                InterfaceControl::button(SURFACE, label),
                theme,
                &assets,
            );
            world.flush();
            world.entity_mut(button).insert(ChildOf(row));
            if primary {
                interface_shell::primary_button(world, button);
            } else if voice {
                interface_shell::compact_label(world, button, 0.);
                interface_shell::center_caption(world, button);
            }
            if visual
                .demonstration
                .is_some_and(|demo| demo.command() == command)
            {
                world.entity_mut(button).insert(annie_tutor::DemoButton);
            }
            if bind_command(world, button, command).is_err() {
                world.despawn(button);
            }
        }
    }
    panel
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_every_word_of_a_long_answer_is_reachable_without_audio() {
        let note=Finding{
            title:"Annie’s suggestion".into(),
            observation:"The 10 mm bore runs through the plate. Its center is 6 mm from the X = 0 face. Subtract the 5 mm radius to find the 1 mm strip of material at that edge.".into(),
            action:"Measure from the cylindrical wall to the outside face. Compare that strip with the material your job requires. A dimension alone cannot tell us how much load it can take.".into(),
            body_id:None,lesson:None,
        };
        let normal = pages(&note, false, None);
        assert!(normal.len() > 1);
        let text = normal
            .iter()
            .flat_map(|p| p[2..].iter())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(
            text,
            format!(
                "Observed · {} Next check · {}",
                note.observation, note.action
            )
        );
        let with_task = pages(&note, true, Some(&note));
        assert_eq!(with_task.len(), normal.len() + 1);
        assert_eq!(
            &with_task.last().unwrap()[1..],
            &normal.last().unwrap()[1..]
        );
        let token = "測".repeat(280);
        assert_eq!(split(&token, 86).concat(), token);
    }
}
