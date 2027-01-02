use super::*;
use limo_cad_core::EdgeId;
use limo_cad_occt::measurement::MeasurementProperties;

#[test]
fn compact_measure_panel_can_leave_the_entire_canvas_clear() {
    for width in [1200. / 1.75, 1200. / 1.5] {
        assert!(panel::fits_over_browser(width));
        assert!(12. + panel::panel_width(width) <= 240.);
    }
    assert!(!panel::fits_over_browser(1360.));
}

fn selected(occurrence: Option<u64>) -> MeasurementSelection {
    MeasurementSelection {
        body_id: BodyId(1),
        occurrence_id: occurrence,
        target: MeasurementTarget::Edge { edge_id: EdgeId(2) },
    }
}
#[test]
fn measure_units_scale_area_volume_and_signed_deltas_without_rounding_source_values() {
    let mut state = State {
        secondary: "mm".into(),
        precision: "4".into(),
        ..default()
    };
    assert_eq!(
        readout::format_value(25.4, 1, UnitSystem::In, &state),
        "1.0000 in (25.4000 mm)"
    );
    assert_eq!(
        readout::format_value(25.4f64.powi(2), 2, UnitSystem::In, &state),
        "1.0000 in² (645.1600 mm²)"
    );
    assert_eq!(
        readout::format_value(25.4f64.powi(3), 3, UnitSystem::In, &state),
        "1.0000 in³ (16387.0640 mm³)"
    );
    assert_eq!(
        readout::format_value(-0.00001, 1, UnitSystem::Mm, &state),
        "0.0000 mm"
    );
    assert_eq!(
        readout::format_value(32.125, 0, UnitSystem::Mm, &state),
        "32.1250°"
    );
    state.selections = vec![selected(Some(3)), selected(Some(4))];
    state.instances = Arc::new(vec![limo_cad_sketch::InstanceBodyPoseDto {
        occurrence_id: limo_cad_sketch::OccurrenceId(3),
        component_id: limo_cad_sketch::ComponentId(1),
        body_id: BodyId(1),
        translation: [0.; 3],
        rotation: DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2).to_array(),
        visible: true,
    }]);
    state.delta = "first".into();
    state.precision = "3".into();
    state.report = Some(MeasurementReport {
        distance: Some(5.),
        closest_points: Some([[0., 0., 0.], [3., 4., 0.]]),
        selections: vec![MeasurementProperties::default(); 2],
        ..default()
    });
    let before = state.report.clone();
    let values = rows(&state, UnitSystem::Mm);
    assert_eq!(
        values.iter().find(|r| r.label == "Δ X").unwrap().value,
        "4.000 mm"
    );
    assert_eq!(
        values.iter().find(|r| r.label == "Δ Y").unwrap().value,
        "-3.000 mm"
    );
    assert_eq!(
        state.report, before,
        "Formatting must preserve canonical results"
    );
}

#[test]
fn missed_pick_preserves_the_reading_and_does_not_mask_a_diagnostic() {
    let mut state = State::default();
    state.choose(Field::Filter, "vertex".into());
    state.missed_pick();
    assert!(state.message.contains("Pick a corner"));
    let mut corner = selected(None);
    corner.target = MeasurementTarget::Vertex {
        edge_id: EdgeId(2),
        end: false,
    };
    state.select(corner.clone());
    assert!(state.message.is_empty());
    state.message = "Measuring…".into();
    state.missed_pick();
    assert_eq!(state.message, "Measuring…");
    state.report = Some(MeasurementReport::default());
    state.message.clear();
    let generation = state.generation;
    state.missed_pick();
    assert_eq!(state.message, "Missed. First corner kept.");
    assert_eq!(state.generation, generation);
    assert!(state.report.is_some());
    assert_eq!(state.selections, [corner]);
    state.clear();
    assert!(state.message.is_empty());
}

#[test]
fn copy_uses_the_visible_signed_units_and_rejects_stale_or_header_rows() {
    let mut state = State {
        selections: vec![selected(Some(3)), selected(Some(4))],
        report: Some(MeasurementReport {
            distance: Some(25.4),
            closest_points: Some([[0., 25.4, 0.], [0.; 3]]),
            selections: vec![MeasurementProperties::default(); 2],
            ..default()
        }),
        delta: "global".into(),
        secondary: "in".into(),
        precision: "2".into(),
        ..default()
    };
    let original = state.report.clone();
    let mut clipboard = String::from("private");
    let mut save = |value| {
        clipboard = value;
        Ok(())
    };
    copy_result(&state, UnitSystem::Mm, 2, &mut save).unwrap();
    assert!(copy_result(&state, UnitSystem::Mm, 4, &mut save).is_err());
    let busy = copy_result(&state, UnitSystem::Mm, 0, |_| Err("busy".into()));
    assert_eq!(busy.unwrap_err(), "busy");
    assert_eq!(state.report, original);
    state.clear();
    assert!(copy_result(&state, UnitSystem::Mm, 2, &mut save).is_err());
    assert_eq!(clipboard, "-25.40 mm (-1.00 in)");
}

#[test]
fn measure_selections_do_not_count_parent_bodies_or_alias_repeated_occurrences() {
    let scene: limo_cad_solid::SolidSceneDto=serde_json::from_value(json!({"bodies":[{"id":1,"feature_id":1,"name":"Part","mesh":{"positions":[],"normals":[],"indices":[]},"faces":[],"edges":[{"id":2,"key":"edge:0","points":[]}]}],"errors":[]})).unwrap();
    let view = ViewportPresentation {
        selected_body_ids: vec![1],
        selected_edge_ids: vec![2],
        selected_occurrence_id: Some(3),
        ..default()
    };
    let mut state = State {
        selections: initial(&view, &scene),
        ..default()
    };
    assert_eq!(state.selections, vec![selected(Some(3))]);
    state.select(selected(Some(4)));
    assert_eq!(
        state.selections.len(),
        2,
        "Two occurrences of one source edge are distinct measurements"
    );
    state.report = Some(MeasurementReport::default());
    state.select(selected(Some(3)));
    assert_eq!(state.selections, vec![selected(Some(4))]);
    assert!(state.report.is_none());
    state.select(selected(Some(5)));
    state.select(selected(Some(6)));
    assert_eq!(
        state.selections,
        vec![selected(Some(6))],
        "The third distinct pick starts a new measurement"
    );
}

#[test]
fn measure_panel_retains_controls_exposes_copy_values_and_scrolls_within_its_card() {
    let mut world = World::new();
    world.init_resource::<ViewportUiAssets>();
    let camera = world.spawn_empty().id();
    let mut state = State {
        visible: true,
        selections: vec![selected(None), selected(None)],
        secondary: "in".into(),
        ..default()
    };
    let properties = MeasurementProperties {
        length: Some(25.4),
        radius: Some(12.7),
        center: Some([0., 0., 3.]),
        ..default()
    };
    state.report = Some(MeasurementReport {
        selections: vec![properties.clone(), properties],
        distance: Some(3.),
        closest_points: Some([[0., 0., 0.], [0., 0., 3.]]),
        center_distance: Some(3.),
        maximum_distance: Some(25.576942741698785),
        ..default()
    });
    state.widgets.begin();
    paint(&mut world, camera, &mut state, UnitSystem::Mm, 1000., 600.).unwrap();
    state.widgets.finish(&mut world);
    let precision = state.widgets.entity("measure-field-1").unwrap();
    let binding = world.get::<InterfaceControl>(precision).unwrap().binding;
    let distance = state.widgets.entity("measure-row-0").unwrap();
    assert_eq!(
        world.get::<InterfaceControl>(distance).unwrap().label,
        "Copy Minimum distance: 3.000 mm (0.118 in)"
    );
    assert!(
        state.widgets.entity("measure-down").is_some(),
        "Long results need scrolling"
    );
    state.scroll = usize::MAX;
    state.generation += 1;
    state.widgets.begin();
    paint(&mut world, camera, &mut state, UnitSystem::Mm, 1000., 600.).unwrap();
    state.widgets.finish(&mut world);
    assert_eq!(state.widgets.entity("measure-field-1"), Some(precision));
    assert!(
        world.get::<InterfaceControl>(precision).unwrap().binding > binding,
        "Retained controls must reject their previous result generation"
    );
    assert!(state.widgets.entity("measure-row-0").is_none());
    let last = rows(&state, UnitSystem::Mm).len() - 1;
    let row = state
        .widgets
        .entity(&format!("measure-row-{last}"))
        .unwrap();
    let bounds = world.get::<Node>(row).unwrap();
    let Val::Px(top) = bounds.top else {
        panic!("pixel top")
    };
    let Val::Px(h) = bounds.height else {
        panic!("pixel height")
    };
    assert!(
        top + h <= 600. - 72. - 56.,
        "Results must stay above the footer and scroll controls"
    );
}

#[test]
fn measure_overlay_highlights_the_correct_extremum_reuses_idle_guides_and_preserves_preview() {
    let mut app = native_viewport::interface_scene_fixture();
    let world = app.world_mut();
    world.init_resource::<ViewportUiAssets>();
    let session = native_viewport::interface_view(world).0.to_string();
    let owner = DocumentContext {
        window_id: "qa".into(),
        document_id: session.clone(),
        epoch: 0,
    };
    native_viewport::apply_interface_preview(
        world,
        &session,
        native_viewport::ViewportPreview {
            marker: Some(native_viewport::ViewportSnapMarker {
                position: [7., 8., 9.],
                kind: native_viewport::ViewportSnapKind::Point,
            }),
            ..default()
        },
    )
    .unwrap();
    let preview = native_viewport::interface_preview_snapshot(world);
    let camera = world.spawn_empty().id();
    let mut state = State {
        visible: true,
        selections: vec![selected(None), selected(None)],
        ..default()
    };
    state.report = Some(MeasurementReport {
        selections: vec![MeasurementProperties::default(); 2],
        distance: Some(3.),
        closest_points: Some([[0., 0., 0.], [0., 0., 3.]]),
        center_distance: Some(3.),
        center_points: Some([[5., 0., 0.], [5., 0., 3.]]),
        maximum_distance: Some(5.),
        maximum_points: Some([[3., 0., 0.], [7., 0., 3.]]),
        ..default()
    });
    state.widgets.begin();
    paint(world, camera, &mut state, UnitSystem::Mm, 1200., 900.).unwrap();
    state.widgets.finish(world);
    let maximum = state.widgets.entity("measure-row-2").unwrap();
    world
        .entity_mut(maximum)
        .insert(bevy::picking::hover::Hovered(true));
    world.insert_resource(state);
    present(world, &owner).unwrap();
    let first = native_viewport::interface_view(world)
        .2
        .measurement_lines
        .clone();
    assert!(first
        .iter()
        .any(|line| line.points == [3., 0., 0., 7., 0., 3.]
            && line.label.as_deref() == Some("Max: 5.000 mm")));
    assert!(
        !first
            .iter()
            .any(|line| line.points == [5., 0., 0., 5., 0., 3.]),
        "Maximum distance must not highlight the center distance"
    );
    present(world, &owner).unwrap();
    assert!(Arc::ptr_eq(
        &first,
        &native_viewport::interface_view(world).2.measurement_lines
    ));
    world
        .entity_mut(maximum)
        .insert(bevy::picking::hover::Hovered(false));
    let center = world
        .resource::<State>()
        .widgets
        .entity("measure-row-1")
        .unwrap();
    world
        .entity_mut(center)
        .insert(bevy::picking::hover::Hovered(true));
    present(world, &owner).unwrap();
    assert!(native_viewport::interface_view(world)
        .2
        .measurement_lines
        .iter()
        .any(|line| {
            line.points == [5., 0., 0., 5., 0., 3.]
                && line.label.as_deref() == Some("Center: 3.000 mm")
        }));
    world.resource_mut::<State>().owner = Some(owner.clone());
    clear_current(world, &owner).unwrap();
    present(world, &owner).unwrap();
    assert!(native_viewport::interface_view(world)
        .2
        .measurement_lines
        .is_empty());
    assert!(
        Arc::ptr_eq(
            &preview,
            &native_viewport::interface_preview_snapshot(world)
        ),
        "Read-only measurement guides must not replace modeling previews"
    );
    let original = ViewportPresentation {
        selected_body_ids: vec![1],
        selected_occurrence_id: Some(3),
        ..default()
    };
    world.resource_mut::<State>().original = Some(original);
    assert!(escape(world, &owner).unwrap());
    assert!(!active(world));
    assert_eq!(
        native_viewport::interface_view(world).2.selected_body_ids,
        vec![1]
    );
    assert_eq!(
        native_viewport::interface_view(world)
            .2
            .selected_occurrence_id,
        Some(3)
    );
    let (_, _, mut view, _) = native_viewport::interface_view_snapshot(world);
    view.body_poses = Arc::new(vec![limo_cad_sketch::BodyPoseDto {
        body_id: BodyId(1),
        translation: [10., 0., 0.],
        rotation: [0., 0., 0., 1.],
    }]);
    super::super::super::clear_selection(&mut view);
    native_viewport::apply_interface_view(world, &session, None, Some(view)).unwrap();
    let mut state = world.resource_mut::<State>();
    state.visible = true;
    state.original = Some(ViewportPresentation {
        selected_body_ids: vec![1],
        ..default()
    });
    assert!(escape(world, &owner).unwrap());
    assert!(
        native_viewport::interface_view(world)
            .2
            .selected_body_ids
            .is_empty(),
        "Closing must not restore preselection after a placement change"
    );
}

#[test]
fn measure_connection_labels_match_panel_units_precision_and_signed_local_deltas() {
    let mut app = native_viewport::interface_scene_fixture();
    let world = app.world_mut();
    world.init_resource::<ViewportUiAssets>();
    let owner = DocumentContext {
        window_id: "qa".into(),
        document_id: native_viewport::interface_view(world).0.into(),
        epoch: 0,
    };
    let mut state = State {
        visible: true,
        selections: vec![selected(Some(3)), selected(Some(4))],
        instances: Arc::new(vec![limo_cad_sketch::InstanceBodyPoseDto {
            occurrence_id: limo_cad_sketch::OccurrenceId(3),
            component_id: limo_cad_sketch::ComponentId(1),
            body_id: BodyId(1),
            translation: [0.; 3],
            rotation: DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2).to_array(),
            visible: true,
        }]),
        delta: "first".into(),
        precision: "4".into(),
        secondary: "mm".into(),
        report: Some(MeasurementReport {
            distance: Some(127.000001),
            closest_points: Some([[0.; 3], [76.2, 101.6, 0.]]),
            selections: vec![MeasurementProperties::default(); 2],
            ..default()
        }),
        ..default()
    };
    let source = state.report.clone();
    let camera = world.spawn_empty().id();
    paint(world, camera, &mut state, UnitSystem::In, 1200., 900.).unwrap();
    world.insert_resource(state);
    present(world, &owner).unwrap();
    let labels: Vec<_> = native_viewport::interface_view(world)
        .2
        .measurement_lines
        .iter()
        .filter_map(|line| line.label.clone())
        .collect();
    assert_eq!(
        labels,
        vec![
            "5.0000 in (127.0000 mm)",
            "Δ X: 4.0000 in (101.6000 mm)",
            "Δ Y: -3.0000 in (-76.2000 mm)",
            "Δ Z: 0.0000 in (0.0000 mm)"
        ]
    );
    assert_eq!(world.resource::<State>().report, source);
    // A document-unit change must refresh the retained overlay even without a
    // new measurement result or panel generation.
    world.resource_mut::<State>().units = UnitSystem::Cm;
    present(world, &owner).unwrap();
    assert_eq!(
        native_viewport::interface_view(world)
            .2
            .measurement_lines
            .iter()
            .find_map(|line| line.label.as_deref()),
        Some("12.7000 cm (127.0000 mm)")
    );
    let mut state = world.resource_mut::<State>();
    state.precision = "6".into();
    state.units = UnitSystem::Mm;
    state.secondary = "none".into();
    state.generation += 1;
    present(world, &owner).unwrap();
    assert_eq!(
        native_viewport::interface_view(world)
            .2
            .measurement_lines
            .iter()
            .find_map(|line| line.label.as_deref()),
        Some("127.000001 mm")
    );
}

#[test]
fn rim_demo_ends_on_reselection_or_invalidation() {
    let mut state = State {
        rim_trace: Some(true),
        ..default()
    };
    state.select(selected(None));
    assert_eq!(state.rim_trace, None);
    state.rim_trace = Some(false);
    state.invalidate();
    assert_eq!(state.rim_trace, None);
}

#[test]
fn scaled_measure_keeps_a_centered_rim_pickable_and_exactly_one_trace_selected() {
    let mut world = World::new();
    world.init_resource::<ViewportUiAssets>();
    let camera = world.spawn_empty().id();
    let mut state = State {
        visible: true,
        selections: vec![selected(None)],
        report: Some(MeasurementReport {
            selections: vec![MeasurementProperties {
                radius: Some(3.15),
                length: Some(19.792),
                ..default()
            }],
            ..default()
        }),
        ..default()
    };
    for scale in [1., 1.5, 1.75] {
        let (width, height) = (1360. / scale, 860. / scale);
        state.rim_trace = None;
        state.widgets.begin();
        paint(
            &mut world,
            camera,
            &mut state,
            UnitSystem::Mm,
            width,
            height,
        )
        .unwrap();
        state.widgets.finish(&mut world);
        for label in ["Length", "Radius", "Diameter"] {
            let index = rows(&state, UnitSystem::Mm)
                .iter()
                .position(|row| row.label == label)
                .unwrap();
            assert!(
                state
                    .widgets
                    .entity(&format!("measure-row-{index}"))
                    .is_some(),
                "{label} belongs on the first page at {scale}"
            );
        }
        state.choose(Field::Precision, "6".into());
        state.choose(Field::Secondary, "in".into());
        state.widgets.begin();
        paint(
            &mut world,
            camera,
            &mut state,
            UnitSystem::Mm,
            width,
            height,
        )
        .unwrap();
        state.widgets.finish(&mut world);
        for index in 1..=3 {
            let e = state
                .widgets
                .entity(&format!("measure-row-{index}"))
                .expect("paired rim on first page");
            let value = &world.get::<InterfaceControl>(e).unwrap().label;
            assert!(
                value.contains(" mm (") && value.ends_with(" in)"),
                "{value}"
            );
        }
        state.choose(Field::Precision, "3".into());
        state.choose(Field::Secondary, "none".into());
        for diameter in [false, true, false] {
            state.rim_trace = Some(diameter);
            state.widgets.begin();
            paint(
                &mut world,
                camera,
                &mut state,
                UnitSystem::Mm,
                width,
                height,
            )
            .unwrap();
            state.widgets.finish(&mut world);
            let panel = world
                .get::<Node>(state.widgets.entity("measure-panel").unwrap())
                .unwrap();
            let Val::Px(left) = panel.left else {
                panic!("pixel left")
            };
            assert!(
                left > (width + 240.) * 0.5 + 32.,
                "Keep both sides of the rim accessible at {scale}"
            );
            for (key, selected) in [("Trace radius", !diameter), ("Trace diameter", diameter)] {
                let entity = state.widgets.entity(key).unwrap();
                assert_eq!(
                    world.get::<InterfaceControl>(entity).unwrap().selected,
                    Some(selected)
                );
            }
            let value = world
                .get::<Node>(state.widgets.entity("measure-trace-reading").unwrap())
                .unwrap();
            let Val::Px(top) = value.top else {
                panic!("pixel top")
            };
            assert!(top + 21. <= height - 72. - 56.);
        }
    }
}

#[test]
fn secondary_rounding_can_hide_a_nonzero_difference_without_changing_metric_digits() {
    let mut state = State::default();
    state.select(selected(None));
    state.choose(Field::Secondary, "in".into());
    state.choose(Field::Precision, "0".into());
    state.report = Some(MeasurementReport {
        selections: vec![MeasurementProperties {
            radius: Some(10.),
            ..default()
        }],
        ..default()
    });
    let whole = readout::reading(&state).unwrap();
    assert_eq!(whole.shown, "20 mm (1 in)");
    assert!(!whole.rounded && !whole.below_display && whole.finer.is_none());
    assert_eq!(
        whole.secondary_finer.as_deref(),
        Some("20.000 mm (0.787 in)")
    );

    state.choose(Field::Precision, "1".into());
    state.report.as_mut().unwrap().selections[0].radius = Some(12.7);
    let inch = readout::reading(&state).unwrap();
    assert_eq!(inch.shown, "25.4 mm (1.0 in)");
    assert!(!inch.rounded && inch.secondary_finer.is_none() && inch.finer.is_none());

    state.choose(Field::Precision, "6".into());
    state.report.as_mut().unwrap().selections[0].radius = Some(0.0000005);
    let tiny = readout::reading(&state).unwrap();
    assert_eq!(tiny.shown, "0.000001 mm (0.000000 in)");
    assert!(tiny.below_display && tiny.finer.is_none() && tiny.secondary_finer.is_none());
}

#[test]
fn measure_display_changes_do_not_cancel_a_pending_pick_or_change_the_answer() {
    let mut state = State::default();
    state.select(selected(None));
    let pending = state.selection_generation;
    let old_controls = state.generation;
    state.message = "Measuring…".into();
    state.choose(Field::Precision, "0".into());
    state.choose(Field::Secondary, "in".into());
    state.choose(Field::Delta, "none".into());
    assert_eq!(pending, state.selection_generation);
    assert_ne!(old_controls, state.generation);
    assert_eq!(state.message, "Measuring…");
    state.report = Some(MeasurementReport {
        selections: vec![MeasurementProperties {
            radius: Some(3.15),
            ..default()
        }],
        ..default()
    });
    let whole = readout::reading(&state).unwrap();
    assert_eq!(whole.shown, "6 mm (0 in)");
    assert!(whole.rounded);
    assert_eq!(whole.finer.as_deref(), Some("6.300 mm (0.248 in)"));
    assert_eq!(whole.metric, "6.3 mm");
    let mut receipt = workspace::DocumentReceipt {
        owner: DocumentContext {
            window_id: "qa".into(),
            document_id: "part".into(),
            epoch: 3,
        },
        revision: 7,
    };
    state.owner = Some(receipt.owner.clone());
    state.revision = receipt.revision;
    state.visible = true;
    let mut world = World::new();
    world.insert_resource(state);
    let pick = history_pick(&world, &receipt, BodyId(1)).unwrap();
    assert!(pick.line.contains("6.3 mm"), "{}", pick.line);
    assert!(history_pick(&world, &receipt, BodyId(2)).is_none());
    receipt.revision += 1;
    assert!(history_pick(&world, &receipt, BodyId(1)).is_none());
    receipt.revision -= 1;
    receipt.owner.epoch += 1;
    assert!(history_pick(&world, &receipt, BodyId(1)).is_none());
    let mut state = world.remove_resource::<State>().unwrap();
    state.choose(Field::Precision, "3".into());
    let precise = readout::reading(&state).unwrap();
    assert_eq!(precise.shown, "6.300 mm (0.248 in)");
    assert!(!precise.rounded);
    assert_eq!(precise.metric, whole.metric);
    assert!(precise.finer.is_none());
    state.choose(Field::Precision, "0".into());
    state.report.as_mut().unwrap().selections[0].radius = Some(3.);
    let exact = readout::reading(&state).unwrap();
    assert!(!exact.rounded);
    assert_eq!(exact.finer.as_deref(), Some("6.000 mm (0.236 in)"));
    state.report.as_mut().unwrap().selections[0].radius = Some(0.);
    let zero = readout::reading(&state).unwrap();
    assert!(zero.finer.is_none() && zero.secondary_finer.is_none() && !zero.below_display);
    state.choose(Field::Filter, "body".into());
    assert_ne!(pending, state.selection_generation);
    assert!(readout::reading(&state).is_none());
    assert!(state.selections.is_empty());
}
