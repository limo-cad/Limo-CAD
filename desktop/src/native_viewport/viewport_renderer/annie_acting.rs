//! Short, interruptible performances. Every transition starts from the last
//! sampled pose. There is no idle timer and no work after a silent settle.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Cue {
    pub expression: AnnieExpression,
    pub viseme: Option<u8>,
    pub tracking: bool,
    pub gaze: Vec2,
}
type Joints = [Transform; COUNT];

#[derive(Default)]
pub(super) struct Director {
    start: Option<Instant>,
    last: Option<Cue>,
    from: Joints,
    shown: Joints,
    step: bool,
    speech: Option<Instant>,
    last_viseme: Option<u8>,
    mouth: Option<(Instant, Vec3)>,
}

impl Director {
    pub(super) fn sample(&mut self, now: Instant, cue: Cue) -> (Joints, bool) {
        if cue.viseme.is_none() {
            self.speech = None;
        }
        let speech = cue.viseme.is_some().then(|| {
            now.saturating_duration_since(*self.speech.get_or_insert(now))
                .as_secs_f32()
        });
        let entering = cue.tracking && !self.last.is_some_and(|old| old.tracking);
        if self
            .last
            .is_none_or(|old| old.expression != cue.expression || old.tracking != cue.tracking)
        {
            self.from = self.shown;
            if self.last.is_none() {
                self.from = pose(
                    Cue {
                        expression: AnnieExpression::Rest,
                        ..cue
                    },
                    0.,
                );
            }
            self.start = Some(now);
            self.step = entering;
        }
        self.last = Some(cue);
        let t = now
            .saturating_duration_since(self.start.unwrap_or(now))
            .as_secs_f32();
        let blink = if cue.tracking || cue.viseme.is_some() {
            let phase = speech
                .filter(|s| *s > 2.)
                .map_or(t - 0.18, |s| s % 3.7 - 2.64);
            ease(1. - (phase / 0.108).abs())
        } else {
            0.
        };
        let mut joints = pose(cue, blink);
        if self.last_viseme != cue.viseme {
            self.mouth = Some((now, self.shown[MOUTH].scale));
            self.last_viseme = cue.viseme;
        }
        if let Some((started, from)) = self.mouth {
            let mix = ease(now.saturating_duration_since(started).as_secs_f32() / 0.065);
            joints[MOUTH].scale = from.lerp(joints[MOUTH].scale, mix);
            if mix >= 1. {
                self.mouth = None;
            }
        }
        for (i, (joint, from)) in joints.iter_mut().zip(self.from).enumerate() {
            let mix = ease(
                t / if (PUPILS..BROWS).contains(&i) {
                    0.11
                } else {
                    0.42
                },
            );
            if mix < 1. {
                joint.translation = from.translation.lerp(joint.translation, mix);
                joint.rotation = from.rotation.slerp(joint.rotation, mix);
                joint.scale = from.scale.lerp(joint.scale, mix);
            }
        }
        if self.step && t < 0.62 {
            approach(&mut joints, t / 0.62);
        }
        if cue.expression == AnnieExpression::Encourage && (0.31..0.86).contains(&t) {
            let nod = ((t - 0.31) * PI / 0.55).sin().powi(2);
            joints[BODY].rotation *= Quat::from_rotation_x(0.095 * nod);
        }
        self.shown = joints;
        (
            joints,
            self.mouth.is_some()
                || t < 0.87
                || speech.is_some_and(|s| (2.51..2.78).contains(&(s % 3.7))),
        )
    }
}

fn approach(j: &mut Joints, t: f32) {
    let stride = 10.;
    let sway = (t * 2. * PI).sin();
    let advance = stride * (ease(t) - 1.);
    j[BODY].translation += Vec3::new(advance - 1.2 * sway, 1.5 * sway * sway, 0.);
    j[BODY].rotation *= Quat::from_rotation_z(0.035 * sway);
    for i in 0..2 {
        let phase = (t * 2. - (1 - i) as f32).clamp(0., 1.);
        let lift = 4. * (PI * phase).sin().powi(2);
        let offset = Vec3::new(stride * (ease(phase) - 1.), lift, 0.);
        j[FEET + i].translation = offset;
        j[SHINS + i].translation = offset.midpoint(j[BODY].translation);
        j[ARMS + i].rotation *= Quat::from_rotation_x(0.18 * sign(i) * sway);
    }
}

fn pose(cue: Cue, blink: f32) -> Joints {
    use AnnieExpression::*;
    let mut j = [Transform::IDENTITY; COUNT];
    // A questioning palm, a tucked thinking mitt, and a raised fist. Forearm
    // angles below are in the casting frame so shoulders can turn independently.
    let (lean, brows, lids, smile, reach, curl) = match cue.expression {
        Rest => (0., [0., 0.7], [0.65, 0.70], 0.65, -0.23, 0.26),
        Question => (0.065, [0.15, 4.1], [0.63, 0.83], 0.83, -0.14, 1.22),
        Curious => (-0.074, [3.2, -1.1], [0.78, 0.36], 0.27, -0.18, -1.82),
        Encourage => (-0.019, [2., 2.], [0.82, 0.86], 1.25, 0.45, 2.58),
        Explain => (0.015, [-0.35, 1.3], [0.62, 0.74], 0.66, 0.20, 1.66),
    };
    j[BODY].rotation = Quat::from_rotation_z(lean);
    j[BODY].translation.x = lean * 25.;
    for i in 0..2 {
        let side = sign(i);
        let look = cue.gaze
            * match cue.expression {
                Question => 0.16,
                Encourage => 0.56,
                Rest if !cue.tracking => 0.55,
                _ => 1.,
            };
        j[PUPILS + i].translation =
            Vec3::new(look.x * 3.78, look.y * 2.58, -look.length_squared() * 0.32);
        j[LIDS + i].rotation = Quat::from_rotation_x(-lids[i] * (1. - blink) + 1.61 * blink);
        j[BROWS + i].translation.y = brows[i] - 1.33 * blink;
        j[BROWS + i].rotation = Quat::from_rotation_z(side * (brows[i] * 0.064 - 0.09));
        let left = i == 0;
        let thinking = !left && cue.expression == Curious;
        let shoulder = Quat::from_rotation_y(if thinking { -1.24 } else { -side * 0.28 })
            * Quat::from_rotation_z(if left { 0.31 } else { reach });
        j[ARMS + i].rotation = shoulder;
        let forearm = Quat::from_rotation_x(if thinking { 0.06 } else { -0.40 })
            * Quat::from_rotation_z(if left { 0.44 } else { curl });
        j[ELBOWS + i].rotation = shoulder.inverse() * forearm;
        j[HANDS + i].rotation = Quat::from_rotation_z(if left {
            -0.29
        } else if cue.expression == Explain {
            cue.gaze.y * 0.79
        } else {
            -0.17 * curl
        });
    }
    if cue.expression != Explain {
        j[FINGER].rotation = Quat::from_rotation_z(-2.57);
        j[FINGER].scale = Vec3::splat(0.55);
    }
    // SAPI supplies the current visible sound, including actual pauses.
    // Keep the expression between utterances and close on labial stops.
    let (width, open) = match cue.viseme {
        Some(21) => (0.83, 0.12),
        Some(1 | 2 | 4 | 9 | 11) => (0.97, 1.43),
        Some(3 | 7 | 8 | 10) => (0.58, 1.19),
        Some(5 | 6 | 14 | 15) => (1.09, 0.54),
        Some(12 | 13 | 16..=20) => (0.8, 0.42),
        _ => (if cue.expression == Curious { 0.56 } else { 1. }, smile),
    };
    j[MOUTH].scale = Vec3::new(width, open, 1.);
    j[MOUTH].translation.y = 1.8 * (open - 0.65);
    j
}
