use super::super::panel::Paint;
use super::*;
use crate::native_viewport::interface_shell::ribbon::Icon;
use limo_cad_interface::ChoiceOption;
use limo_cad_sketch::SweptCollisionEventDto;

fn button(
    p: &mut Paint<'_>,
    (key, label, caption): (&str, &str, &str),
    action: Action,
    (x, y, w): (f32, f32, f32),
    blocked: bool,
    field: Field,
    selected: Option<bool>,
) -> Result<(), String> {
    p.button(
        (key, label, Some(caption)),
        Command::Inspect(action),
        (x, y, w, 28.),
        None,
        (blocked, selected),
        field,
    )
}
fn input(
    p: &mut Paint<'_>,
    key: &str,
    label: &str,
    value: &str,
    field: Edit,
    (x, y, w): (f32, f32, f32),
    blocked: bool,
) -> Result<(), String> {
    p.input(
        key,
        label,
        value,
        Command::Inspect(Action::Field(field)),
        (x, y, w),
        blocked,
    )
}
fn choice(
    p: &mut Paint<'_>,
    (s, a, placed): (&State, &AssemblyDocumentDto, &[(u64, u64)]),
    kind: Choice,
    label: &str,
    y: &mut f32,
    width: f32,
    blocked: bool,
) -> Result<(), String> {
    let key = format!("inspect-{kind:?}");
    let options = choices(kind, a, placed);
    button(
        p,
        (&key, label, label),
        Action::Choice(kind),
        (10., *y, width - 20.),
        blocked || options.is_empty(),
        Field::Choice {
            value: selected(s, kind),
            options: options
                .iter()
                .map(|(value, label)| ChoiceOption {
                    value: value.clone(),
                    label: label.clone(),
                    disabled: false,
                })
                .collect(),
        },
        Some(s.choice == Some(kind)),
    )?;
    *y += 34.;
    if s.choice == Some(kind) {
        for (value, caption) in options {
            button(
                p,
                (
                    &format!("{key}-{value}"),
                    &format!("{label}: {caption}"),
                    &caption,
                ),
                Action::Select(kind, value.clone()),
                (16., *y, width - 32.),
                blocked,
                Field::None,
                Some(selected(s, kind) == value),
            )?;
            *y += 30.;
        }
    }
    Ok(())
}
// The sampler aggregates by occurrence/body pair. The same pair may leave
// and re-enter the limit between its first and last flagged samples.
fn swept_summary(count: usize) -> String {
    match count {
        0 => "No sample reached the limit.".into(),
        1 => "1 pair reached the limit".into(),
        2..=8 => format!("{count} pairs reached the limit"),
        _ => format!("{count} pairs reached the limit · First 8"),
    }
}

fn quantity(n: f64) -> String {
    if n > 0. && n < 0.001 {
        "<0.001".into()
    } else {
        format!("{n:.3}")
    }
}

fn sampled_extreme(event: &SweptCollisionEventDto) -> String {
    if event.maximum_overlap_volume_mm3 > 1e-7 {
        format!(
            "Peak overlap {} mm³",
            quantity(event.maximum_overlap_volume_mm3)
        )
    } else {
        format!("Min gap {} mm", quantity(event.minimum_clearance_mm))
    }
}

fn swept_sample(event: &SweptCollisionEventDto) -> String {
    let first = event.first_time_seconds;
    let last = event.last_time_seconds;
    let when = if first == last {
        format!("Sample at {first:.4} s")
    } else {
        format!("First {first:.4} s · Last {last:.4} s")
    };
    let result = if event.maximum_overlap_volume_mm3 > 1e-7 {
        format!(
            "Peak overlap {} mm³",
            quantity(event.maximum_overlap_volume_mm3)
        )
    } else {
        format!(
            "Min gap {} mm · No overlap found",
            quantity(event.minimum_clearance_mm)
        )
    };
    format!(
        "O{}/B{} ↔ O{}/B{}\n{when}\n{result}",
        event.occurrence_a.0, event.body_a.0, event.occurrence_b.0, event.body_b.0
    )
}

fn sample_line(label: &str, sample: limo_cad_sketch::SweptPairSampleDto) -> String {
    let pair = sample.pair;
    let value = if pair.interfering {
        format!("overlap {} mm³", quantity(pair.overlap_volume_mm3))
    } else if pair.minimum_clearance_mm <= 1e-7 {
        "zero gap within tolerance".into()
    } else {
        format!("gap {} mm", quantity(pair.minimum_clearance_mm))
    };
    format!("{label} {:.4} s · {value}", sample.time_seconds)
}

fn comparison(
    p: &mut Paint<'_>,
    s: &State,
    y: f32,
    width: f32,
    blocked: bool,
    showing: Option<f64>,
) -> Result<(), String> {
    let Some(report) = &s.swept else {
        return Ok(());
    };
    let Some(first) = report.first_flag else {
        return Ok(());
    };
    let pair = first.pair;
    let label = format!(
        "O{}/B{} ↔ O{}/B{}   ·   First warning",
        pair.occurrence_a.0, pair.body_a.0, pair.occurrence_b.0, pair.body_b.0
    );
    p.text("sample-pair", &label, (12., y, width - 24., 18.), 10.);
    let previous = match report.previous_sample {
        Some(sample) => sample_line("Before", sample),
        None if first.time_seconds == 0. => "Already at the limit or closer at the start.".into(),
        None => "Previous distance unavailable.".into(),
    };
    p.text(
        "sample-before",
        &previous,
        (12., y + 20., width - 24., 18.),
        10.,
    );
    p.text(
        "sample-flag",
        &sample_line("Flag", first),
        (12., y + 40., width - 24., 18.),
        10.,
    );
    let half = (width - 30.) / 2.;
    for (key, label, caption, earlier, x, sample) in [
        (
            "previous-sample",
            "View previous sample",
            "View before",
            true,
            12.,
            report.previous_sample,
        ),
        (
            "flagged-sample",
            "View first flagged sample",
            "View flag",
            false,
            18. + half,
            Some(first),
        ),
    ] {
        p.button(
            (key, label, Some(caption)),
            Command::ViewSample {
                generation: s.swept_generation,
                target: if earlier {
                    Sample::Before
                } else {
                    Sample::First
                },
            },
            (x, y + 62., half, 28.),
            None,
            (
                blocked || sample.is_none(),
                showing.map(|time| sample.is_some_and(|v| v.time_seconds == time)),
            ),
            Field::None,
        )?;
    }
    Ok(())
}

pub(in super::super) fn preview(
    p: &mut Paint<'_>,
    s: &State,
    showing: Option<f64>,
    width: f32,
) -> Result<f32, String> {
    p.heading("sample-title", "SWEEP PREVIEW", Icon::Activity, 8., width);
    p.button(
        ("sample-back", "Return to sweep", Some("← Return to sweep")),
        Command::EndSample,
        (10., 32., width - 20., 28.),
        None,
        (false, None),
        Field::None,
    )?;
    let at = showing.map_or_else(
        || "Loading pose…".into(),
        |time| format!("Showing {time:.4} s · Study path only"),
    );
    p.text("sample-time", &at, (10., 66., width - 20., 18.), 10.);
    comparison(p, s, 90., width, false, showing)?;
    let mut foot = 190.;
    let chosen = s
        .swept
        .as_ref()
        .filter(|_| !s.stop_first)
        .and_then(|report| {
            let i = s
                .review_pair
                .or_else(|| (report.events.len() == 1).then_some(0))?;
            let event = report.events.get(i)?;
            Some((
                i,
                event,
                event.extreme_time_seconds?,
                report.events.len() > 1,
            ))
        });
    if let Some((i, event, time, multiple)) = chosen {
        let pair = format!(
            "O{}/B{} ↔ O{}/B{}",
            event.occurrence_a.0, event.body_a.0, event.occurrence_b.0, event.body_b.0
        );
        if multiple {
            p.text("review-pair", &pair, (10., foot, width - 20., 20.), 10.);
            foot += 22.;
        }
        let caption = format!("{} at {time:.4} s", sampled_extreme(event));
        let name = format!("Show {caption} for {pair}");
        p.button(
            ("review-extreme", &name, Some(&caption)),
            Command::ViewSample {
                generation: s.swept_generation,
                target: Sample::Extreme(i),
            },
            (10., foot, width - 20., 28.),
            None,
            (false, showing.map(|t| t == time)),
            Field::None,
        )?;
        foot += 34.;
    }
    p.text(
        "sample-note",
        "These poses follow the drive. Contact stops and braking are outside this sweep.",
        (10., foot, width - 20., 40.),
        10.,
    );
    Ok(foot + 42.)
}

pub(in super::super) fn paint(
    p: &mut Paint<'_>,
    s: &mut State,
    a: &AssemblyDocumentDto,
    units: UnitSystem,
    width: f32,
    blocked: bool,
) -> Result<f32, String> {
    let placed = placed(p.world);
    s.update(a, units, &placed);
    let mut y = 10.;
    let half = (width - 26.) / 2.;
    p.heading(
        "inspect-title",
        "INTERFERENCE & CLEARANCE",
        Icon::ShieldAlert,
        y,
        width,
    );
    y += 28.;
    let has_study = !a.motion_studies.is_empty();
    let pair = s.first.zip(s.second).filter(|(a, b)| a != b);
    let measure_pair = |p: &mut Paint<'_>, x, y| {
        let (first, second) = pair.unwrap_or_default();
        button(
            p,
            ("inspect-measure", "Measure pair", "Measure pair"),
            Action::MeasurePair([first, second]),
            (x, y, half),
            blocked
                || pair.is_none()
                || super::super::super::measure::active(p.world)
                || !super::super::super::measure::available(p.world),
            Field::None,
            None,
        )
    };
    let clearance_label = match units {
        UnitSystem::Mm => "CLEARANCE (mm)",
        UnitSystem::In => "CLEARANCE (in)",
        UnitSystem::Cm => "CLEARANCE (cm)",
    };
    p.text("clearance-label", clearance_label, (10., y, half, 18.), 9.);
    p.text(
        "rate-label",
        if has_study {
            "SAMPLES / SECOND"
        } else {
            "SELECTED PAIR"
        },
        (16. + half, y, half, 18.),
        9.,
    );
    y += 20.;
    input(
        p,
        "inspect-clearance",
        "Inspection clearance",
        s.clearance.text(),
        Edit::Clearance,
        (10., y, half),
        blocked,
    )?;
    if has_study {
        input(
            p,
            "inspect-rate",
            "Inspection sample rate",
            &s.sample_rate,
            Edit::SampleRate,
            (16. + half, y, half),
            blocked,
        )?;
    } else {
        let label = match pair {
            Some(((oa, ba), (ob, bb))) => format!("O{oa}/B{ba} ↔ O{ob}/B{bb}"),
            None => "Pick two bodies below".into(),
        };
        p.text(
            "inspect-pair-label",
            &label,
            (16. + half, y, half, 28.),
            10.,
        );
    }
    y += 36.;
    if has_study {
        choice(
            p,
            (s, a, &placed),
            Choice::Study,
            "Swept motion study",
            &mut y,
            width,
            blocked,
        )?;
        button(
            p,
            (
                "inspect-stop",
                "Stop at first flagged sample",
                "Stop at first flagged sample",
            ),
            Action::StopFirst,
            (10., y, width - 20.),
            blocked,
            Field::Toggle(s.stop_first),
            None,
        )?;
        y += 34.;
    }
    let clearance = s.clearance(units);
    button(
        p,
        (
            "inspect-check",
            "Check current interference",
            "Check current",
        ),
        Action::Check,
        (10., y, half),
        blocked || clearance.is_err(),
        Field::None,
        None,
    )?;
    if has_study {
        button(
            p,
            ("inspect-swept", "Check swept collisions", "Swept study"),
            Action::Swept,
            (16. + half, y, half),
            blocked || clearance.is_err() || s.sample_rate().is_err() || s.study.is_none(),
            Field::None,
            None,
        )?;
    } else {
        measure_pair(p, 16. + half, y)?;
    }
    y += 38.;
    if let Some(error) = clearance
        .err()
        .or_else(|| {
            if has_study {
                s.sample_rate().err()
            } else {
                None
            }
        })
        .or_else(|| s.error.clone())
    {
        p.text("inspect-error", &error, (10., y, width - 20., 42.), 10.);
        y += 48.;
    }
    if let Some(report) = &s.report {
        // The broad phase may skip distant pairs. Only report distances
        // the kernel actually measured. Keep warnings ahead of clear pairs.
        let flagged = report
            .pairs
            .iter()
            .filter(|p| p.interfering || p.below_clearance);
        let count = flagged.clone().count();
        let clear = report
            .pairs
            .iter()
            .filter(|p| !p.interfering && !p.below_clearance);
        let limit = s.clearance(units).ok();
        let overlap = report.pairs.iter().any(|pair| pair.interfering);
        let touching = report
            .pairs
            .iter()
            .any(|pair| pair.minimum_clearance_mm == 0.);
        let equality = |gap: f64| limit.is_some_and(|v| (v - gap).abs() <= 1e-7);
        let on_limit = report
            .pairs
            .iter()
            .any(|pair| equality(pair.minimum_clearance_mm));
        let rows = flagged
            .chain(clear)
            .take(20)
            .map(|pair| {
                let names = format!(
                    "O{}/B{} ↔ O{}/B{}",
                    pair.occurrence_a.0, pair.body_a.0, pair.occurrence_b.0, pair.body_b.0
                );
                let result = if pair.interfering {
                    format!("Overlap {} mm³", quantity(pair.overlap_volume_mm3))
                } else {
                    let gap = pair.minimum_clearance_mm;
                    let kind = if gap == 0. {
                        "Zero gap"
                    } else if pair.below_clearance && equality(gap) {
                        "At limit"
                    } else if pair.below_clearance {
                        "Gap below limit"
                    } else {
                        "Clearance"
                    };
                    format!("{kind} · {} mm", quantity(gap))
                };
                if width >= 260. && names.chars().count() + result.chars().count() <= 36 {
                    (format!("{names}    {result}"), 24.)
                } else {
                    (format!("{names}\n{result}"), 42.)
                }
            })
            .collect::<Vec<_>>();
        let summary = if count > rows.len() {
            format!("{} flagged · first {} shown", count, rows.len())
        } else if count > 0 && report.pairs.len() > rows.len() {
            format!("{count} flagged · some clear pairs omitted")
        } else if !report.exact && !rows.is_empty() {
            "Approximate. Verify small gaps on solids.".into()
        } else if overlap {
            "Shared volume. Changing the limit won’t fix it.".into()
        } else if touching {
            "Zero gap. No overlap volume detected.".into()
        } else if on_limit && count > 0 {
            "The warning includes equality.".into()
        } else if count > 0 {
            "A gap remains. It falls short of the limit.".into()
        } else if rows.is_empty() {
            if placed.len() < 2 {
                "Show two bodies, then check again.".into()
            } else {
                "No pair in this search range.".into()
            }
        } else if report.pairs.len() > rows.len() {
            format!(
                "No flags · showing {} of {} measured",
                rows.len(),
                report.pairs.len()
            )
        } else {
            "Clear here. Check motion separately.".into()
        };
        p.card(
            "static-result-card",
            y - 4.,
            width,
            50. + rows.iter().map(|(_, h)| h).sum::<f32>(),
        );
        p.text(
            "inspect-result-title",
            if report.exact {
                "STATIC RESULT · EXACT OCCT"
            } else {
                "STATIC RESULT · MESH FALLBACK"
            },
            (10., y, width - 20., 20.),
            10.,
        );
        y += 22.;
        p.text("inspect-clear", &summary, (10., y, width - 20., 22.), 10.);
        y += 24.;
        for (i, (label, height)) in rows.into_iter().enumerate() {
            let key = format!("inspect-pair-{i}");
            p.text(&key, &label, (10., y, width - 20., height - 4.), 10.);
            if i < count {
                p.warning(&key);
            }
            y += height;
        }
    }
    if let Some(report) = &s.swept {
        let compare = report.first_flag.is_some();
        let missed = s.missed_key(a);
        let advice = if missed.is_some() {
            76.
        } else if report.events.is_empty() {
            32.
        } else {
            0.
        };
        let show_events = !compare || !s.stop_first || report.events.len() > 1;
        let rows = if show_events {
            report.events.len().min(8)
        } else {
            0
        };
        let timing = !s.stop_first
            && report
                .events
                .iter()
                .take(rows)
                .any(|event| event.runs.is_some());
        let row_height = if timing { 94. } else { 56. };
        let extremes = report
            .events
            .iter()
            .take(rows)
            .filter(|event| !s.stop_first && event.extreme_time_seconds.is_some())
            .count();
        p.card(
            "swept-result-card",
            y - 4.,
            width,
            56. + advice
                + row_height * rows as f32
                + extremes as f32 * 36.
                + if compare { 98. } else { 0. },
        );
        p.text(
            "swept-result-title",
            &format!(
                "SWEEP · {} Hz · {} {} SAMPLES",
                s.sample_rate.trim(),
                report.sample_count,
                if report.exact { "EXACT" } else { "MESH" }
            ),
            (10., y, width - 20., 20.),
            10.,
        );
        y += 24.;
        p.text(
            "swept-result-summary",
            &if compare && report.events.len() <= 8 {
                format!(
                    "{} · {} mm",
                    swept_summary(report.events.len()),
                    quantity(s.clearance(units)?)
                )
            } else {
                swept_summary(report.events.len())
            },
            (10., y, width - 20., 24.),
            10.,
        );
        y += 28.;
        if let Some(key) = missed {
            let times = format!(
                "Skipped a key at {:.4} s\nSamples at {:.4} and {:.4} s",
                key.time, key.before, key.after
            );
            p.text("skipped-key", &times, (10., y, width - 20., 38.), 11.);
            if let Some(rate) = key.finer {
                let title = format!("Sweep at {rate} Hz");
                button(
                    p,
                    ("inspect-refine", &title, &title),
                    Action::Refine(s.swept_generation),
                    (10., y + 40., width - 20.),
                    blocked,
                    Field::None,
                    None,
                )?;
            } else {
                p.text(
                    "skipped-view",
                    "In Motion, use View beside that key.",
                    (10., y + 40., width - 20., 32.),
                    10.,
                );
            }
        } else if report.events.is_empty() {
            p.text(
                "between-samples",
                "A short crossing can fall between samples.",
                (10., y, width - 20., 30.),
                10.,
            );
        }
        y += advice;
        if compare {
            let unavailable = blocked || super::super::super::measure::active(p.world);
            comparison(p, s, y, width, unavailable, None)?;
            y += 98.;
        }
        for (i, event) in report.events.iter().take(rows).enumerate() {
            if compare && report.events.len() == 1 {
                let result = sampled_extreme(event);
                p.text(
                    "sweep-extreme",
                    &format!("Samples · {result}"),
                    (12., y, width - 24., 20.),
                    10.,
                );
                p.text(
                    "sweep-last",
                    &format!("Last flag at {:.4} s", event.last_time_seconds),
                    (12., y + 22., width - 24., 20.),
                    10.,
                );
            } else {
                p.text(
                    &format!("swept-event-{i}"),
                    &swept_sample(event),
                    (10., y, width - 20., 52.),
                    11.,
                );
            }
            if let Some(runs) = event.runs.filter(|_| timing) {
                let first = runs.longest_start_seconds;
                let last = runs.longest_end_seconds;
                let label = if last == first {
                    format!(
                        "Isolated flags · {}\nNo flags on adjacent samples.",
                        runs.run_count
                    )
                } else {
                    format!(
                        "Flagged runs {} · longest {:.4} s\nConsecutive samples {:.4} to {:.4} s",
                        runs.run_count,
                        last - first,
                        first,
                        last
                    )
                };
                p.text(
                    &format!("swept-span-{i}"),
                    &label,
                    (12., y + 50., width - 24., 40.),
                    10.,
                );
            }
            y += row_height;
            if let Some(time) = event.extreme_time_seconds.filter(|_| !s.stop_first) {
                let kind = if event.maximum_overlap_volume_mm3 > 1e-7 {
                    "peak overlap"
                } else {
                    "closest gap"
                };
                let title = format!("View {kind} at {time:.4} s");
                let label = format!(
                    "{title} for O{}/B{} and O{}/B{}",
                    event.occurrence_a.0, event.body_a.0, event.occurrence_b.0, event.body_b.0
                );
                let unavailable = blocked || super::super::super::measure::active(p.world);
                p.button(
                    (&format!("view-extreme-{i}"), &label, Some(&title)),
                    Command::ViewSample {
                        generation: s.swept_generation,
                        target: Sample::Extreme(i),
                    },
                    (10., y, width - 20., 28.),
                    None,
                    (unavailable, None),
                    Field::None,
                )?;
                y += 36.;
            }
        }
    }
    y += 12.;
    p.heading(
        "contacts-title",
        "BODY PAIR & CONTACT STOPS",
        Icon::TimerReset,
        y,
        width,
    );
    y += 28.;
    choice(
        p,
        (s, a, &placed),
        Choice::First,
        "First contact body",
        &mut y,
        width,
        blocked,
    )?;
    choice(
        p,
        (s, a, &placed),
        Choice::Second,
        "Second contact body",
        &mut y,
        width,
        blocked,
    )?;
    let stop_rect = if has_study {
        measure_pair(p, 10., y)?;
        (16. + half, y, half)
    } else {
        (10., y, width - 20.)
    };
    button(
        p,
        ("contact-create", "Create physical stop", "Create stop"),
        Action::CreateContact,
        stop_rect,
        blocked || pair.is_none() || s.clearance(units).is_err(),
        Field::None,
        None,
    )?;
    y += 40.;
    for c in &a.contact_sets {
        let draft = &s.contacts[&c.id.0];
        p.card(&format!("contact-{}-card", c.id.0), y - 4., width, 150.);
        let key = format!("contact-{}", c.id.0);
        input(
            p,
            &format!("{key}-name"),
            &format!("Contact {} name", c.id.0),
            &draft.name,
            Edit::ContactName(c.id.0),
            (10., y, width - 54.),
            blocked,
        )?;
        button(
            p,
            (
                &format!("{key}-delete"),
                &format!("Delete contact {}", c.id.0),
                "×",
            ),
            Action::Delete(c.id.0),
            (width - 38., y, 28.),
            blocked,
            Field::None,
            None,
        )?;
        y += 34.;
        p.text(
            &format!("{key}-bodies"),
            &format!(
                "O{}/B{} ↔ O{}/B{}",
                c.occurrence_a.0, c.body_a.0, c.occurrence_b.0, c.body_b.0
            ),
            (10., y, width - 20., 18.),
            9.,
        );
        y += 22.;
        button(
            p,
            (
                &format!("{key}-enabled"),
                &format!("Contact {} enabled", c.id.0),
                "Enabled",
            ),
            Action::Enabled(c.id.0),
            (10., y, half),
            blocked,
            Field::Toggle(c.enabled),
            None,
        )?;
        button(
            p,
            (
                &format!("{key}-stop"),
                &format!("Contact {} stops motion", c.id.0),
                "Stop motion",
            ),
            Action::Stop(c.id.0),
            (16. + half, y, half),
            blocked,
            Field::Toggle(c.stop_motion),
            None,
        )?;
        y += 34.;
        p.text(
            &format!("{key}-clearance-label"),
            "CLEARANCE",
            (10., y, half, 18.),
            9.,
        );
        y += 20.;
        input(
            p,
            &format!("{key}-clearance"),
            &format!("Contact {} clearance", c.id.0),
            draft.clearance.text(),
            Edit::ContactClearance(c.id.0),
            (10., y, half),
            blocked,
        )?;
        let invalid = draft.name.trim().is_empty()
            || draft
                .clearance
                .evaluate(units, &[])
                .map_or(true, |v| v < 0.);
        button(
            p,
            (
                &format!("{key}-apply"),
                &format!("Apply contact {}", c.id.0),
                "Apply changes",
            ),
            Action::ApplyContact(c.id.0),
            (16. + half, y, half),
            blocked || invalid,
            Field::None,
            None,
        )?;
        y += 44.;
    }
    Ok(y)
}

#[cfg(test)]
mod sampled_limits {
    use super::*;
    use limo_cad_core::BodyId;
    use limo_cad_sketch::OccurrenceId;

    #[test]
    fn a_flagged_pair_can_have_a_gap_and_separate_visits() {
        let mut event = SweptCollisionEventDto {
            occurrence_a: OccurrenceId(1),
            body_a: BodyId(1),
            occurrence_b: OccurrenceId(2),
            body_b: BodyId(2),
            first_time_seconds: 0.7,
            last_time_seconds: 0.7,
            extreme_time_seconds: None,
            minimum_clearance_mm: 0.4,
            maximum_overlap_volume_mm3: 0.,
            runs: None,
        };
        assert_eq!(swept_summary(0), "No sample reached the limit.");
        assert_eq!(swept_summary(1), "1 pair reached the limit");
        assert!(swept_summary(9).contains("First 8"));
        assert_eq!(
            swept_sample(&event),
            "O1/B1 ↔ O2/B2\nSample at 0.7000 s\nMin gap 0.400 mm · No overlap found"
        );
        event.minimum_clearance_mm = 0.0002;
        assert!(swept_sample(&event).contains("<0.001 mm"));
        event.minimum_clearance_mm = 0.;
        assert!(swept_sample(&event).contains("0.000 mm · No overlap found"));
        event.last_time_seconds = 1.;
        event.maximum_overlap_volume_mm3 = 88.;
        assert_eq!(
            swept_sample(&event),
            "O1/B1 ↔ O2/B2\nFirst 0.7000 s · Last 1.0000 s\nPeak overlap 88.000 mm³"
        );
    }
}
