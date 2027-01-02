//! Deterministic contracts for the native performance, independent of GPU timing.
use super::*;
use acting::{Cue, Director};

fn cue(expression: AnnieExpression) -> Cue {
    Cue {
        expression,
        tracking: true,
        gaze: Vec2::X,
        viseme: None,
    }
}

#[test]
fn every_joint_owns_one_indexed_surface_and_follows_an_existing_parent() {
    use bevy::mesh::VertexAttributeValues;
    let mut built = [false; COUNT];
    for part in sculpt::model() {
        assert!(!built[part.joint]);
        if let Some(parent) = part.parent {
            assert!(built[parent]);
        }
        built[part.joint] = true;
        let mesh = part.mesh;
        let count = mesh.count_vertices();
        assert!(count > 0);
        let indices = mesh.indices().unwrap();
        assert_eq!(indices.len() % 3, 0);
        assert!(indices.iter().all(|i| i < count));
        for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
            let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(attribute) else {
                panic!("absent surface channel")
            };
            assert_eq!(values.len(), count);
            assert!(values.iter().flatten().all(|v| v.is_finite()));
        }
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0));
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR));
    }
    assert!(built.into_iter().all(|v| v));
}

#[test]
fn approach_always_has_a_planted_foot_and_the_face_settles() {
    let now = Instant::now();
    let mut actor = Director::default();
    let target = cue(AnnieExpression::Question);
    let mut swung = [false; 2];
    for ms in (0..700).step_by(10) {
        let (pose, _) = actor.sample(now + Duration::from_millis(ms), target);
        let heels = [pose[FEET].translation.y, pose[FEET + 1].translation.y];
        assert!(heels.into_iter().any(|lift| lift < 0.001));
        for i in 0..2 {
            swung[i] |= heels[i] > 2.;
        }
    }
    assert_eq!(swung, [true, true]);
    let settled = actor.sample(now + Duration::from_secs(1), target);
    assert!(!settled.1);
    assert_eq!(settled, actor.sample(now + Duration::from_secs(20), target));
}

#[test]
fn wrong_prediction_and_explanation_change_the_silhouette_and_eyes() {
    let now = Instant::now();
    let mut actor = Director::default();
    let mut time = now;
    let mut hold = |expression| {
        actor.sample(time, cue(expression));
        time += Duration::from_secs(1);
        actor.sample(time, cue(expression)).0
    };
    let question = hold(AnnieExpression::Question);
    let curious = hold(AnnieExpression::Curious);
    let verified = hold(AnnieExpression::Encourage);
    let why = hold(AnnieExpression::Explain);
    // Test the visible silhouette in casting space, with the same shoulder
    // and elbow offsets as the rig. A changed joint alone can be imperceptible.
    let height = |j: &[Transform; COUNT]| {
        let arm = j[ARMS + 1].rotation;
        (arm * (Vec3::X * 16. + j[ELBOWS + 1].rotation * Vec3::new(0., -21., 1.5))).y
    };
    assert!(height(&verified) - height(&question) > 24.);
    assert!(verified[PUPILS].translation.x > question[PUPILS].translation.x);
    assert_ne!(question[LIDS + 1], curious[LIDS + 1]);
    assert_ne!(question[ELBOWS + 1], curious[ELBOWS + 1]);
    assert_ne!(question[PUPILS], curious[PUPILS]);
    assert!(verified[MOUTH].scale.y > question[MOUTH].scale.y);
    assert!(question[MOUTH].scale.y > curious[MOUTH].scale.y);
    assert!(why[FINGER].scale.y > verified[FINGER].scale.y);
}

#[test]
fn interrupted_speech_releases_the_jaw_without_resetting_the_question() {
    let now = Instant::now();
    let mut actor = Director::default();
    let mut c = cue(AnnieExpression::Question);
    actor.sample(now, c);
    let quiet = actor.sample(now + Duration::from_secs(1), c).0;
    let mut sound = |ms, viseme| {
        c.viseme = viseme;
        actor.sample(now + Duration::from_millis(ms), c);
        actor.sample(now + Duration::from_millis(ms + 90), c)
    };
    let open = sound(1200, Some(2)).0;
    let round = sound(1400, Some(7)).0;
    let closed = sound(1600, Some(21)).0;
    let muted = sound(1800, None);
    assert!(open[MOUTH].scale.x > round[MOUTH].scale.x);
    assert!(open[MOUTH].scale.y > closed[MOUTH].scale.y);
    assert_eq!(quiet, muted.0);
    assert!(!muted.1);
}

#[test]
fn dock_remains_peripheral_and_yields_depth_to_a_panned_part() {
    let size = Vec2::new(1120., 690.);
    let camera = CameraProjectionBasis {
        origin: Vec3::Z * 100.,
        forward: Vec3::NEG_Z,
        right: Vec3::X,
        up: Vec3::Y,
        tangent: 0.4,
        aspect: size.x / size.y,
    };
    let layout = Layout {
        min: Vec3::splat(-10.),
        max: Vec3::splat(10.),
        focus: Vec3::ZERO,
        requested: true,
    };
    let (center, width) = frame(&camera, layout, size, true);
    assert!(center.x < -0.7);
    assert!(width > frame(&camera, layout, size, false).1);
    let stage = Staging {
        center,
        width,
        joints: [Transform::IDENTITY; COUNT],
    };
    let clear = stage.place(&camera, layout);
    let full = stage.place(
        &camera,
        Layout {
            min: Vec3::new(-85., -50., -10.),
            ..layout
        },
    );
    assert!(clear.root.translation.z > layout.max.z);
    assert!(full.root.translation.z + 105. * full.root.scale.x < layout.min.z);
    for p in [Vec3::ZERO, Vec3::new(81., 93., 0.)] {
        let front = project(&camera, clear.root.transform_point(p)).unwrap().0;
        let back = project(&camera, full.root.transform_point(p)).unwrap().0;
        assert!(front.abs_diff_eq(back, 1e-5));
    }
}
