//! Native OCCT adapter.
//!
//! The C++ bridge is enabled by the `native-occt` feature in the native
//! desktop. Keeping the feature off lets the host-neutral workspace and WASM
//! target build on machines that do not have the OCCT SDK installed.

pub mod drawing_export;
mod drawing_instances;
pub mod drawing_presentation;
pub mod measurement;
pub mod section_review;
pub use drawing_instances::{
    drawing_required_body_ids, project_drawing, resolve_drawing_anchor, resolve_drawing_line,
    resolve_drawing_request,
};
mod interference;
pub use interference::{
    exact_interference_report, exact_pair_result, validate_source as validate_interference_source,
};
mod motion_evaluation;
pub use motion_evaluation::{evaluate_motion_study, evaluate_motion_study_document};
mod motion_inspection;
pub use motion_inspection::{
    exact_swept_collision_check, exact_swept_collision_document, validate_swept_source,
};

use std::collections::HashSet;

use limo_cad_core::{BodyId, EdgeId};
use limo_cad_solid::SolidSceneDto;
#[cfg(not(feature = "native-occt"))]
use limo_cad_solid::{KernelSceneDto, RecomputePlanDto};
use serde::{Deserialize, Serialize};

/// Orthographic hidden-line projection request. `direction` points from the
/// model toward the viewer; `up` is the desired page-up direction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawingProjectionRequest {
    #[serde(default)]
    pub scope: limo_cad_sketch::DrawingViewScope,
    #[serde(default)]
    pub occurrence_ids: Vec<limo_cad_assembly::OccurrenceId>,
    /// Host-resolved poses never come from an MCP or desktop request payload.
    #[serde(skip)]
    pub resolved_occurrences: Option<Vec<limo_cad_assembly::InstanceBodyPoseDto>>,
    #[serde(default)]
    pub body_ids: Vec<BodyId>,
    pub direction: [f64; 3],
    pub up: [f64; 3],
    #[serde(default)]
    pub include_hidden: bool,
    #[serde(default)]
    pub include_tangent_edges: bool,
    #[serde(default = "default_projection_deflection")]
    pub deflection: f64,
    /// Optional exact cutting plane for associative section and removed-section
    /// views. The plane is expressed in model millimetres.
    #[serde(default)]
    pub section_plane: Option<DrawingSectionPlaneDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawingSectionPlaneDto {
    pub point: [f64; 3],
    pub normal: [f64; 3],
    /// Optional viewing depth behind the cutting plane. `None` keeps the
    /// complete rear half-space; a positive value keeps only that finite slab.
    #[serde(default)]
    pub depth: Option<f64>,
}

fn default_projection_deflection() -> f64 {
    0.05
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawingPolylineDto {
    pub points: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawingProjectionDto {
    #[serde(default)]
    pub topology_signatures: std::collections::BTreeMap<String, String>,
    pub visible: Vec<DrawingPolylineDto>,
    pub hidden: Vec<DrawingPolylineDto>,
    #[serde(default)]
    pub anchors: Vec<DrawingProjectionAnchorDto>,
    #[serde(default)]
    pub circles: Vec<DrawingProjectedCircleDto>,
    /// Exact planar cut-material boundaries when a cutting plane was requested.
    /// Coplanar exterior termination faces contribute no hatch area; pure
    /// boundary-contact outlines remain in visible geometry.
    #[serde(default)]
    pub section: Vec<DrawingPolylineDto>,
    /// min x, min y, max x, max y in model millimetres.
    pub bounds: [f64; 4],
}

/// Analytic circular intent recovered from stable B-rep edge tessellation.
/// Only edges viewed close to normal are exposed because an oblique circle is
/// an ellipse on paper and cannot carry an unambiguous diameter/radius mark.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawingProjectedCircleDto {
    #[serde(default)]
    pub occurrence_id: Option<limo_cad_assembly::OccurrenceId>,
    pub body_id: BodyId,
    pub edge_id: EdgeId,
    pub edge_key: String,
    pub center_model: [f64; 3],
    pub normal_model: [f64; 3],
    pub center: [f64; 2],
    pub radius: f64,
    pub closed: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrawingProjectionAnchorEndpoint {
    Start,
    End,
}

/// Exact topological endpoint projected into the same model-millimetre page
/// coordinates as hidden-line output. Every edge endpoint is retained: two
/// edges sharing one geometric vertex are distinct associative references.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawingProjectionAnchorDto {
    #[serde(default)]
    pub occurrence_id: Option<limo_cad_assembly::OccurrenceId>,
    pub body_id: BodyId,
    pub edge_id: EdgeId,
    pub edge_key: String,
    pub endpoint: DrawingProjectionAnchorEndpoint,
    pub model_point: [f64; 3],
    pub point: [f64; 2],
    pub hidden: bool,
}

/// Transient orthonormal axes used by drawing projection and depth ranking.
/// This is derived display metadata, not persisted camera intent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawingProjectionBasis {
    pub direction: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
}

pub fn drawing_projection_basis(
    direction: [f64; 3],
    up: [f64; 3],
) -> Result<DrawingProjectionBasis, OcctError> {
    let direction = normalize(direction)?;
    let right = normalize(cross(up, direction))?;
    let up = normalize(cross(direction, right))?;
    Ok(DrawingProjectionBasis {
        direction,
        right,
        up,
    })
}

/// Project stable topology endpoints with the same orthographic basis used by
/// OCCT HLR. The UI may visually collapse coincident pick markers, but the data
/// contract preserves the exact edge identity required by associative notes.
pub fn drawing_projection_anchors(
    scene: &SolidSceneDto,
    request: &DrawingProjectionRequest,
    projection: &DrawingProjectionDto,
) -> Result<Vec<DrawingProjectionAnchorDto>, OcctError> {
    let DrawingProjectionBasis {
        right, up: page_up, ..
    } = drawing_projection_basis(request.direction, request.up)?;

    let mut anchors = Vec::new();
    for (body, occurrence) in drawing_instances::drawing_bodies(scene, request)? {
        for edge in &body.edges {
            let Some(first) = edge.points.first() else {
                continue;
            };
            let Some(last) = edge.points.last() else {
                continue;
            };
            for (endpoint, model_point) in [
                (DrawingProjectionAnchorEndpoint::Start, first),
                (DrawingProjectionAnchorEndpoint::End, last),
            ] {
                let model_point = drawing_instances::placed_point(
                    [model_point.x, model_point.y, model_point.z],
                    occurrence.as_ref(),
                )?;
                let point = [dot(model_point, right), dot(model_point, page_up)];
                let hidden = !point_touches_polylines(
                    point,
                    &projection.visible,
                    request.deflection.max(1.0e-4) * 2.5,
                );
                anchors.push(DrawingProjectionAnchorDto {
                    occurrence_id: occurrence.map(|pose| pose.occurrence_id),
                    body_id: body.id,
                    edge_id: edge.id,
                    edge_key: edge.key.clone(),
                    endpoint,
                    model_point,
                    point,
                    hidden,
                });
            }
        }
    }
    anchors.sort_by_key(|anchor| {
        (
            anchor.occurrence_id.map(|id| id.0),
            anchor.body_id,
            anchor.edge_id,
            endpoint_order(anchor.endpoint),
        )
    });
    Ok(anchors)
}

/// Recover circular B-rep edges from their deterministic model-space samples
/// and project the fitted centers through the exact same drawing basis.
pub fn drawing_projection_circles(
    scene: &SolidSceneDto,
    request: &DrawingProjectionRequest,
    projection: &DrawingProjectionDto,
) -> Result<Vec<DrawingProjectedCircleDto>, OcctError> {
    let DrawingProjectionBasis {
        direction,
        right,
        up: page_up,
    } = drawing_projection_basis(request.direction, request.up)?;

    let mut candidates = Vec::new();
    for (body, occurrence) in drawing_instances::drawing_bodies(scene, request)? {
        for edge in &body.edges {
            let points = edge
                .points
                .iter()
                .map(|point| {
                    drawing_instances::placed_point(
                        [point.x, point.y, point.z],
                        occurrence.as_ref(),
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            let Some((center_model, normal_model, radius, closed)) = fit_circle(&points) else {
                continue;
            };

            if dot(normal_model, direction).abs() < 0.995 {
                continue;
            }
            let center = [dot(center_model, right), dot(center_model, page_up)];
            let hidden = !points.iter().any(|point| {
                let projected = [dot(*point, right), dot(*point, page_up)];
                point_touches_polylines(
                    projected,
                    &projection.visible,
                    request.deflection.max(1.0e-4) * 2.5,
                )
            });
            candidates.push((
                DrawingProjectedCircleDto {
                    occurrence_id: occurrence.map(|pose| pose.occurrence_id),
                    body_id: body.id,
                    edge_id: edge.id,
                    edge_key: edge.key.clone(),
                    center_model,
                    normal_model,
                    center,
                    radius,
                    closed,
                    hidden,
                },
                dot(center_model, direction),
            ));
        }
    }
    let snapshot = candidates.clone();
    for (circle, depth) in &mut candidates {
        if !circle.hidden {
            continue;
        }
        let stack = snapshot
            .iter()
            .filter(|(other, _)| same_projected_circle(circle, other))
            .collect::<Vec<_>>();
        if stack.len() < 2 || stack.iter().any(|(other, _)| !other.hidden) {
            continue;
        }
        let front_depth = stack
            .iter()
            .map(|(_, candidate_depth)| *candidate_depth)
            .fold(f64::NEG_INFINITY, f64::max);
        if *depth >= front_depth - 1.0e-7 {
            circle.hidden = false;
        }
    }
    let mut circles = candidates
        .into_iter()
        .map(|(circle, _)| circle)
        .collect::<Vec<_>>();
    circles.sort_by_key(|circle| {
        (
            circle.occurrence_id.map(|id| id.0),
            circle.body_id,
            circle.edge_id,
        )
    });
    Ok(circles)
}

fn same_projected_circle(
    left: &DrawingProjectedCircleDto,
    right: &DrawingProjectedCircleDto,
) -> bool {
    let scale = left.radius.max(right.radius).max(1.0);
    let center_distance = ((left.center[0] - right.center[0]).powi(2)
        + (left.center[1] - right.center[1]).powi(2))
    .sqrt();
    center_distance <= scale * 1.0e-5 && (left.radius - right.radius).abs() <= scale * 1.0e-5
}

fn fit_circle(points: &[[f64; 3]]) -> Option<([f64; 3], [f64; 3], f64, bool)> {
    if points.len() < 5 {
        return None;
    }
    let first = points[0];
    let last = *points.last()?;
    let closed_guess = distance(first, last)
        <= points
            .windows(2)
            .map(|pair| distance(pair[0], pair[1]))
            .fold(0.0_f64, f64::max)
            * 1.5;
    let (a, b, c) = if closed_guess {
        (
            points[0],
            points[points.len() / 3],
            points[points.len() * 2 / 3],
        )
    } else {
        (points[0], points[points.len() / 2], last)
    };
    let ab = subtract3(b, a);
    let ac = subtract3(c, a);
    let normal_raw = cross(ab, ac);
    let normal_sq = dot(normal_raw, normal_raw);
    if normal_sq < 1.0e-16 {
        return None;
    }
    let ab_sq = dot(ab, ab);
    let ac_sq = dot(ac, ac);
    let term_a = scale3(cross(ac, normal_raw), ab_sq);
    let term_b = scale3(cross(normal_raw, ab), ac_sq);
    let center = add3(a, scale3(add3(term_a, term_b), 1.0 / (2.0 * normal_sq)));
    let radius = distance(center, a);
    if !radius.is_finite() || radius <= 1.0e-7 {
        return None;
    }
    let normal = scale3(normal_raw, 1.0 / normal_sq.sqrt());
    let radial_tolerance = radius.mul_add(2.0e-3, 2.0e-5);
    let planar_tolerance = radius.mul_add(1.0e-3, 2.0e-5);
    if points.iter().any(|point| {
        (distance(*point, center) - radius).abs() > radial_tolerance
            || dot(subtract3(*point, center), normal).abs() > planar_tolerance
    }) {
        return None;
    }
    let closed = distance(first, last) <= radial_tolerance * 2.0;
    Some((center, normal, radius, closed))
}

fn add3(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

fn subtract3(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

fn scale3(vector: [f64; 3], factor: f64) -> [f64; 3] {
    [vector[0] * factor, vector[1] * factor, vector[2] * factor]
}

fn distance(left: [f64; 3], right: [f64; 3]) -> f64 {
    let delta = subtract3(left, right);
    dot(delta, delta).sqrt()
}

fn normalize(vector: [f64; 3]) -> Result<[f64; 3], OcctError> {
    if vector.iter().any(|value| !value.is_finite()) {
        return Err(OcctError(
            "drawing projection basis contains non-finite values".to_string(),
        ));
    }
    let length = dot(vector, vector).sqrt();
    if length < 1.0e-9 {
        return Err(OcctError(
            "drawing projection basis is degenerate".to_string(),
        ));
    }
    Ok([vector[0] / length, vector[1] / length, vector[2] / length])
}

fn cross(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn point_touches_polylines(
    point: [f64; 2],
    polylines: &[DrawingPolylineDto],
    tolerance: f64,
) -> bool {
    polylines.iter().any(|polyline| {
        polyline
            .points
            .windows(2)
            .any(|segment| point_segment_distance(point, segment[0], segment[1]) <= tolerance)
    })
}

fn point_segment_distance(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let delta = [end[0] - start[0], end[1] - start[1]];
    let length_sq = delta[0] * delta[0] + delta[1] * delta[1];
    if length_sq <= 1.0e-18 {
        return ((point[0] - start[0]).powi(2) + (point[1] - start[1]).powi(2)).sqrt();
    }
    let t = (((point[0] - start[0]) * delta[0] + (point[1] - start[1]) * delta[1]) / length_sq)
        .clamp(0.0, 1.0);
    let closest = [start[0] + delta[0] * t, start[1] + delta[1] * t];
    ((point[0] - closest[0]).powi(2) + (point[1] - closest[1]).powi(2)).sqrt()
}

fn endpoint_order(endpoint: DrawingProjectionAnchorEndpoint) -> u8 {
    match endpoint {
        DrawingProjectionAnchorEndpoint::Start => 0,
        DrawingProjectionAnchorEndpoint::End => 1,
    }
}

#[derive(Debug, Clone)]
pub struct OcctError(pub String);

/// In-process B-rep identity issued by one retained kernel. Not a persistent,
/// cross-process or serialized identity, and not a tessellation-options key.
/// Pair with BodyId and the caller's exact document receipt. Moves retain the
/// owner; a replacement kernel and reset/replay cannot reuse earlier identities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KernelBodyGeometryIdentity {
    pub kernel_owner: u64,
    pub generation: u64,
}

/// One retained source B-rep placed as an assembly occurrence. The transform
/// uses translation plus an x/y/z/w unit quaternion.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlacedBodyQueryDto {
    pub body_id: limo_cad_core::BodyId,
    pub translation: [f64; 3],
    pub rotation: [f64; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExactInterferenceResultDto {
    pub minimum_clearance_mm: f64,
    pub overlap_volume_mm3: f64,
    pub closest_point_a: [f64; 3],
    pub closest_point_b: [f64; 3],
}

impl std::fmt::Display for OcctError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for OcctError {}

/// Stateful native kernel. The feature-enabled implementation is supplied
/// by `native.rs`; this placeholder keeps non-native workspace builds clean.
#[cfg(not(feature = "native-occt"))]
#[derive(Debug, Default)]
pub struct OcctKernel;

#[cfg(not(feature = "native-occt"))]
pub struct DetachedDrawingKernel;
#[cfg(not(feature = "native-occt"))]
pub struct DetachedMeshKernel;
#[cfg(not(feature = "native-occt"))]
pub struct DetachedSectionKernel;
#[cfg(not(feature = "native-occt"))]
pub struct DetachedInterferenceKernel;
#[cfg(not(feature = "native-occt"))]
impl DetachedInterferenceKernel {
    pub fn inspect_pair(
        &self,
        _pair: &[limo_cad_assembly::InstanceBodyPoseDto; 2],
    ) -> Result<limo_cad_assembly::InterferencePairResultDto, String> {
        Err("native OCCT support was not enabled at compile time".into())
    }

    pub fn evaluate_motion(
        &self,
        _assembly: &limo_cad_sketch::AssemblyDocumentDto,
        _scene: &SolidSceneDto,
        _request: &limo_cad_sketch::EvaluateMotionStudyRequestDto,
    ) -> Result<limo_cad_sketch::MotionStudyEvaluationDto, String> {
        Err("native OCCT support was not enabled at compile time".into())
    }

    pub fn inspect_swept(
        &self,
        _assembly: &limo_cad_sketch::AssemblyDocumentDto,
        _scene: &SolidSceneDto,
        _request: &limo_cad_sketch::SweptCollisionRequestDto,
    ) -> Result<limo_cad_sketch::SweptCollisionReportDto, String> {
        Err("native OCCT support was not enabled at compile time".into())
    }

    pub fn inspect(
        &self,
        _scene: &SolidSceneDto,
        _poses: &[limo_cad_assembly::InstanceBodyPoseDto],
        _request: &limo_cad_assembly::InterferenceCheckRequestDto,
    ) -> Result<limo_cad_assembly::InterferenceReportDto, String> {
        Err("native OCCT support was not enabled at compile time".into())
    }
}
#[cfg(not(feature = "native-occt"))]
impl DetachedSectionKernel {
    pub fn inspect(
        &self,
        request: &section_review::SectionReviewRequest,
    ) -> Result<section_review::SectionReview, section_review::SectionReviewError> {
        Err(section_review::SectionReviewError::Kernel {
            body_id: request.body_id,
            plane: request.plane,
            offset_mm: request.offset_mm,
            source: OcctError("native OCCT support was not enabled at compile time".into()),
        })
    }
    pub fn inspect_retained(
        &self,
        request: &section_review::SectionReviewRequest,
    ) -> Result<section_review::SectionReview, section_review::SectionReviewError> {
        self.inspect(request)
    }
}
#[cfg(not(feature = "native-occt"))]
impl DetachedMeshKernel {
    pub fn tessellate(
        &self,
        _request: &limo_cad_export::MeshExportRequest,
    ) -> Result<Vec<limo_cad_export::TriangleMesh>, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
}
#[cfg(not(feature = "native-occt"))]
impl DetachedDrawingKernel {
    pub fn project(
        &self,
        _scene: &SolidSceneDto,
        _assembly: &limo_cad_assembly::AssemblyDocumentDto,
        _request: &DrawingProjectionRequest,
    ) -> Result<DrawingProjectionDto, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
}

#[cfg(not(feature = "native-occt"))]
impl OcctKernel {
    pub fn active_body_ids(&self) -> Result<Vec<BodyId>, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
    pub fn detached_interference_snapshot(
        &self,
        _ids: &[BodyId],
    ) -> Result<DetachedInterferenceKernel, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
    pub fn detached_section_snapshot(
        &self,
        _id: BodyId,
    ) -> Result<DetachedSectionKernel, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
    pub fn detached_mesh_snapshot(&self, _ids: &[BodyId]) -> Result<DetachedMeshKernel, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
    pub fn detached_drawing_snapshot(
        &self,
        _ids: &[BodyId],
    ) -> Result<DetachedDrawingKernel, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
    pub fn body_geometry_identities(
        &self,
    ) -> Result<std::collections::BTreeMap<BodyId, KernelBodyGeometryIdentity>, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
    pub(crate) fn section_geometry(
        &self,
        _request: &section_review::SectionReviewRequest,
    ) -> Result<section_review::SectionGeometry, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".into(),
        ))
    }
    pub(crate) fn section_geometry_retained(
        &self,
        request: &section_review::SectionReviewRequest,
        _retain_unintersected: bool,
    ) -> Result<section_review::SectionGeometry, OcctError> {
        self.section_geometry(request)
    }
    pub fn new() -> Result<Self, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".to_string(),
        ))
    }

    pub fn recompute(&mut self, _plan: &RecomputePlanDto) -> Result<KernelSceneDto, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".to_string(),
        ))
    }

    pub fn recompute_with_supports(
        &mut self,
        plan: &RecomputePlanDto,
        _queries: &[limo_cad_solid::HistorySupportQuery],
    ) -> Result<
        (
            KernelSceneDto,
            std::collections::BTreeSet<limo_cad_core::FeatureId>,
        ),
        OcctError,
    > {
        self.recompute(plan)
            .map(|scene| (scene, Default::default()))
    }

    pub fn drawing_projection(
        &self,
        _request: &DrawingProjectionRequest,
    ) -> Result<DrawingProjectionDto, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".to_string(),
        ))
    }

    pub fn exact_interference(
        &self,
        _a: PlacedBodyQueryDto,
        _b: PlacedBodyQueryDto,
    ) -> Result<ExactInterferenceResultDto, OcctError> {
        Err(OcctError(
            "native OCCT support was not enabled at compile time".to_string(),
        ))
    }
}

#[cfg(feature = "native-occt")]
mod native;
#[cfg(feature = "native-occt")]
pub use native::{
    choose_limo_kernel, kernel_named_in_environment, limo_kernel_selected, DetachedDrawingKernel,
    DetachedInterferenceKernel, DetachedMeasurementKernel, DetachedMeshKernel,
    DetachedSectionKernel, OcctKernel,
};

#[cfg(test)]
mod drawing_anchor_tests {
    use super::*;
    use limo_cad_core::FeatureId;
    use limo_cad_solid::{BodyDto, EdgeDto, MeshDto, Point3Dto};

    #[test]
    fn projects_stable_topology_endpoints_into_hlr_coordinates() {
        let scene = SolidSceneDto {
            bodies: vec![BodyDto {
                topology_signature: String::new(),
                display_warnings: Vec::new(),
                id: BodyId(3),
                name: "Body1".to_string(),
                feature_id: FeatureId(1),
                mesh: MeshDto {
                    positions: vec![],
                    normals: vec![],
                    indices: vec![],
                },
                faces: vec![],
                edges: vec![EdgeDto {
                    id: EdgeId(7),
                    key: "edge-7".to_string(),
                    points: vec![
                        Point3Dto {
                            x: -10.0,
                            y: -5.0,
                            z: 2.0,
                        },
                        Point3Dto {
                            x: 10.0,
                            y: -5.0,
                            z: 2.0,
                        },
                    ],
                    circle: None,
                    refinable: true,
                }],
            }],
            errors: vec![],
        };
        let request = DrawingProjectionRequest {
            scope: Default::default(),
            occurrence_ids: vec![],
            resolved_occurrences: None,
            body_ids: vec![BodyId(3)],
            direction: [0.0, 0.0, 1.0],
            up: [0.0, 1.0, 0.0],
            include_hidden: false,
            include_tangent_edges: false,
            deflection: 0.05,
            section_plane: None,
        };
        let projection = DrawingProjectionDto {
            topology_signatures: Default::default(),
            visible: vec![DrawingPolylineDto {
                points: vec![[-10.0, -5.0], [10.0, -5.0]],
            }],
            hidden: vec![],
            anchors: vec![],
            circles: vec![],
            section: vec![],
            bounds: [-10.0, -5.0, 10.0, -5.0],
        };

        let anchors = drawing_projection_anchors(&scene, &request, &projection).unwrap();
        assert_eq!(anchors.len(), 2);
        assert_eq!(anchors[0].edge_id, EdgeId(7));
        assert_eq!(anchors[0].point, [-10.0, -5.0]);
        assert_eq!(anchors[1].point, [10.0, -5.0]);
        assert!(anchors.iter().all(|anchor| !anchor.hidden));
        for (direction, up) in [
            ([0., 0., 1e-6], [0., 7., 3.]),
            ([0., 0., 40.], [0., 0.01, 29.]),
        ] {
            let scaled = DrawingProjectionRequest {
                direction,
                up,
                ..request.clone()
            };
            assert_eq!(
                drawing_projection_basis(direction, up).unwrap(),
                drawing_projection_basis(request.direction, request.up).unwrap()
            );
            assert_eq!(
                serde_json::to_value(
                    drawing_projection_anchors(&scene, &scaled, &projection).unwrap()
                )
                .unwrap(),
                serde_json::to_value(&anchors).unwrap()
            );
        }
    }

    #[test]
    fn retains_distinct_edge_references_at_a_shared_vertex() {
        let edge = |id, key: &str, first: [f64; 3], last: [f64; 3]| EdgeDto {
            id: EdgeId(id),
            key: key.to_string(),
            points: vec![
                Point3Dto {
                    x: first[0],
                    y: first[1],
                    z: first[2],
                },
                Point3Dto {
                    x: last[0],
                    y: last[1],
                    z: last[2],
                },
            ],
            circle: None,
            refinable: true,
        };
        let scene = SolidSceneDto {
            bodies: vec![BodyDto {
                topology_signature: String::new(),
                display_warnings: Vec::new(),
                id: BodyId(3),
                name: "Body1".to_string(),
                feature_id: FeatureId(1),
                mesh: MeshDto {
                    positions: vec![],
                    normals: vec![],
                    indices: vec![],
                },
                faces: vec![],
                edges: vec![
                    edge(7, "edge-7", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
                    edge(8, "edge-8", [0.0, 0.0, 0.0], [0.0, 10.0, 0.0]),
                ],
            }],
            errors: vec![],
        };
        let request = DrawingProjectionRequest {
            scope: Default::default(),
            occurrence_ids: vec![],
            resolved_occurrences: None,
            body_ids: vec![BodyId(3)],
            direction: [0.0, 0.0, 1.0],
            up: [0.0, 1.0, 0.0],
            include_hidden: false,
            include_tangent_edges: false,
            deflection: 0.05,
            section_plane: None,
        };
        let projection = DrawingProjectionDto {
            topology_signatures: Default::default(),
            visible: vec![DrawingPolylineDto {
                points: vec![[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]],
            }],
            hidden: vec![],
            anchors: vec![],
            circles: vec![],
            section: vec![],
            bounds: [0.0, 0.0, 10.0, 10.0],
        };

        let anchors = drawing_projection_anchors(&scene, &request, &projection).unwrap();
        assert_eq!(anchors.len(), 4);
        assert!(anchors.iter().any(|anchor| anchor.edge_id == EdgeId(7)
            && anchor.endpoint == DrawingProjectionAnchorEndpoint::Start));
        assert!(anchors.iter().any(|anchor| anchor.edge_id == EdgeId(8)
            && anchor.endpoint == DrawingProjectionAnchorEndpoint::Start));
    }

    #[test]
    fn recognizes_circular_edges_and_exposes_only_the_front_rim() {
        let circle_points = |z: f64| {
            (0..=32)
                .map(|index| {
                    let angle = std::f64::consts::TAU * f64::from(index) / 32.0;
                    Point3Dto {
                        x: 4.0 + angle.cos() * 8.0,
                        y: -3.0 + angle.sin() * 8.0,
                        z,
                    }
                })
                .collect::<Vec<_>>()
        };
        let scene = SolidSceneDto {
            bodies: vec![BodyDto {
                topology_signature: String::new(),
                display_warnings: Vec::new(),
                id: BodyId(9),
                name: "Cylinder".to_string(),
                feature_id: FeatureId(2),
                mesh: MeshDto {
                    positions: vec![],
                    normals: vec![],
                    indices: vec![],
                },
                faces: vec![],
                edges: vec![
                    EdgeDto {
                        id: EdgeId(1),
                        key: "bottom-rim".to_string(),
                        points: circle_points(0.0),
                        circle: None,
                        refinable: true,
                    },
                    EdgeDto {
                        id: EdgeId(2),
                        key: "top-rim".to_string(),
                        points: circle_points(10.0),
                        circle: None,
                        refinable: true,
                    },
                ],
            }],
            errors: vec![],
        };
        let request = DrawingProjectionRequest {
            scope: Default::default(),
            occurrence_ids: vec![],
            resolved_occurrences: None,
            body_ids: vec![],
            direction: [0.0, 0.0, 1.0],
            up: [0.0, 1.0, 0.0],
            include_hidden: false,
            include_tangent_edges: false,
            deflection: 0.05,
            section_plane: None,
        };

        let projection = DrawingProjectionDto {
            topology_signatures: Default::default(),
            visible: vec![],
            hidden: vec![],
            anchors: vec![],
            circles: vec![],
            section: vec![],
            bounds: [-4.0, -11.0, 12.0, 5.0],
        };

        let circles = drawing_projection_circles(&scene, &request, &projection).unwrap();
        assert_eq!(circles.len(), 2);
        let scaled = DrawingProjectionRequest {
            direction: [0., 0., 1e-6],
            up: [0., 7., 3.],
            ..request.clone()
        };
        assert_eq!(
            serde_json::to_value(drawing_projection_circles(&scene, &scaled, &projection).unwrap())
                .unwrap(),
            serde_json::to_value(&circles).unwrap()
        );
        assert!(circles.iter().all(|circle| circle.closed));
        assert!(circles
            .iter()
            .all(|circle| (circle.radius - 8.0).abs() < 1.0e-8));
        assert!(
            circles
                .iter()
                .find(|circle| circle.edge_id == EdgeId(1))
                .unwrap()
                .hidden
        );
        assert!(
            !circles
                .iter()
                .find(|circle| circle.edge_id == EdgeId(2))
                .unwrap()
                .hidden
        );
    }
}
