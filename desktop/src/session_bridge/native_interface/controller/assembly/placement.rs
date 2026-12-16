//! Compare the saved assembly with one pending transform. The source shape
//! is common to both solves. Display offsets are deliberately excluded.
use super::*;
use bevy::math::DVec3;
use limo_cad_sketch::InstanceBodyPoseDto;

pub(super) struct Trial {
    pub(super) definition: bool,
    pub(super) result: Result<Change, String>,
}

pub(super) struct Change {
    pub(super) copies: usize,
    pub(super) moved: usize,
    pub(super) rows: Vec<Row>,
    pub(super) current: usize,
}

pub(super) struct Row {
    pub(super) id: u64,
    pub(super) same_part: bool,
    pub(super) visible: bool,
    delta: DVec3,
    angle: f64,
}

fn number(value: f64) -> String {
    if value.abs() < 1e-8 {
        return "0".into();
    }
    if !(0.0001..100000.).contains(&value.abs()) {
        return format!("{value:.3e}");
    }
    format!("{value:.4}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

impl Row {
    fn between(start: &InstanceBodyPoseDto, end: &InstanceBodyPoseDto, same_part: bool) -> Self {
        let rotation = |p: &InstanceBodyPoseDto| DQuat::from_array(p.rotation).normalize();
        let turn = rotation(end) * rotation(start).inverse();
        // q and -q encode the same pose. Use the short angle, including near zero.
        let angle = (2.
            * DVec3::new(turn.x, turn.y, turn.z)
                .length()
                .atan2(turn.w.abs()))
        .to_degrees();
        Self {
            id: start.occurrence_id.0,
            same_part,
            visible: start.visible,
            delta: DVec3::from_array(end.translation) - DVec3::from_array(start.translation),
            angle,
        }
    }
    fn moves(&self) -> bool {
        self.angle >= 1e-8 || self.delta.abs().max_element() >= 1e-8
    }
    pub(super) fn reading(&self) -> String {
        if !self.moves() {
            return "Same solved pose".into();
        }
        if self.angle >= 1e-8 {
            return format!("Turns {}° · check a rim or corner", number(self.angle));
        }
        let [x, y, z] = self.delta.to_array().map(number);
        format!("X {x}    Y {y}    Z {z}  mm")
    }
}

pub(super) fn solve(
    world: &World,
    a: &AssemblyDocumentDto,
    draft: &Draft,
    units: UnitSystem,
    definition: bool,
) -> Result<Change, String> {
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty() {
        return Err("Repair the solid first, then try again.".into());
    }
    let selected = find(a, draft.occurrence)?;
    let mut trial = a.clone();
    if definition {
        let mut part = a
            .component_structure
            .definitions
            .iter()
            .find(|d| d.id == selected.component_id)
            .ok_or("Select the component again.")?
            .clone();
        part.local_coordinate_system = draft.origin.value(units)?;
        trial.update_component(part.into(), scene)?;
    } else {
        let mut copy = selected.clone();
        copy.local_pose = draft.placement.value(units)?;
        trial.update_occurrence(copy.into())?;
    }
    let before = a.solve(scene);
    let after = trial.solve(scene);
    if !before.solved || !after.solved {
        return Err(
            "Cannot solve both poses. Check joint references and limits, or reset this edit."
                .into(),
        );
    }
    if before.instance_body_poses.len() != after.instance_body_poses.len() {
        return Err("The parts changed. Select a copy again.".into());
    }
    // The solver orders rows by occurrence and body. Every solid of one
    // occurrence shares the same rigid transform. Include hidden copies.
    let mut rows = Vec::new();
    for (start, end) in before
        .instance_body_poses
        .iter()
        .zip(&after.instance_body_poses)
    {
        if start.occurrence_id != end.occurrence_id || start.body_id != end.body_id {
            return Err("The parts changed. Select a copy again.".into());
        }
        if rows
            .last()
            .is_some_and(|row: &Row| row.id == start.occurrence_id.0)
        {
            continue;
        }
        let row = Row::between(start, end, start.component_id == selected.component_id);
        if row.same_part || row.moves() {
            rows.push(row);
        }
    }
    if rows.is_empty() {
        return Err("No placed solid to compare. Select a part with a body.".into());
    }
    rows.sort_by_key(|row| (row.id != draft.occurrence, !row.moves(), row.id));
    Ok(Change {
        copies: rows.iter().filter(|row| row.same_part).count(),
        moved: rows.iter().filter(|row| row.moves()).count(),
        rows,
        current: 0,
    })
}
