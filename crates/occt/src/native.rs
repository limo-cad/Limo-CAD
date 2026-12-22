use cxx::UniquePtr;
use limo_cad_core::BodyAppearance;
use limo_cad_export::{self, MeshExportRequest, TriangleMesh};
#[cfg(test)]
use limo_cad_solid::StepOccurrencePlacementDto;
use limo_cad_solid::{
    iso_metric_thread_envelope, rounded_thread_diameters, CombineOperation, ExtrudeOperation,
    HoleBottomStyle, HoleExtent, HoleStyle, HoleThreadHand, HoleThreadRepresentation,
    KernelBodyDto, KernelCurveDto, KernelEdgeDto, KernelFaceDto, KernelFeatureErrorDto,
    KernelJobDto, KernelProfileDto, KernelSceneDto, KernelTransformDto, LoftContinuity, Point3Dto,
    RecomputePlanDto, StepExportRequest, SweepOrientation, SweepTransition, ThreadFit,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::OcctError;
use crate::{
    DrawingPolylineDto, DrawingProjectionDto, DrawingProjectionRequest, ExactInterferenceResultDto,
    PlacedBodyQueryDto,
};

#[cxx::bridge(namespace = "limo_cad_occt")]
mod ffi {
    struct FfiBodyGeneration {
        body_id: u64,
        generation: u64,
    }
    struct FfiBodyPlacement {
        body_id: u64,
        translation: [f64; 3],
        rotation: [f64; 4],
    }
    struct FfiDrawingOptions {
        assembly_scope: bool,
        direction: [f64; 3],
        up: [f64; 3],
        include_hidden: bool,
        include_tangent_edges: bool,
        deflection: f64,
        has_section_plane: bool,
        section_point: [f64; 3],
        section_normal: [f64; 3],
        has_section_depth: bool,
        section_depth: f64,
    }

    struct FfiJob {
        feature_id: u64,
        kind: u8,
        operation: u8,
        require_single_solid: bool,
        points: Vec<f64>,
        profile_offsets: Vec<u32>,
        /// Exact planar-face source. Zero / u32::MAX means sketch profiles.
        source_body_id: u64,
        source_face_index: u32,
        /// centroid xyz, oriented normal xyz, area, perimeter, wires, edges.
        source_face_signature: Vec<f64>,
        /// Prefix offsets into profile wires. Each region starts with its outer
        /// wire followed by zero or more inner (hole) wires.
        region_offsets: Vec<u32>,
        curve_kinds: Vec<u8>,
        curve_profile_offsets: Vec<u32>,
        curve_point_offsets: Vec<u32>,
        curve_points: Vec<f64>,
        normal_x: f64,
        normal_y: f64,
        normal_z: f64,
        start_offset: f64,
        end_offset: f64,
        taper_angle_deg: f64,
        axis_origin_x: f64,
        axis_origin_y: f64,
        axis_origin_z: f64,
        axis_direction_x: f64,
        axis_direction_y: f64,
        axis_direction_z: f64,
        angle_rad: f64,
        path_curve_kinds: Vec<u8>,
        path_curve_point_offsets: Vec<u32>,
        path_curve_points: Vec<f64>,
        guide_curve_kinds: Vec<u8>,
        guide_curve_point_offsets: Vec<u32>,
        guide_curve_points: Vec<f64>,
        orientation: u8,
        transition: u8,
        continuity: u8,
        force_c1: bool,
        ruled: bool,
        edge_indices: Vec<u32>,
        face_indices: Vec<u32>,
        transform_kinds: Vec<u8>,
        transform_values: Vec<f64>,
        radius: f64,
        /// Explicit angle in degrees; ignored when has_chamfer_angle is false.
        chamfer_angle_deg: f64,
        has_chamfer_angle: bool,
        diameter: f64,
        secondary_diameter: f64,
        secondary_depth: f64,
        hole_angle_deg: f64,
        hole_style: u8,
        drill_point_angle_deg: f64,
        hole_bottom_style: u8,
        thread_mode: u8,
        thread_form: u8,
        thread_corner_radius: f64,
        thread_axial_clearance: f64,
        thread_nominal_diameter: f64,
        /// Finished ISO class diameters used by the B-rep, not tap-drill data.
        thread_major_diameter: f64,
        thread_pitch_diameter: f64,
        thread_minor_diameter: f64,
        thread_pitch: f64,
        thread_depth: f64,
        thread_left_hand: bool,
        through_all: bool,
        inward: bool,
        keep_tools: bool,
        step_data: Vec<u8>,
        target_body_ids: Vec<u64>,
        result_body_ids: Vec<u64>,
    }

    struct FfiMesh {
        body_id: u64,
        topology_signature: String,
        display_warning_face_indices: Vec<u32>,
        display_warning_messages: Vec<String>,
        positions: Vec<f32>,
        /// Native export precision; empty for ordinary display meshes.
        export_positions: Vec<f64>,
        normals: Vec<f32>,
        indices: Vec<u32>,
        face_first_indices: Vec<u32>,
        face_index_counts: Vec<u32>,
        /// Per face: valid flag then origin/u/v/normal (13 f64 values).
        face_plane_data: Vec<f64>,
        /// Per face: valid, centroid xyz, area, perimeter, wire count, edge count.
        face_signature_data: Vec<f64>,
        /// Per face: valid, axis origin xyz, axis direction xyz,
        /// reference direction xyz, radius (11 f64 values).
        face_cylinder_data: Vec<f64>,
        /// Per face: valid, cone axis xyz, semi-angle in radians.
        face_cone_data: Vec<f64>,
        face_edge_offsets: Vec<u32>,
        face_edge_indices: Vec<u32>,
        /// One flag per face-edge incidence: exact closed-on-face analytic line.
        face_edge_linear_seams: Vec<u8>,
        /// One flag per face-edge incidence: proven complete circular inner wire
        /// on a planar face in a valid closed outward native solid's outer shell.
        face_edge_planar_inner_rings: Vec<u8>,
        /// Per face: 0 unknown, 1 proven outer shell, 2 proven inner shell.
        face_outer_shell: Vec<u8>,
        /// Prefix offsets into `edge_points`, measured in 3D points.
        edge_point_offsets: Vec<u32>,
        /// Flat xyz edge polyline coordinates.
        edge_points: Vec<f64>,
        /// Per-edge topology classification for refinement tools.
        edge_refinable: Vec<u8>,
        /// Per edge: valid, center xyz, normal xyz, reference xyz, radius,
        /// closed flag (12 f64 values).
        edge_circle_data: Vec<f64>,
    }

    struct FfiDrawingProjection {
        visible_offsets: Vec<u32>,
        visible_points: Vec<f64>,
        hidden_offsets: Vec<u32>,
        hidden_points: Vec<f64>,
        section_offsets: Vec<u32>,
        section_points: Vec<f64>,
    }

    struct FfiSectionOptions {
        axis: u8,
        offset: f64,
        keep_positive: bool,
        deflection: f64,
        include_cutaway: bool,
        retain_unintersected: bool,
        timeout_ms: u64,
        contour_points: u32,
        vertices: u32,
        edge_points: u32,
    }
    struct FfiSectionGeometry {
        outcome: u8,
        offsets: Vec<u32>,
        points: Vec<f64>,
        has_cutaway: bool,
        cutaway: FfiMesh,
    }

    struct FfiInterferenceResult {
        minimum_clearance_mm: f64,
        overlap_volume_mm3: f64,
        closest_point_a_x: f64,
        closest_point_a_y: f64,
        closest_point_a_z: f64,
        closest_point_b_x: f64,
        closest_point_b_y: f64,
        closest_point_b_z: f64,
    }

    struct FfiMeasurementSelection {
        placement: FfiBodyPlacement,
        kind: u8,
        index: u32,
    }
    struct FfiMeasurementProperties {
        flags: u32,
        length: f64,
        area: f64,
        loop_length: f64,
        volume: f64,
        radius: f64,
        position: [f64; 3],
        center: [f64; 3],
        size: [f64; 3],
        direction_kind: u8,
        direction: [f64; 3],
    }
    struct FfiMeasurementResult {
        selections: Vec<FfiMeasurementProperties>,
        flags: u32,
        distance: f64,
        point_a: [f64; 3],
        point_b: [f64; 3],
        angle_degrees: f64,
        center_distance: f64,
        maximum_distance: f64,
        maximum_point_a: [f64; 3],
        maximum_point_b: [f64; 3],
    }

    // Native primitives exercise the same clearance helper without changing a model.
    // cxx-build generates ordinary C++ linkage before Rust unit-test compilation,
    // so the private qualification declarations must also exist in normal builds.
    #[allow(
        dead_code,
        reason = "private native qualification bridge is called only by unit tests"
    )]
    struct FfiClearanceRegression {
        legacy_inner_solution: bool,
        legacy_minimum_clearance_mm: f64,
        legacy_point_a: [f64; 3],
        legacy_point_b: [f64; 3],
        reversed_disjoint: FfiInterferenceResult,
        swapped_disjoint: FfiInterferenceResult,
        contact: FfiInterferenceResult,
        contained: FfiInterferenceResult,
        partial_overlap: FfiInterferenceResult,
        overlapping_envelopes: FfiInterferenceResult,
        measure_reversed_disjoint: FfiMeasurementResult,
        measure_swapped_disjoint: FfiMeasurementResult,
    }

    unsafe extern "C++" {
        include!("shim.hpp");

        type Kernel;
        fn new_kernel() -> UniquePtr<Kernel>;
        #[allow(
            dead_code,
            reason = "private native qualification bridge is called only by unit tests"
        )]
        fn clearance_regression_probe() -> Result<FfiClearanceRegression>;
        fn reset(self: Pin<&mut Kernel>);
        fn apply_job(self: Pin<&mut Kernel>, job: &FfiJob) -> Result<()>;
        fn body_ids(self: &Kernel) -> Vec<u64>;
        fn drawing_snapshot(self: &Kernel, body_ids: &Vec<u64>) -> Result<UniquePtr<Kernel>>;
        fn delete_finish_branch(
            self: Pin<&mut Kernel>,
            removed: &FfiJob,
            consumer: &FfiJob,
            remapped: &mut Vec<u32>,
        ) -> Result<UniquePtr<Kernel>>;
        fn body_generations(self: &Kernel) -> Result<Vec<FfiBodyGeneration>>;
        fn planar_face_keys(self: &Kernel) -> Result<Vec<u64>>;
        fn edge_marks(self: &Kernel, body_id: u64, indices: &Vec<u32>) -> Result<Vec<f64>>;
        fn edges_through(
            self: &Kernel,
            body_id: u64,
            points: &Vec<f64>,
            reach: f64,
        ) -> Result<Vec<u32>>;
        fn face_marks(self: &Kernel, body_id: u64, indices: &Vec<u32>) -> Result<Vec<f64>>;
        fn weighed(self: &Kernel, body_id: u64) -> Result<f64>;
        fn faces_through(
            self: &Kernel,
            body_id: u64,
            points: &Vec<f64>,
            reach: f64,
        ) -> Result<Vec<u32>>;
        fn mesh(self: &Kernel, body_id: u64) -> Result<FfiMesh>;
        fn section_geometry(
            self: &Kernel,
            body_id: u64,
            options: &FfiSectionOptions,
        ) -> Result<FfiSectionGeometry>;
        fn mesh_with_deflection(
            self: &Kernel,
            body_id: u64,
            linear_deflection: f64,
            angular_deflection: f64,
        ) -> Result<FfiMesh>;
        fn export_step(
            self: &Kernel,
            body_ids: &Vec<u64>,
            thread_metadata_hex: &str,
            occurrence_placements_hex: &str,
        ) -> Result<Vec<u8>>;
        fn drawing_projection(
            self: &Kernel,
            body_ids: &Vec<u64>,
            occurrences: &Vec<FfiBodyPlacement>,
            options: &FfiDrawingOptions,
        ) -> Result<FfiDrawingProjection>;
        fn exact_interference(
            self: &Kernel,
            placement_a: &FfiBodyPlacement,
            placement_b: &FfiBodyPlacement,
        ) -> Result<FfiInterferenceResult>;
        fn measure(
            self: &Kernel,
            selections: &Vec<FfiMeasurementSelection>,
        ) -> Result<FfiMeasurementResult>;
    }
}

unsafe impl Send for ffi::Kernel {}

pub struct OcctKernel {
    inner: UniquePtr<ffi::Kernel>,
    /// Limo CAD's own kernel, when it is the one selected: see
    /// [`limo_kernel_selected`]. It then evaluates every recompute; `inner`
    /// stays empty.
    limo: Option<Box<limo_cad_kernel_session::Kernel>>,
    geometry_owner: u64,
    /// Only a fully successful replay may seed the next append. The jobs
    /// include all resolved geometry inputs, not just feature IDs/revisions.
    successful_jobs: Option<Vec<KernelJobDto>>,
    /// What each applied job made of the edges or faces it was given, for
    /// the jobs that are given any: see [`OcctKernel::feature_keys`].
    key_reports: Vec<Option<limo_cad_solid::FeatureKeysDto>>,
    support_cache: BTreeMap<(usize, limo_cad_core::FaceId), bool>,
    /// Exact projection is independent of paper styling and export format.
    /// Full requests include authoritative occurrence poses and section intent.
    projection_cache: Mutex<VecDeque<(DrawingProjectionRequest, DrawingProjectionDto)>>,
    #[cfg(test)]
    last_applied_jobs: usize,
    #[cfg(test)]
    projection_calculations: std::sync::atomic::AtomicUsize,
}

/// Independent projection-only shapes; cannot mint live body generations,
/// mutate a document, or qualify native viewport geometry reuse.
pub struct DetachedDrawingKernel(OcctKernel);
/// Independent export shapes with no document mutation or geometry authority.
pub struct DetachedMeshKernel(OcctKernel);
/// Independent selected-body sections, without live document authority.
pub struct DetachedSectionKernel(OcctKernel);
/// Independent selected shapes for static and sampled occurrence interference.
pub struct DetachedInterferenceKernel(OcctKernel);
/// Independent topology used only for read-only measurement.
pub struct DetachedMeasurementKernel(OcctKernel);
impl DetachedMeasurementKernel {
    pub fn inspect(
        &self,
        selections: &[crate::measurement::ResolvedMeasurementSelection],
    ) -> Result<crate::measurement::MeasurementReport, OcctError> {
        use crate::measurement::{MeasurementProperties, MeasurementReport};
        if let Some(limo) = &self.0.limo {
            return limo_measure(limo, selections);
        }
        let selections = selections
            .iter()
            .map(|s| ffi::FfiMeasurementSelection {
                placement: ffi::FfiBodyPlacement {
                    body_id: s.body_id.0,
                    translation: s.translation,
                    rotation: s.rotation,
                },
                kind: s.kind,
                index: s.index,
            })
            .collect();
        let raw = self
            .0
            .inner
            .measure(&selections)
            .map_err(|e| OcctError(e.to_string()))?;
        let properties: Vec<_> = raw
            .selections
            .iter()
            .map(|p| MeasurementProperties {
                length: (p.flags & 1 != 0).then_some(p.length),
                area: (p.flags & 2 != 0).then_some(p.area),
                loop_length: (p.flags & 4 != 0).then_some(p.loop_length),
                volume: (p.flags & 8 != 0).then_some(p.volume),
                radius: (p.flags & 16 != 0).then_some(p.radius),
                position: (p.flags & 32 != 0).then_some(p.position),
                center: (p.flags & 64 != 0).then_some(p.center),
                size: (p.flags & 128 != 0).then_some(p.size),
            })
            .collect();
        let center_points =
            (raw.flags & 4 != 0).then(|| [raw.selections[0].center, raw.selections[1].center]);
        Ok(MeasurementReport {
            selections: properties,
            distance: (raw.flags & 1 != 0).then_some(raw.distance),
            closest_points: (raw.flags & 1 != 0).then_some([raw.point_a, raw.point_b]),
            angle_degrees: (raw.flags & 2 != 0).then_some(raw.angle_degrees),
            center_distance: (raw.flags & 4 != 0).then_some(raw.center_distance),
            center_points,
            maximum_distance: (raw.flags & 8 != 0).then_some(raw.maximum_distance),
            maximum_points: (raw.flags & 8 != 0)
                .then_some([raw.maximum_point_a, raw.maximum_point_b]),
        })
    }
}
impl DetachedInterferenceKernel {
    /// A selected pair must be measured even when the bodies are far apart.
    pub fn inspect_pair(
        &self,
        pair: &[limo_cad_assembly::InstanceBodyPoseDto; 2],
    ) -> Result<limo_cad_assembly::InterferencePairResultDto, String> {
        crate::exact_pair_result(&self.0, &pair[0], &pair[1], 0.)
    }

    pub fn evaluate_motion(
        &self,
        assembly: &limo_cad_sketch::AssemblyDocumentDto,
        scene: &limo_cad_solid::SolidSceneDto,
        request: &limo_cad_sketch::EvaluateMotionStudyRequestDto,
    ) -> Result<limo_cad_sketch::MotionStudyEvaluationDto, String> {
        crate::evaluate_motion_study_document(assembly, scene, &self.0, request)
    }

    pub fn inspect_swept(
        &self,
        assembly: &limo_cad_sketch::AssemblyDocumentDto,
        scene: &limo_cad_solid::SolidSceneDto,
        request: &limo_cad_sketch::SweptCollisionRequestDto,
    ) -> Result<limo_cad_sketch::SweptCollisionReportDto, String> {
        crate::exact_swept_collision_document(assembly, scene, &self.0, request)
    }

    pub fn inspect(
        &self,
        scene: &limo_cad_solid::SolidSceneDto,
        poses: &[limo_cad_assembly::InstanceBodyPoseDto],
        request: &limo_cad_assembly::InterferenceCheckRequestDto,
    ) -> Result<limo_cad_assembly::InterferenceReportDto, String> {
        crate::exact_interference_report(&self.0, scene, poses, request)
    }
}
impl DetachedSectionKernel {
    pub fn inspect(
        &self,
        request: &crate::section_review::SectionReviewRequest,
    ) -> Result<crate::section_review::SectionReview, crate::section_review::SectionReviewError>
    {
        crate::section_review::inspect_kernel(&self.0, request)
    }
    /// Viewport clipping includes whole retained solids and empty discarded sides.
    /// The single-body inspection API keeps its contact-only report semantics.
    pub fn inspect_retained(
        &self,
        request: &crate::section_review::SectionReviewRequest,
    ) -> Result<crate::section_review::SectionReview, crate::section_review::SectionReviewError>
    {
        crate::section_review::inspect_retained_kernel(&self.0, request)
    }
}
impl DetachedMeshKernel {
    /// Exact AP242 output from independently owned selected B-reps.
    pub fn export_step(&self, request: &StepExportRequest) -> Result<Vec<u8>, OcctError> {
        self.0.export_step(request)
    }
    pub fn tessellate(&self, request: &MeshExportRequest) -> Result<Vec<TriangleMesh>, OcctError> {
        self.0.tessellate_bodies(request)
    }
}
impl DetachedDrawingKernel {
    pub fn project(
        &self,
        scene: &limo_cad_solid::SolidSceneDto,
        assembly: &limo_cad_assembly::AssemblyDocumentDto,
        request: &DrawingProjectionRequest,
    ) -> Result<DrawingProjectionDto, OcctError> {
        crate::project_drawing(&self.0, scene, assembly, request)
    }
}

impl std::fmt::Debug for OcctKernel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OcctKernel").finish_non_exhaustive()
    }
}

/// What the application chose for itself: see [`choose_limo_kernel`].
static LIMO_KERNEL_CHOSEN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// The modelling kernel is chosen per process. `LIMO_CAD_KERNEL` decides
/// when it names one: `limo` selects Limo CAD's own analytic kernel, anything
/// else Open CASCADE. When it names none the application's own choice
/// stands, and that is Open CASCADE unless [`choose_limo_kernel`] said
/// otherwise.
pub fn limo_kernel_selected() -> bool {
    kernel_named_in_environment().unwrap_or_else(|| LIMO_KERNEL_CHOSEN.load(Ordering::Relaxed))
}

/// What `LIMO_CAD_KERNEL` says, if it says anything: true for the Limo
/// kernel. A variable that is set but empty says nothing.
pub fn kernel_named_in_environment() -> Option<bool> {
    let named = std::env::var_os("LIMO_CAD_KERNEL").filter(|value| !value.is_empty())?;
    Some(named.eq_ignore_ascii_case("limo"))
}

/// The application's own choice of kernel, for a process whose environment
/// names none. It is made once, before the first kernel: a document keeps
/// the kernel it was opened on, and the kernels a document makes on the side
/// to try a change out have to be of the same kind as its own.
pub fn choose_limo_kernel(limo: bool) {
    LIMO_KERNEL_CHOSEN.store(limo, Ordering::Relaxed);
}

/// Opt-in kernel benchmarking: `LIMO_CAD_KERNEL_TIMING=<file>` appends one
/// line per recompute. Unset in normal use.
fn kernel_timing_log() -> Option<&'static std::path::Path> {
    static LOG: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    LOG.get_or_init(|| {
        std::env::var_os("LIMO_CAD_KERNEL_TIMING")
            .filter(|value| !value.is_empty())
            .map(std::path::PathBuf::from)
    })
    .as_deref()
}

/// Opt-in proof of the kernels against each other: `LIMO_CAD_KERNEL_WEIGH=
/// <file>`. A recompute that finds that file there and empty writes into
/// it what every body holds, a line to a body: its number and its volume
/// as [`OcctKernel::weigh`] gives it. Beside it, as `<file>.plan.json`, it
/// leaves the plan that made those bodies, for anyone who wants to make
/// them again a feature at a time. Whoever wants the bodies weighed empties
/// the file and asks for a recompute. Unset in normal use.
fn kernel_weigh_log() -> Option<&'static std::path::Path> {
    static LOG: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    LOG.get_or_init(|| {
        std::env::var_os("LIMO_CAD_KERNEL_WEIGH")
            .filter(|value| !value.is_empty())
            .map(std::path::PathBuf::from)
    })
    .as_deref()
}

const LIMO_SERVICE_UNAVAILABLE: &str =
    "This operation still runs on Open CASCADE and is not available with the Limo kernel yet";

impl OcctKernel {
    /// True when Limo CAD's own kernel evaluates this document.
    pub fn uses_limo_kernel(&self) -> bool {
        self.limo.is_some()
    }

    /// Exact OCCT shapes behind the read-only services (drawings, sections,
    /// interference, measurement, STEP).
    fn shapes(&self) -> Result<&ffi::Kernel, OcctError> {
        if self.limo.is_some() {
            return Err(OcctError(LIMO_SERVICE_UNAVAILABLE.into()));
        }
        self.inner
            .as_ref()
            .ok_or_else(|| OcctError("OCCT kernel was released".into()))
    }

    pub(crate) fn section_geometry(
        &self,
        request: &crate::section_review::SectionReviewRequest,
    ) -> Result<crate::section_review::SectionGeometry, OcctError> {
        self.section_geometry_retained(request, false)
    }
    pub(crate) fn section_geometry_retained(
        &self,
        request: &crate::section_review::SectionReviewRequest,
        retain_unintersected: bool,
    ) -> Result<crate::section_review::SectionGeometry, OcctError> {
        request.validate().map_err(OcctError)?;
        if let Some(limo) = &self.limo {
            return limo_section_geometry(limo, request, retain_unintersected);
        }
        let raw = self
            .shapes()?
            .section_geometry(
                request.body_id.0,
                &ffi::FfiSectionOptions {
                    axis: request.plane.axis() as u8,
                    offset: request.offset_mm,
                    keep_positive: request.keep_positive,
                    deflection: request.deflection_mm,
                    include_cutaway: request.include_cutaway,
                    retain_unintersected,
                    timeout_ms: 30_000,
                    contour_points: 100_000,
                    vertices: 1_000_000,
                    edge_points: 100_000,
                },
            )
            .map_err(|e| OcctError(e.to_string()))?;
        use crate::section_review::{SectionGeometry, SectionOutcome};
        let outcome = match raw.outcome {
            0 => SectionOutcome::NoIntersection,
            1 => SectionOutcome::BoundaryContact,
            2 => SectionOutcome::MaterialSection,
            _ => return Err(OcctError("Unknown native section outcome".into())),
        };
        Ok(SectionGeometry {
            outcome,
            section: projection_polylines(&raw.offsets, &raw.points)?,
            cutaway: raw
                .has_cutaway
                .then(|| from_ffi_mesh(raw.cutaway))
                .transpose()?,
        })
    }
    pub fn new() -> Result<Self, OcctError> {
        Self::new_on(limo_kernel_selected())
    }

    /// Create an empty temporary kernel using this document's backend.
    pub fn empty_same_kind(&self) -> Result<Self, OcctError> {
        Self::new_on(self.uses_limo_kernel())
    }

    /// Create a kernel of the requested kind regardless of the process default.
    pub fn new_on(limo: bool) -> Result<Self, OcctError> {
        static NEXT_GEOMETRY_OWNER: AtomicU64 = AtomicU64::new(1);
        let geometry_owner = NEXT_GEOMETRY_OWNER
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |owner| {
                owner.checked_add(1)
            })
            .map_err(|_| OcctError("OCCT kernel owner space exhausted".into()))?;
        let inner = ffi::new_kernel();
        if inner.is_null() {
            return Err(OcctError("OCCT kernel allocation failed".to_string()));
        }
        Ok(Self {
            inner,
            limo: limo.then(|| Box::new(limo_cad_kernel_session::Kernel::new())),
            geometry_owner,
            successful_jobs: None,
            key_reports: Vec::new(),
            support_cache: BTreeMap::new(),
            projection_cache: Mutex::new(VecDeque::new()),
            #[cfg(test)]
            last_applied_jobs: 0,
            #[cfg(test)]
            projection_calculations: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    pub fn recompute(&mut self, plan: &RecomputePlanDto) -> Result<KernelSceneDto, OcctError> {
        self.recompute_with_supports(plan, &[])
            .map(|(scene, _)| scene)
    }

    /// Owned exact shapes for one cold drawing job, without meshes, feature
    /// history or live-kernel aliases. This is deliberately a geometry copy,
    /// not a geometry-generation authority or a document reconstruction.
    pub fn detached_drawing_snapshot(
        &self,
        ids: &[limo_cad_core::BodyId],
    ) -> Result<DetachedDrawingKernel, OcctError> {
        let ids: Vec<u64> = ids.iter().map(|id| id.0).collect();
        if let Some(limo) = &self.limo {
            // Bodies of the Limo kernel are plain shared values: a
            // snapshot is another kernel holding the same ones.
            let mut result = self.empty_same_kind()?;
            result.limo = Some(Box::new(limo.snapshot(&ids)));
            return Ok(DetachedDrawingKernel(result));
        }
        let inner = self
            .shapes()?
            .drawing_snapshot(&ids)
            .map_err(|error| OcctError(error.to_string()))?;
        let mut result = self.empty_same_kind()?;
        result.inner = inner;
        Ok(DetachedDrawingKernel(result))
    }

    pub fn detached_interference_snapshot(
        &self,
        ids: &[limo_cad_core::BodyId],
    ) -> Result<DetachedInterferenceKernel, OcctError> {
        self.detached_drawing_snapshot(ids)
            .map(|snapshot| DetachedInterferenceKernel(snapshot.0))
    }

    pub fn detached_measurement_snapshot(
        &self,
        ids: &[limo_cad_core::BodyId],
    ) -> Result<DetachedMeasurementKernel, OcctError> {
        self.detached_drawing_snapshot(ids)
            .map(|snapshot| DetachedMeasurementKernel(snapshot.0))
    }

    pub fn detached_section_snapshot(
        &self,
        id: limo_cad_core::BodyId,
    ) -> Result<DetachedSectionKernel, OcctError> {
        self.detached_drawing_snapshot(&[id])
            .map(|snapshot| DetachedSectionKernel(snapshot.0))
    }

    pub fn detached_mesh_snapshot(
        &self,
        ids: &[limo_cad_core::BodyId],
    ) -> Result<DetachedMeshKernel, OcctError> {
        self.detached_drawing_snapshot(ids)
            .map(|snapshot| DetachedMeshKernel(snapshot.0))
    }

    pub fn active_body_ids(&self) -> Result<Vec<limo_cad_core::BodyId>, OcctError> {
        if let Some(limo) = &self.limo {
            return Ok(limo
                .body_ids()
                .into_iter()
                .map(limo_cad_core::BodyId)
                .collect());
        }
        let kernel = self
            .inner
            .as_ref()
            .ok_or_else(|| OcctError("OCCT kernel was released".into()))?;
        Ok(kernel
            .body_ids()
            .into_iter()
            .map(limo_cad_core::BodyId)
            .collect())
    }

    /// Authoritative live B-rep generations. Existing bodies mentioned as job
    /// inputs or outputs, including their prior job-connected native subshape
    /// dependency groups, are conservatively invalidated before mutation even
    /// on failure. Independent bodies survive successful append unchanged.
    /// This does not enable reuse of serialized scene/mesh data by itself.
    pub fn body_geometry_identities(
        &self,
    ) -> Result<BTreeMap<limo_cad_core::BodyId, crate::KernelBodyGeometryIdentity>, OcctError> {
        if let Some(limo) = &self.limo {
            return Ok(limo
                .generations()
                .into_iter()
                .map(|(id, generation)| {
                    (
                        limo_cad_core::BodyId(id),
                        crate::KernelBodyGeometryIdentity {
                            kernel_owner: self.geometry_owner,
                            generation,
                        },
                    )
                })
                .collect());
        }
        let generations = self
            .inner
            .as_ref()
            .ok_or_else(|| OcctError("OCCT kernel was released".into()))?
            .body_generations()
            .map_err(|error| OcctError(error.to_string()))?;
        Ok(generations
            .into_iter()
            .map(|body| {
                (
                    limo_cad_core::BodyId(body.body_id),
                    crate::KernelBodyGeometryIdentity {
                        kernel_owner: self.geometry_owner,
                        generation: body.generation,
                    },
                )
            })
            .collect())
    }

    /// What the last replay made of the edges of each fillet and chamfer,
    /// and of the faces of each shell and external thread: every one of
    /// them by the key this kernel knows it by and by its mark. A project
    /// finished on the other kernel is found by its marks, and this says
    /// what its edges and faces are called here.
    pub fn feature_keys(&self) -> Vec<limo_cad_solid::FeatureKeysDto> {
        match &self.limo {
            Some(limo) => limo.feature_keys(),
            None => self.key_reports.iter().flatten().cloned().collect(),
        }
    }

    /// What a body holds, to twelve digits: for holding one kernel against
    /// the other. Open CASCADE integrates until that many stand, which the
    /// measure tool does not wait for; on a body with spline faces its one
    /// pass is out in the seventh digit. The Limo kernel weighs flats,
    /// cylinders, cones, balls and rings in closed form.
    pub fn weigh(&self, body: limo_cad_core::BodyId) -> Result<f64, String> {
        match &self.limo {
            Some(limo) => limo
                .body(body.0)
                .map(|found| limo_cad_kernel::props::mass(found).volume)
                .ok_or_else(|| "the body to weigh is missing".to_string()),
            None => self.inner.weighed(body.0).map_err(|e| e.to_string()),
        }
    }

    /// Proofs belong only to this returned scene/transaction. Failed replay
    /// produces none; cached answers survive only an identical job prefix.
    pub fn completed_jobs_match(&self, plan: &RecomputePlanDto) -> bool {
        plan.errors.is_empty()
            && self
                .successful_jobs
                .as_ref()
                .is_some_and(|jobs| jobs.len() == plan.jobs.len() && same_prefix(jobs, &plan.jobs))
    }

    /// Bounded deletion proof: resolve the final finish at its original input,
    /// then carry unchanged prefix edges through an explicit deep copy.
    /// The returned kernel owns only the new branch; this kernel is untouched.
    pub fn delete_penultimate_finish(
        &self,
        feature: limo_cad_core::FeatureId,
    ) -> Result<(Self, limo_cad_core::FeatureId, Vec<String>), OcctError> {
        let jobs = self
            .successful_jobs
            .as_ref()
            .ok_or_else(|| OcctError("Delete remap needs a healthy completed history".into()))?;
        let at = jobs
            .iter()
            .position(|j| j.feature_id() == feature)
            .ok_or_else(|| OcctError("Delete remap feature is inactive or missing".into()))?;
        if at + 2 != jobs.len() {
            return Err(OcctError(
                "Delete remap currently requires the final two solid jobs".into(),
            ));
        }
        if let Some(limo) = &self.limo {
            // The Limo kernel names an edge after the faces it lies
            // between, not after its place in a list. The finish that
            // stays is replayed on the history without the deleted one
            // and finds its edges by the names it already has; an edge
            // the deleted finish made is gone, and the replay says so.
            let mut consumer = jobs[at + 1].clone();
            let consumer_id = consumer.feature_id();
            let (target, keys) = match &consumer {
                KernelJobDto::Fillet(j) => (j.target_body_id, j.edge_keys.clone()),
                KernelJobDto::Chamfer(j) => (j.target_body_id, j.edge_keys.clone()),
                _ => {
                    return Err(OcctError(
                        "Delete remap requires an edge finish consumer".into(),
                    ))
                }
            };
            let removed_target = match &jobs[at] {
                KernelJobDto::Fillet(j) => Some(j.target_body_id),
                KernelJobDto::Chamfer(j) => Some(j.target_body_id),
                _ => None,
            };
            if removed_target != Some(target) {
                return Err(OcctError(
                    "Delete remap requires two consecutive finishes on one body".into(),
                ));
            }
            let mut replay = limo_cad_kernel_session::Kernel::new();
            replay.options = limo.options;
            let mut next = jobs[..at].to_vec();
            let failed = |scene: &KernelSceneDto| {
                scene
                    .errors
                    .first()
                    .map(|error| OcctError(format!("Feature {}: {}", consumer_id.0, error.message)))
            };
            let before = replay.recompute(&RecomputePlanDto {
                transaction_id: 0,
                jobs: next.clone(),
                errors: vec![],
            });
            if let Some(error) = failed(&before) {
                return Err(error);
            }
            let keys = replay.edge_names(target.0, &keys).map_err(|_| {
                OcctError(format!(
                    "Feature {}: Delete remap: consumed/generated/modified edge has no \
                     unchanged prefix survivor; reselect support",
                    consumer_id.0
                ))
            })?;
            match &mut consumer {
                KernelJobDto::Fillet(j) => j.edge_keys = keys.clone(),
                KernelJobDto::Chamfer(j) => j.edge_keys = keys.clone(),
                _ => unreachable!(),
            }
            next.push(consumer);
            let after = replay.recompute(&RecomputePlanDto {
                transaction_id: 0,
                jobs: next.clone(),
                errors: vec![],
            });
            if let Some(error) = failed(&after) {
                return Err(error);
            }
            let mut branch = self.empty_same_kind()?;
            branch.limo = Some(Box::new(replay));
            branch.successful_jobs = Some(next);
            return Ok((branch, consumer_id, keys));
        }
        let mut branch = self.empty_same_kind()?;
        for job in &jobs[..at] {
            branch
                .inner
                .pin_mut()
                .apply_job(&to_ffi_job(job)?)
                .map_err(|e| OcctError(e.to_string()))?;
        }
        let mut indices = Vec::new();
        let inner = branch
            .inner
            .pin_mut()
            .delete_finish_branch(
                &to_ffi_job(&jobs[at])?,
                &to_ffi_job(&jobs[at + 1])?,
                &mut indices,
            )
            .map_err(|e| OcctError(format!("Feature {}: {e}", jobs[at + 1].feature_id().0)))?;
        branch.inner = inner;
        let keys = indices
            .iter()
            .map(|i| format!("edge:{i}"))
            .collect::<Vec<_>>();
        let mut next = jobs[..at].to_vec();
        let mut consumer = jobs[at + 1].clone();
        match &mut consumer {
            KernelJobDto::Fillet(j) => j.edge_keys = keys.clone(),
            KernelJobDto::Chamfer(j) => j.edge_keys = keys.clone(),
            _ => {
                return Err(OcctError(
                    "Delete remap requires an edge finish consumer".into(),
                ))
            }
        }
        let consumer_id = consumer.feature_id();
        next.push(consumer);
        branch.successful_jobs = Some(next);
        Ok((branch, consumer_id, keys))
    }

    pub fn recompute_with_supports(
        &mut self,
        plan: &RecomputePlanDto,
        queries: &[limo_cad_solid::HistorySupportQuery],
    ) -> Result<(KernelSceneDto, BTreeSet<limo_cad_core::FeatureId>), OcctError> {
        let result = self.recompute_timed(plan, queries);
        if let (Some(asked), Ok((scene, _))) = (kernel_weigh_log(), &result) {
            let wanted = std::fs::metadata(asked).is_ok_and(|file| file.len() == 0);
            if wanted && scene.errors.is_empty() {
                let lines: String = scene
                    .bodies
                    .iter()
                    .map(|body| match self.weigh(body.body_id) {
                        Ok(held) => format!("{}\t{held:.17e}\n", body.body_id.0),
                        Err(why) => format!("{}\t{why}\n", body.body_id.0),
                    })
                    .collect();
                let _ = std::fs::write(asked, lines);
                if let Ok(plan) = serde_json::to_vec(plan) {
                    let mut beside = asked.as_os_str().to_owned();
                    beside.push(".plan.json");
                    let _ = std::fs::write(beside, plan);
                }
            }
        }
        result
    }

    fn recompute_timed(
        &mut self,
        plan: &RecomputePlanDto,
        queries: &[limo_cad_solid::HistorySupportQuery],
    ) -> Result<(KernelSceneDto, BTreeSet<limo_cad_core::FeatureId>), OcctError> {
        let Some(log) = kernel_timing_log() else {
            return self.recompute_untimed(plan, queries);
        };
        let started = std::time::Instant::now();
        let result = self.recompute_untimed(plan, queries);
        let elapsed = started.elapsed().as_nanos();
        // One line per recompute: kernel, jobs, feature errors, nanoseconds.
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
        {
            use std::io::Write as _;
            let errors = result
                .as_ref()
                .map_or(usize::MAX, |(scene, _)| scene.errors.len());
            let _ = writeln!(
                file,
                "{}\t{}\t{errors}\t{elapsed}",
                if self.limo.is_some() { "limo" } else { "occt" },
                plan.jobs.len(),
            );
        }
        result
    }

    fn recompute_untimed(
        &mut self,
        plan: &RecomputePlanDto,
        queries: &[limo_cad_solid::HistorySupportQuery],
    ) -> Result<(KernelSceneDto, BTreeSet<limo_cad_core::FeatureId>), OcctError> {
        if let Some(limo) = &mut self.limo {
            // A project older than marks is carried over by the kernel that
            // wrote it: see `marked_by_the_reference`.
            let marked = marked_by_the_reference(plan);
            let (scene, verified) =
                limo.recompute_with_supports(marked.as_ref().unwrap_or(plan), queries);
            self.projection_cache.get_mut().unwrap().clear();
            self.support_cache.clear();
            self.successful_jobs = scene.errors.is_empty().then(|| plan.jobs.clone());
            #[cfg(test)]
            {
                self.last_applied_jobs = limo.last_applied_jobs;
            }
            return Ok((scene, verified));
        }
        let queries = queries
            .iter()
            .filter_map(|query| {
                plan.jobs
                    .iter()
                    .rposition(|job| job.feature_id() == query.after_feature)
                    .map(|index| (index, *query))
            })
            .collect::<Vec<_>>();
        let previous = self.successful_jobs.take();
        let unchanged = previous
            .as_ref()
            .is_some_and(|jobs| jobs.len() == plan.jobs.len() && same_prefix(jobs, &plan.jobs));
        if !plan.errors.is_empty() || !unchanged {
            self.projection_cache.get_mut().unwrap().clear();
        }
        let mut reused = previous
            .as_ref()
            .filter(|jobs| {
                plan.errors.is_empty()
                    && jobs.len() <= plan.jobs.len()
                    && same_prefix(jobs, &plan.jobs)
            })
            .map_or(0, Vec::len);
        if queries.iter().any(|(index, query)| {
            *index < reused && !self.support_cache.contains_key(&(*index, query.face_id))
        }) {
            reused = 0;
        }
        // Cache only the current document's requests, not every face ever
        // selected while editing an otherwise unchanged job prefix.
        self.support_cache.retain(|key, _| {
            queries
                .iter()
                .any(|(index, query)| *key == (*index, query.face_id))
        });
        let mut pinned = self.inner.pin_mut();
        if reused == 0 {
            pinned.as_mut().reset();
            self.support_cache.clear();
        }
        #[cfg(test)]
        {
            self.last_applied_jobs = 0;
        }
        let mut errors = plan.errors.clone();
        self.key_reports.truncate(reused);
        for (index, job) in plan.jobs.iter().enumerate().skip(reused) {
            // A feature whose edges or faces the Limo kernel named is
            // found by their marks, and goes on under the counts this
            // kernel knows them by.
            let (job, report) = match by_count(&pinned, job) {
                Ok(found) => found,
                Err(error) => {
                    errors.push(KernelFeatureErrorDto {
                        feature_id: job.feature_id(),
                        message: error.to_string(),
                    });
                    break;
                }
            };
            let job = job.as_ref();
            let ffi_job = match to_ffi_job(job) {
                Ok(job) => job,
                Err(error) => {
                    errors.push(KernelFeatureErrorDto {
                        feature_id: job.feature_id(),
                        message: error.to_string(),
                    });
                    break;
                }
            };
            #[cfg(test)]
            {
                self.last_applied_jobs += 1;
            }
            if let Err(error) = pinned.as_mut().apply_job(&ffi_job) {
                errors.push(KernelFeatureErrorDto {
                    feature_id: job.feature_id(),
                    message: error.to_string(),
                });
                break;
            }
            self.key_reports.push(report);
            if queries.iter().any(|(at, _)| *at == index) {
                let keys = pinned
                    .as_ref()
                    .planar_face_keys()
                    .map_err(|error| OcctError(error.to_string()))?;
                let faces = keys
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|key| {
                        limo_cad_solid::stable_face_id(
                            limo_cad_core::BodyId(key[0]),
                            &format!("face:{}", key[1]),
                        )
                    })
                    .collect::<BTreeSet<_>>();
                for (_, query) in queries.iter().filter(|(at, _)| *at == index) {
                    self.support_cache
                        .insert((index, query.face_id), faces.contains(&query.face_id));
                }
            }
        }

        let body_ids = self
            .inner
            .as_ref()
            .ok_or_else(|| OcctError("OCCT kernel was released".to_string()))?
            .body_ids();
        let mut bodies = Vec::with_capacity(body_ids.len());
        for body_id in body_ids {
            let raw = self
                .inner
                .as_ref()
                .ok_or_else(|| OcctError("OCCT kernel was released".to_string()))?
                .mesh(body_id)
                .map_err(|error| OcctError(error.to_string()))?;
            bodies.push(from_ffi_mesh(raw)?);
        }
        let mut verified = BTreeSet::new();
        if errors.is_empty() {
            self.successful_jobs = Some(plan.jobs.clone());
            for (index, query) in queries {
                if self.support_cache.get(&(index, query.face_id)) == Some(&true) {
                    verified.insert(query.sketch_id);
                }
            }
        } else {
            self.support_cache.clear();
        }
        Ok((KernelSceneDto { bodies, errors }, verified))
    }

    /// Serialize selected (or all) live B-reps as an AP242 STEP exchange
    /// file. Tessellated meshes are never used for export.
    pub fn export_step(&self, request: &StepExportRequest) -> Result<Vec<u8>, OcctError> {
        let body_ids = request.body_ids.iter().map(|id| id.0).collect::<Vec<_>>();
        let thread_metadata_json =
            serde_json::to_string(&request.thread_metadata).map_err(|error| {
                OcctError(format!("could not serialize STEP thread metadata: {error}"))
            })?;
        if let Some(limo) = &self.limo {
            return limo_export_step(limo, request, &thread_metadata_json);
        }
        let mut thread_metadata_hex = String::with_capacity(thread_metadata_json.len() * 2);
        for byte in thread_metadata_json.bytes() {
            write!(&mut thread_metadata_hex, "{byte:02x}")
                .map_err(|error| OcctError(format!("could not encode STEP metadata: {error}")))?;
        }
        let mut occurrence_placements_hex = String::with_capacity(request.occurrences.len() * 160);
        for occurrence in &request.occurrences {
            let values = occurrence
                .translation
                .iter()
                .chain(occurrence.rotation.iter())
                .copied()
                .collect::<Vec<_>>();
            if values.iter().any(|value| !value.is_finite()) {
                return Err(OcctError(format!(
                    "STEP occurrence {} has a non-finite placement",
                    occurrence.occurrence_id
                )));
            }
            let magnitude = occurrence
                .rotation
                .iter()
                .map(|value| value * value)
                .sum::<f64>();
            if magnitude <= 1.0e-24 {
                return Err(OcctError(format!(
                    "STEP occurrence {} has a degenerate rotation",
                    occurrence.occurrence_id
                )));
            }
            for value in [
                occurrence.body_id.0,
                occurrence.occurrence_id,
                occurrence.component_id,
            ] {
                for byte in value.to_le_bytes() {
                    write!(&mut occurrence_placements_hex, "{byte:02x}").map_err(|error| {
                        OcctError(format!("could not encode STEP occurrence id: {error}"))
                    })?;
                }
            }
            for value in occurrence
                .translation
                .iter()
                .chain(occurrence.rotation.iter())
            {
                for byte in value.to_le_bytes() {
                    write!(&mut occurrence_placements_hex, "{byte:02x}").map_err(|error| {
                        OcctError(format!("could not encode STEP occurrence pose: {error}"))
                    })?;
                }
            }
        }
        self.shapes()?
            .export_step(&body_ids, &thread_metadata_hex, &occurrence_placements_hex)
            .map_err(|error| OcctError(error.to_string()))
    }

    /// Generate exact OCCT hidden-line projection curves from the active
    /// B-reps. This deliberately bypasses viewport tessellation.
    pub fn drawing_projection(
        &self,
        request: &DrawingProjectionRequest,
    ) -> Result<DrawingProjectionDto, OcctError> {
        validate_projection_basis(request.direction, request.up)?;
        if !request.deflection.is_finite() || request.deflection <= 0.0 {
            return Err(OcctError(
                "drawing projection deflection must be positive and finite".to_string(),
            ));
        }
        if let Some(section) = &request.section_plane {
            if section
                .point
                .iter()
                .chain(section.normal.iter())
                .any(|value| !value.is_finite())
                || section
                    .normal
                    .iter()
                    .map(|value| value * value)
                    .sum::<f64>()
                    < 1.0e-12
            {
                return Err(OcctError(
                    "drawing section plane must contain a finite point and non-zero normal"
                        .to_string(),
                ));
            }
            if section
                .depth
                .is_some_and(|depth| !depth.is_finite() || depth <= 0.0)
            {
                return Err(OcctError(
                    "drawing section depth must be a positive finite model distance".to_string(),
                ));
            }
        }
        let assembly_scope = request.scope == limo_cad_sketch::DrawingViewScope::Assembly;
        if assembly_scope
            && request
                .resolved_occurrences
                .as_ref()
                .is_none_or(Vec::is_empty)
        {
            return Err(OcctError(
                "Assembly drawing requires nonempty host-resolved occurrences".into(),
            ));
        }
        if let Some((_, projection)) = self
            .projection_cache
            .lock()
            .unwrap()
            .iter()
            .find(|(key, _)| key == request)
        {
            return Ok(projection.clone());
        }
        if let Some(limo) = &self.limo {
            return limo_drawing_projection(limo, request);
        }
        // These buffers belong to the native HLR call, not cache lookup.
        // A retained projection must not copy every occurrence pose and body
        // ID merely to discard those buffers on the read-only hit path.
        let occurrences = request
            .resolved_occurrences
            .iter()
            .flatten()
            .map(|pose| ffi::FfiBodyPlacement {
                body_id: pose.body_id.0,
                translation: pose.translation,
                rotation: pose.rotation,
            })
            .collect::<Vec<_>>();
        let body_ids = request.body_ids.iter().map(|id| id.0).collect::<Vec<_>>();
        #[cfg(test)]
        self.projection_calculations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let raw = self
            .shapes()?
            .drawing_projection(
                &body_ids,
                &occurrences,
                &ffi::FfiDrawingOptions {
                    assembly_scope,
                    direction: request.direction,
                    up: request.up,
                    include_hidden: request.include_hidden,
                    include_tangent_edges: request.include_tangent_edges,
                    deflection: request.deflection.clamp(1.0e-4, 10.0),
                    has_section_plane: request.section_plane.is_some(),
                    section_point: request
                        .section_plane
                        .as_ref()
                        .map_or([0.0; 3], |plane| plane.point),
                    section_normal: request
                        .section_plane
                        .as_ref()
                        .map_or([0.0, 0.0, 1.0], |plane| plane.normal),
                    has_section_depth: request
                        .section_plane
                        .as_ref()
                        .and_then(|plane| plane.depth)
                        .is_some(),
                    section_depth: request
                        .section_plane
                        .as_ref()
                        .and_then(|plane| plane.depth)
                        .unwrap_or(0.0),
                },
            )
            .map_err(|error| {
                OcctError(format!(
                    "Drawing projection for bodies {:?}, section {:?}: {error}",
                    request.body_ids, request.section_plane
                ))
            })?;
        let projection = projection_from_ffi(raw)?;

        let weight = |projection: &DrawingProjectionDto| {
            projection
                .visible
                .iter()
                .chain(&projection.hidden)
                .chain(&projection.section)
                .map(|line| line.points.len())
                .sum::<usize>()
        };
        let points = weight(&projection);
        const MAX_POINTS: usize = 500_000;
        if points <= MAX_POINTS {
            let mut cache = self.projection_cache.lock().unwrap();
            let mut retained = cache.iter().map(|(_, value)| weight(value)).sum::<usize>();
            while cache.len() >= 16 || retained + points > MAX_POINTS {
                if let Some((_, oldest)) = cache.pop_front() {
                    retained -= weight(&oldest);
                } else {
                    break;
                }
            }
            cache.push_back((request.clone(), projection.clone()));
        }
        Ok(projection)
    }

    pub fn exact_interference(
        &self,
        a: PlacedBodyQueryDto,
        b: PlacedBodyQueryDto,
    ) -> Result<ExactInterferenceResultDto, OcctError> {
        if let Some(limo) = &self.limo {
            return limo_exact_interference(limo, &a, &b);
        }
        let raw = self
            .shapes()?
            .exact_interference(
                &ffi::FfiBodyPlacement {
                    body_id: a.body_id.0,
                    translation: a.translation,
                    rotation: a.rotation,
                },
                &ffi::FfiBodyPlacement {
                    body_id: b.body_id.0,
                    translation: b.translation,
                    rotation: b.rotation,
                },
            )
            .map_err(|error| OcctError(error.to_string()))?;
        Ok(ExactInterferenceResultDto {
            minimum_clearance_mm: raw.minimum_clearance_mm,
            overlap_volume_mm3: raw.overlap_volume_mm3,
            closest_point_a: [
                raw.closest_point_a_x,
                raw.closest_point_a_y,
                raw.closest_point_a_z,
            ],
            closest_point_b: [
                raw.closest_point_b_x,
                raw.closest_point_b_y,
                raw.closest_point_b_z,
            ],
        })
    }

    /// Tessellate selected (or all) live bodies with configurable deflection.
    pub fn tessellate_bodies(
        &self,
        request: &MeshExportRequest,
    ) -> Result<Vec<TriangleMesh>, OcctError> {
        if let Some(limo) = &self.limo {
            return limo_tessellate_bodies(limo, request);
        }
        let kernel = self.shapes()?;
        let available = kernel.body_ids();
        if available.is_empty() {
            return Err(OcctError(
                "There are no active bodies to export.".to_string(),
            ));
        }
        let selected: Vec<u64> = if request.body_ids.is_empty() {
            available
        } else {
            let mut ids = request.body_ids.iter().map(|id| id.0).collect::<Vec<_>>();
            ids.sort_unstable();
            ids.dedup();
            for body_id in &ids {
                if !available.contains(body_id) {
                    return Err(OcctError(format!("Selected body {body_id} is not active.")));
                }
            }
            ids
        };
        let mut meshes = Vec::with_capacity(selected.len());
        for body_id in selected {
            let mut raw = kernel
                .mesh_with_deflection(
                    body_id,
                    request.linear_deflection,
                    request.angular_deflection,
                )
                .map_err(|error| OcctError(error.to_string()))?;
            let export_positions = std::mem::take(&mut raw.export_positions);
            if export_positions.len() != raw.positions.len()
                || export_positions
                    .iter()
                    .any(|coordinate| !coordinate.is_finite())
            {
                return Err(OcctError(
                    "OCCT bridge returned malformed native export positions".into(),
                ));
            }
            let body = from_ffi_mesh(raw)?;
            let mut mesh = TriangleMesh::from_kernel_body(&body, format!("Body{}", body_id));
            mesh.positions = export_positions;
            meshes.push(mesh);
        }
        Ok(meshes)
    }

    pub fn export_stl(&self, request: &MeshExportRequest) -> Result<Vec<u8>, OcctError> {
        let meshes = self.tessellate_bodies(request)?;
        limo_cad_export::write_stl(&meshes).map_err(|error| OcctError(error.to_string()))
    }

    pub fn export_3mf(
        &self,
        request: &MeshExportRequest,
        appearances: &[BodyAppearance],
    ) -> Result<Vec<u8>, OcctError> {
        let meshes = self.tessellate_bodies(request)?;
        limo_cad_export::ExportFacade::export_3mf(&meshes, appearances, request)
            .map_err(|error| OcctError(error.to_string()))
    }
}

/// The line drawing of a view, made by the Limo kernel: edges and outlines
/// sorted into what the eye sees and what is behind something, and the
/// outlines of the material a cutting plane goes through.
/// The Limo kernel's exact bodies as an AP242 STEP file: the selected
/// bodies as they are, or one placed copy for every occurrence.
fn limo_export_step(
    limo: &limo_cad_kernel_session::Kernel,
    request: &StepExportRequest,
    thread_metadata_json: &str,
) -> Result<Vec<u8>, OcctError> {
    use limo_cad_kernel::{v3, Body, Xform, V3};
    let fail = |message: &str| OcctError(message.to_string());
    if limo.body_ids().is_empty() {
        return Err(fail("there are no active bodies to export"));
    }
    let mut parts: Vec<(String, Body)> = Vec::new();
    if !request.occurrences.is_empty() {
        for occurrence in &request.occurrences {
            let body = limo
                .body(occurrence.body_id.0)
                .ok_or_else(|| fail("assembly STEP occurrence references a missing body"))?;
            if occurrence
                .translation
                .iter()
                .chain(occurrence.rotation.iter())
                .any(|value| !value.is_finite())
            {
                return Err(OcctError(format!(
                    "STEP occurrence {} has a non-finite placement",
                    occurrence.occurrence_id
                )));
            }
            let [x, y, z] = occurrence.translation;
            let pose =
                Xform::rigid(v3(x, y, z), occurrence.rotation, V3::ZERO).ok_or_else(|| {
                    OcctError(format!(
                        "STEP occurrence {} has a degenerate rotation",
                        occurrence.occurrence_id
                    ))
                })?;
            let name = if occurrence.name.is_empty() {
                format!("Body{}", occurrence.body_id.0)
            } else {
                occurrence.name.clone()
            };
            parts.push((name, body.transformed(&pose)));
        }
    } else {
        let ids: Vec<u64> = if request.body_ids.is_empty() {
            limo.body_ids()
        } else {
            request.body_ids.iter().map(|id| id.0).collect()
        };
        for id in ids {
            let body = limo
                .body(id)
                .ok_or_else(|| fail("selected STEP export body is missing"))?;
            parts.push((format!("Body{id}"), body.clone()));
        }
    }
    // Thread callouts travel in the header, as with the reference kernel.
    let mut description = String::from("Limo CAD AP242");
    if thread_metadata_json.len() > 2 {
        description.push_str("; LIMO_CAD_THREAD_METADATA_V1_HEX=");
        for byte in thread_metadata_json.bytes() {
            write!(&mut description, "{byte:02x}")
                .map_err(|error| OcctError(format!("could not encode STEP metadata: {error}")))?;
        }
    }
    let borrowed: Vec<(String, &Body)> = parts.iter().map(|(n, b)| (n.clone(), b)).collect();
    Ok(limo_cad_kernel::step::write(&borrowed, &description).into_bytes())
}

/// Read-only measurements of one or two selections of the Limo kernel's
/// bodies: what each is, and how they stand to each other.
fn limo_measure(
    limo: &limo_cad_kernel_session::Kernel,
    selections: &[crate::measurement::ResolvedMeasurementSelection],
) -> Result<crate::measurement::MeasurementReport, OcctError> {
    use crate::measurement::{MeasurementProperties, MeasurementReport};
    use limo_cad_kernel::near::{gap, Part};
    use limo_cad_kernel::{props, v3, Body, CurveKind, SurfKind, Xform, V3};
    let fail = |message: &str| OcctError(message.to_string());
    if selections.is_empty() || selections.len() > 2 {
        return Err(fail("Measure requires one or two selections"));
    }
    /// What a selection points along, for angles: a straight edge, the
    /// normal of a flat face, the axis of a whole circle or of an arc.
    #[derive(Clone, Copy, PartialEq)]
    enum Along {
        Nothing,
        Line,
        Plane,
        Circle,
        Arc,
    }
    struct Seen {
        body: Body,
        kind: u8,
        index: u32,
        point: V3,
        along: Along,
        direction: V3,
        centre: V3,
        radius: f64,
    }
    let mut seen: Vec<Seen> = Vec::new();
    let mut properties: Vec<MeasurementProperties> = Vec::new();
    for selection in selections {
        let source = limo
            .body(selection.body_id.0)
            .ok_or_else(|| fail("Measurement body is missing"))?;
        let [x, y, z] = selection.translation;
        let pose = Xform::rigid(v3(x, y, z), selection.rotation, V3::ZERO)
            .ok_or_else(|| fail("Measurement rotation is degenerate"))?;
        let body = source.transformed(&pose);
        let count = match selection.kind {
            0 => 1,
            1 => body.face_count(),
            2..=5 => body.edge_count(),
            _ => return Err(fail("Unknown measurement selection")),
        };
        if selection.index as usize >= count {
            return Err(fail("Measurement topology is missing"));
        }
        let index = selection.index;
        let mut found = MeasurementProperties::default();
        let mut this = Seen {
            kind: selection.kind,
            index,
            point: V3::ZERO,
            along: Along::Nothing,
            direction: V3::Z,
            centre: V3::ZERO,
            radius: 0.0,
            body,
        };
        let body = &this.body;
        match selection.kind {
            0 => {
                let mass = props::mass(body);
                found.area = Some(mass.area);
                found.volume = Some(mass.volume.abs());
                let bounds = props::bounds(body);
                if !bounds.is_empty() {
                    found.size = Some((bounds.hi - bounds.lo).arr());
                }
            }
            1 => {
                found.area = Some(
                    props::face_area(body, index)
                        .ok_or_else(|| fail("The area of this face could not be measured"))?,
                );
                found.loop_length = Some(body.face_hes(index).map(|h| body.e_length(h >> 1)).sum());
                let surface = body.f_surface(index);
                match surface.kind {
                    SurfKind::Plane => {
                        this.along = Along::Plane;
                        this.direction = surface.f.z;
                        // A disc: the outer loop is one whole circle.
                        let rings: Vec<u32> = body
                            .face_loops(index)
                            .filter_map(|l| {
                                let mut hes = body.loop_hes(l);
                                let (first, more) = (hes.next()?, hes.next());
                                let e = first >> 1;
                                (more.is_none()
                                    && body.e_closed(e)
                                    && body.e_curve_ref(e).kind == CurveKind::Circle)
                                    .then_some(e)
                            })
                            .collect();
                        let outer = rings.iter().copied().max_by(|a, b| {
                            body.e_curve_ref(*a).r.total_cmp(&body.e_curve_ref(*b).r)
                        });
                        if let Some(e) = outer {
                            let circle = body.e_curve_ref(e);
                            let within = body.face_hes(index).all(|h| {
                                h >> 1 == e
                                    || body.e_mid(h >> 1).dist(circle.f.o) <= circle.r + 1.0e-9
                            });
                            if within {
                                found.center = Some(circle.f.o.arr());
                                found.radius = Some(circle.r);
                                this.centre = circle.f.o;
                                this.radius = circle.r;
                            }
                        }
                    }
                    SurfKind::Cylinder => found.radius = Some(surface.r),
                    _ => {}
                }
            }
            2 => {
                found.length = Some(body.e_length(index));
                let curve = body.e_curve_ref(index);
                match curve.kind {
                    CurveKind::Line => {
                        this.along = Along::Line;
                        this.direction = curve.deriv(0.0).unit();
                    }
                    CurveKind::Circle => {
                        found.radius = Some(curve.r);
                        found.center = Some(curve.f.o.arr());
                        this.centre = curve.f.o;
                        this.radius = curve.r;
                        this.along = if body.e_closed(index) {
                            Along::Circle
                        } else {
                            Along::Arc
                        };
                        this.direction = curve.f.z;
                    }
                    _ => {}
                }
            }
            _ => {
                let curve = body.e_curve_ref(index);
                let [t0, t1] = body.e_t[index as usize];
                this.point = match selection.kind {
                    3 => curve.point(t0),
                    4 => curve.point(t1),
                    _ => {
                        if curve.kind != CurveKind::Circle {
                            return Err(fail(
                                "Select an analytic circular edge to measure its center",
                            ));
                        }
                        curve.f.o
                    }
                };
                found.position = Some(this.point.arr());
            }
        }
        properties.push(found);
        seen.push(this);
    }
    let mut report = MeasurementReport {
        selections: properties,
        ..MeasurementReport::default()
    };
    if let [a, b] = seen.as_slice() {
        fn part(seen: &Seen) -> Part<'_> {
            match seen.kind {
                0 => Part::body(&seen.body),
                1 => Part::face(&seen.body, seen.index),
                2 => Part::edge(&seen.body, seen.index),
                _ => Part::point(&seen.body, seen.point),
            }
        }
        let (pa, pb) = (part(a), part(b));
        let mut found = gap(&pa, &pb)
            .ok_or_else(|| fail("There is nothing to measure between these selections"))?;
        // Something wholly inside a solid is no distance from it.
        if found.distance > 1.0e-9 {
            if pa.holds(found.b) {
                found = limo_cad_kernel::near::Gap {
                    distance: 0.0,
                    a: found.b,
                    b: found.b,
                };
            } else if pb.holds(found.a) {
                found = limo_cad_kernel::near::Gap {
                    distance: 0.0,
                    a: found.a,
                    b: found.a,
                };
            }
        }
        report.distance = Some(if found.distance <= 1.0e-9 {
            0.0
        } else {
            found.distance
        });
        report.closest_points = Some([found.a.arr(), found.b.arr()]);
        let dot = a.direction.dot(b.direction).abs().clamp(0.0, 1.0);
        let straight = |along: Along| matches!(along, Along::Line | Along::Plane);
        if straight(a.along) && straight(b.along) {
            // Two lines or two planes by the angle between them, a line and
            // a plane by the angle the line rises from the plane.
            let angle = if a.along == b.along {
                dot.acos()
            } else {
                dot.asin()
            };
            report.angle_degrees = Some(angle.to_degrees());
        }
        let round = |along: Along| matches!(along, Along::Circle | Along::Arc);
        if round(a.along) && round(b.along) {
            let delta = b.centre - a.centre;
            report.center_distance = Some(delta.len());
            report.center_points = Some([a.centre.arr(), b.centre.arr()]);
            if a.along == Along::Circle && b.along == Along::Circle && dot > 1.0 - 1.0e-10 {
                // Two whole circles about parallel axes: across both, on
                // the far sides.
                let height = delta.dot(a.direction);
                let radial = (delta.len2() - height * height).max(0.0).sqrt();
                report.maximum_distance = Some((radial + a.radius + b.radius).hypot(height));
                let mut across = delta - a.direction * height;
                if across.len() < 1.0e-12 {
                    across = a.direction.cross(if a.direction.x.abs() < 0.9 {
                        V3::X
                    } else {
                        V3::Y
                    });
                }
                let across = across.unit();
                report.maximum_points = Some([
                    (a.centre - across * a.radius).arr(),
                    (b.centre + across * b.radius).arr(),
                ]);
            }
        }
    }
    Ok(report)
}

/// Clearance and shared volume of two placed bodies of the Limo kernel.
fn limo_exact_interference(
    limo: &limo_cad_kernel_session::Kernel,
    a: &PlacedBodyQueryDto,
    b: &PlacedBodyQueryDto,
) -> Result<ExactInterferenceResultDto, OcctError> {
    use limo_cad_kernel::{v3, Xform, V3};
    let placed = |query: &PlacedBodyQueryDto| {
        let body = limo
            .body(query.body_id.0)
            .ok_or_else(|| OcctError("interference query references a missing body".to_string()))?;
        let [x, y, z] = query.translation;
        let pose = Xform::rigid(v3(x, y, z), query.rotation, V3::ZERO).ok_or_else(|| {
            OcctError("interference query transform is not a finite rigid transform".to_string())
        })?;
        Ok::<_, OcctError>(body.transformed(&pose))
    };
    let (a, b) = (placed(a)?, placed(b)?);
    let found = limo_cad_kernel::near::clash(&a, &b).map_err(OcctError)?;
    Ok(ExactInterferenceResultDto {
        minimum_clearance_mm: found.clearance,
        overlap_volume_mm3: found.overlap,
        closest_point_a: found.a.arr(),
        closest_point_b: found.b.arr(),
    })
}

fn limo_drawing_projection(
    limo: &limo_cad_kernel_session::Kernel,
    request: &DrawingProjectionRequest,
) -> Result<DrawingProjectionDto, OcctError> {
    use limo_cad_kernel::project::{cut, draw, DrawOptions, View};
    use limo_cad_kernel::{v3, Body, Xform, V3};
    let vector = |a: [f64; 3]| v3(a[0], a[1], a[2]);
    let view = View::new(vector(request.direction), vector(request.up))
        .ok_or_else(|| OcctError("drawing projection direction and up are parallel".to_string()))?;
    let mut bodies: Vec<Body> = Vec::new();
    if request.scope == limo_cad_sketch::DrawingViewScope::Assembly {
        for pose in request.resolved_occurrences.iter().flatten() {
            let body = limo.body(pose.body_id.0).ok_or_else(|| {
                OcctError("drawing occurrence references a missing body".to_string())
            })?;
            let placed = Xform::rigid(vector(pose.translation), pose.rotation, V3::ZERO)
                .ok_or_else(|| {
                    OcctError(
                        "drawing occurrence placement is not a finite rigid transform".to_string(),
                    )
                })?;
            bodies.push(body.transformed(&placed));
        }
    } else {
        let mut ids: Vec<u64> = request.body_ids.iter().map(|id| id.0).collect();
        if ids.is_empty() {
            ids = limo.body_ids();
        }
        let mut seen = std::collections::BTreeSet::new();
        for id in ids {
            if seen.insert(id) {
                bodies.push(
                    limo.body(id)
                        .ok_or_else(|| OcctError("selected drawing body is missing".to_string()))?
                        .clone(),
                );
            }
        }
    }
    if bodies.is_empty() {
        return Err(OcctError(
            "there are no active bodies to project".to_string(),
        ));
    }
    let deflection = request.deflection.clamp(1.0e-4, 10.0);
    let polyline = |points: Vec<limo_cad_kernel::V2>| DrawingPolylineDto {
        points: points.into_iter().map(|p| [p.x, p.y]).collect(),
    };
    let mut section = Vec::new();
    if let Some(plane) = &request.section_plane {
        let mut kept = Vec::with_capacity(bodies.len());
        for body in &bodies {
            let result = cut(
                body,
                vector(plane.point),
                vector(plane.normal),
                plane.depth,
                deflection,
            )
            .map_err(|error| {
                OcctError(format!(
                    "Drawing projection for bodies {:?}, section {:?}: {error}",
                    request.body_ids, request.section_plane
                ))
            })?;
            section.extend(
                result
                    .outlines
                    .into_iter()
                    .map(|line| polyline(line.into_iter().map(|p| view.flat(p)).collect())),
            );
            kept.extend(result.kept);
        }
        bodies = kept;
    }
    let shown: Vec<&Body> = bodies.iter().collect();
    let drawing = draw(
        &shown,
        &view,
        &DrawOptions {
            hidden: request.include_hidden,
            smooth_edges: request.include_tangent_edges,
            deflection,
        },
    );
    let visible: Vec<DrawingPolylineDto> = drawing.visible.into_iter().map(polyline).collect();
    let hidden: Vec<DrawingPolylineDto> = drawing.hidden.into_iter().map(polyline).collect();
    let mut bounds = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for point in visible
        .iter()
        .chain(hidden.iter())
        .chain(section.iter())
        .flat_map(|line| line.points.iter())
    {
        bounds[0] = bounds[0].min(point[0]);
        bounds[1] = bounds[1].min(point[1]);
        bounds[2] = bounds[2].max(point[0]);
        bounds[3] = bounds[3].max(point[1]);
    }
    if !bounds.iter().all(|value| value.is_finite()) {
        bounds = [0.0; 4];
    }
    Ok(DrawingProjectionDto {
        topology_signatures: Default::default(),
        visible,
        hidden,
        anchors: Vec::new(),
        circles: Vec::new(),
        section,
        bounds,
    })
}

/// A section through one body, made by the Limo kernel: the outlines of
/// the material the plane goes through, and on request what is left of the
/// body on the side that is kept.
fn limo_section_geometry(
    limo: &limo_cad_kernel_session::Kernel,
    request: &crate::section_review::SectionReviewRequest,
    retain_unintersected: bool,
) -> Result<crate::section_review::SectionGeometry, OcctError> {
    use crate::section_review::{SectionGeometry, SectionOutcome};
    use limo_cad_kernel::project::cut;
    use limo_cad_kernel::V3;
    let body = limo
        .body(request.body_id.0)
        .ok_or_else(|| OcctError("Invalid body or section plane".to_string()))?;
    let axes = [V3::X, V3::Y, V3::Z];
    let axis = request.plane.axis();
    let origin = axes[axis] * request.offset_mm;
    // The outline of the material on the plane is the same whichever side
    // is kept, so it is always taken from the same cut.
    let result = cut(body, origin, axes[axis], None, request.deflection_mm).map_err(OcctError)?;
    let right = if axis == 0 { V3::Y } else { V3::X };
    let up = if axis == 2 { V3::Y } else { V3::Z };
    let outcome = if !result.outlines.is_empty() {
        SectionOutcome::MaterialSection
    } else if result.touches {
        SectionOutcome::BoundaryContact
    } else {
        SectionOutcome::NoIntersection
    };
    // A plane that only touches shows where it touches.
    let lines = if outcome == SectionOutcome::MaterialSection {
        &result.outlines
    } else {
        &result.contact
    };
    let section = lines
        .iter()
        .map(|line| DrawingPolylineDto {
            points: line.iter().map(|p| [p.dot(right), p.dot(up)]).collect(),
        })
        .collect();
    let wanted = request.include_cutaway
        && (outcome == SectionOutcome::MaterialSection || retain_unintersected);
    // What is cut away lies in front of the plane.
    let kept = if !wanted {
        None
    } else if request.keep_positive {
        cut(body, origin, -axes[axis], None, request.deflection_mm)
            .map_err(OcctError)?
            .kept
    } else {
        result.kept
    };
    let cutaway =
        kept.map(|kept| limo_cad_kernel_session::body_dto(request.body_id.0, &kept, &limo.options));
    Ok(SectionGeometry {
        outcome,
        section,
        cutaway,
    })
}

/// Export meshes straight from the Limo kernel's exact bodies.
fn limo_tessellate_bodies(
    limo: &limo_cad_kernel_session::Kernel,
    request: &MeshExportRequest,
) -> Result<Vec<TriangleMesh>, OcctError> {
    let available = limo.body_ids();
    if available.is_empty() {
        return Err(OcctError(
            "There are no active bodies to export.".to_string(),
        ));
    }
    let selected: Vec<u64> = if request.body_ids.is_empty() {
        available
    } else {
        let mut ids = request.body_ids.iter().map(|id| id.0).collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        for body_id in &ids {
            if !available.contains(body_id) {
                return Err(OcctError(format!("Selected body {body_id} is not active.")));
            }
        }
        ids
    };
    selected
        .into_iter()
        .map(|body_id| {
            let mesh = limo
                .tessellate(
                    body_id,
                    request.linear_deflection,
                    request.angular_deflection,
                )
                .ok_or_else(|| OcctError(format!("Selected body {body_id} is not active.")))?;
            Ok(TriangleMesh {
                body_id: limo_cad_core::BodyId(body_id),
                name: format!("Body{body_id}"),
                positions: mesh
                    .positions
                    .iter()
                    .flat_map(|point| [point.x, point.y, point.z])
                    .collect(),
                indices: mesh.indices,
            })
        })
        .collect()
}

fn validate_projection_basis(direction: [f64; 3], up: [f64; 3]) -> Result<(), OcctError> {
    if direction
        .iter()
        .chain(up.iter())
        .any(|value| !value.is_finite())
    {
        return Err(OcctError(
            "drawing projection basis contains non-finite values".to_string(),
        ));
    }
    let length_sq = |value: [f64; 3]| {
        value
            .iter()
            .map(|component| component * component)
            .sum::<f64>()
    };
    let cross = [
        up[1] * direction[2] - up[2] * direction[1],
        up[2] * direction[0] - up[0] * direction[2],
        up[0] * direction[1] - up[1] * direction[0],
    ];
    if length_sq(direction) < 1.0e-12
        || length_sq(up) < 1.0e-12
        || length_sq(cross) < length_sq(direction) * length_sq(up) * 1.0e-12
    {
        return Err(OcctError(
            "drawing projection direction and up vectors are degenerate".to_string(),
        ));
    }
    Ok(())
}

fn projection_from_ffi(raw: ffi::FfiDrawingProjection) -> Result<DrawingProjectionDto, OcctError> {
    let visible = projection_polylines(&raw.visible_offsets, &raw.visible_points)?;
    let hidden = projection_polylines(&raw.hidden_offsets, &raw.hidden_points)?;
    let section = projection_polylines(&raw.section_offsets, &raw.section_points)?;
    let mut bounds = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for point in visible
        .iter()
        .chain(hidden.iter())
        .chain(section.iter())
        .flat_map(|polyline| polyline.points.iter())
    {
        bounds[0] = bounds[0].min(point[0]);
        bounds[1] = bounds[1].min(point[1]);
        bounds[2] = bounds[2].max(point[0]);
        bounds[3] = bounds[3].max(point[1]);
    }
    if !bounds.iter().all(|value| value.is_finite()) {
        bounds = [0.0; 4];
    }
    Ok(DrawingProjectionDto {
        topology_signatures: Default::default(),
        visible,
        hidden,
        anchors: Vec::new(),
        circles: Vec::new(),
        section,
        bounds,
    })
}

fn projection_polylines(
    offsets: &[u32],
    points: &[f64],
) -> Result<Vec<DrawingPolylineDto>, OcctError> {
    if offsets.is_empty()
        || offsets[0] != 0
        || offsets.last().copied().unwrap_or(0) as usize * 2 != points.len()
    {
        return Err(OcctError(
            "OCCT returned malformed drawing projection buffers".to_string(),
        ));
    }
    let mut result = Vec::with_capacity(offsets.len().saturating_sub(1));
    for window in offsets.windows(2) {
        let begin = window[0] as usize;
        let end = window[1] as usize;
        if end < begin || end * 2 > points.len() || end - begin < 2 {
            return Err(OcctError(
                "OCCT returned a malformed drawing polyline".to_string(),
            ));
        }
        result.push(DrawingPolylineDto {
            points: (begin..end)
                .map(|index| [points[index * 2], points[index * 2 + 1]])
                .collect(),
        });
    }
    Ok(result)
}

struct ProfileBuffers {
    points: Vec<f64>,
    profile_offsets: Vec<u32>,
    region_offsets: Vec<u32>,
    curve_kinds: Vec<u8>,
    curve_profile_offsets: Vec<u32>,
    curve_point_offsets: Vec<u32>,
    curve_points: Vec<f64>,
}

fn profile_buffers(profiles: &[KernelProfileDto]) -> ProfileBuffers {
    let mut buffers = ProfileBuffers {
        points: Vec::new(),
        profile_offsets: Vec::with_capacity(profiles.len() + 1),
        region_offsets: Vec::with_capacity(profiles.len() + 1),
        curve_kinds: Vec::new(),
        curve_profile_offsets: Vec::with_capacity(profiles.len() + 1),
        curve_point_offsets: vec![0],
        curve_points: Vec::new(),
    };
    buffers.profile_offsets.push(0);
    buffers.region_offsets.push(0);
    buffers.curve_profile_offsets.push(0);
    fn append_profile(buffers: &mut ProfileBuffers, profile: &KernelProfileDto) {
        for point in &profile.points {
            buffers.points.extend([point.x, point.y, point.z]);
        }
        buffers
            .profile_offsets
            .push((buffers.points.len() / 3) as u32);

        if profile.curves.is_empty() {
            for (start, end) in profile
                .points
                .iter()
                .zip(profile.points.iter().cycle().skip(1))
                .take(profile.points.len())
            {
                push_curve(buffers, 0, &[*start, *end]);
            }
        } else {
            for curve in &profile.curves {
                match curve {
                    KernelCurveDto::Line { start, end, .. } => {
                        push_curve(buffers, 0, &[*start, *end]);
                    }
                    KernelCurveDto::Arc {
                        start, mid, end, ..
                    } => {
                        push_curve(buffers, 1, &[*start, *mid, *end]);
                    }
                    KernelCurveDto::Circle {
                        center,
                        axis_point,
                        normal,
                        ..
                    } => {
                        push_curve(buffers, 2, &[*center, *axis_point, *normal]);
                    }
                    KernelCurveDto::Polyline { points, .. } => {
                        push_curve(buffers, 3, points);
                    }
                }
            }
        }
        buffers
            .curve_profile_offsets
            .push(buffers.curve_kinds.len() as u32);
    }
    for profile in profiles {
        append_profile(&mut buffers, profile);
        for hole in &profile.holes {
            append_profile(&mut buffers, hole);
        }
        buffers
            .region_offsets
            .push((buffers.profile_offsets.len() - 1) as u32);
    }
    buffers
}

fn push_curve(buffers: &mut ProfileBuffers, kind: u8, points: &[Point3Dto]) {
    buffers.curve_kinds.push(kind);
    for point in points {
        buffers.curve_points.extend([point.x, point.y, point.z]);
    }
    buffers
        .curve_point_offsets
        .push((buffers.curve_points.len() / 3) as u32);
}

struct CurveBuffers {
    kinds: Vec<u8>,
    point_offsets: Vec<u32>,
    points: Vec<f64>,
}

fn curve_buffers(curves: &[KernelCurveDto]) -> CurveBuffers {
    let mut buffers = CurveBuffers {
        kinds: Vec::with_capacity(curves.len()),
        point_offsets: vec![0],
        points: Vec::new(),
    };
    for curve in curves {
        let (kind, points): (u8, Vec<Point3Dto>) = match curve {
            KernelCurveDto::Line { start, end, .. } => (0, vec![*start, *end]),
            KernelCurveDto::Arc {
                start, mid, end, ..
            } => (1, vec![*start, *mid, *end]),
            KernelCurveDto::Circle {
                center,
                axis_point,
                normal,
                ..
            } => (2, vec![*center, *axis_point, *normal]),
            KernelCurveDto::Polyline { points, .. } => (3, points.clone()),
        };
        buffers.kinds.push(kind);
        for point in points {
            buffers.points.extend([point.x, point.y, point.z]);
        }
        buffers
            .point_offsets
            .push((buffers.points.len() / 3) as u32);
    }
    buffers
}

fn empty_ffi_job(feature_id: u64, kind: u8) -> ffi::FfiJob {
    ffi::FfiJob {
        feature_id,
        kind,
        operation: 0,
        require_single_solid: false,
        points: Vec::new(),
        profile_offsets: vec![0],
        source_body_id: 0,
        source_face_index: u32::MAX,
        source_face_signature: Vec::new(),
        region_offsets: vec![0],
        curve_kinds: Vec::new(),
        curve_profile_offsets: vec![0],
        curve_point_offsets: vec![0],
        curve_points: Vec::new(),
        normal_x: 0.0,
        normal_y: 0.0,
        normal_z: 0.0,
        start_offset: 0.0,
        end_offset: 0.0,
        taper_angle_deg: 0.0,
        axis_origin_x: 0.0,
        axis_origin_y: 0.0,
        axis_origin_z: 0.0,
        axis_direction_x: 0.0,
        axis_direction_y: 0.0,
        axis_direction_z: 0.0,
        angle_rad: 0.0,
        path_curve_kinds: Vec::new(),
        path_curve_point_offsets: vec![0],
        path_curve_points: Vec::new(),
        guide_curve_kinds: Vec::new(),
        guide_curve_point_offsets: vec![0],
        guide_curve_points: Vec::new(),
        orientation: 0,
        transition: 0,
        continuity: 1,
        force_c1: false,
        ruled: false,
        edge_indices: Vec::new(),
        face_indices: Vec::new(),
        transform_kinds: Vec::new(),
        transform_values: Vec::new(),
        radius: 0.0,
        chamfer_angle_deg: 0.0,
        has_chamfer_angle: false,
        diameter: 0.0,
        secondary_diameter: 0.0,
        secondary_depth: 0.0,
        hole_angle_deg: 0.0,
        hole_style: 0,
        drill_point_angle_deg: 0.0,
        hole_bottom_style: 0,
        thread_mode: 0,
        thread_form: 0,
        thread_corner_radius: 0.0,
        thread_axial_clearance: 0.0,
        thread_nominal_diameter: 0.0,
        thread_major_diameter: 0.0,
        thread_pitch_diameter: 0.0,
        thread_minor_diameter: 0.0,
        thread_pitch: 0.0,
        thread_depth: 0.0,
        thread_left_hand: false,
        through_all: false,
        inward: false,
        keep_tools: false,
        step_data: Vec::new(),
        target_body_ids: Vec::new(),
        result_body_ids: Vec::new(),
    }
}

fn set_profiles(job: &mut ffi::FfiJob, buffers: ProfileBuffers) {
    job.points = buffers.points;
    job.profile_offsets = buffers.profile_offsets;
    job.region_offsets = buffers.region_offsets;
    job.curve_kinds = buffers.curve_kinds;
    job.curve_profile_offsets = buffers.curve_profile_offsets;
    job.curve_point_offsets = buffers.curve_point_offsets;
    job.curve_points = buffers.curve_points;
}

fn set_path(job: &mut ffi::FfiJob, curves: &[KernelCurveDto]) {
    let buffers = curve_buffers(curves);
    job.path_curve_kinds = buffers.kinds;
    job.path_curve_point_offsets = buffers.point_offsets;
    job.path_curve_points = buffers.points;
}

fn set_guide(job: &mut ffi::FfiJob, curves: &[KernelCurveDto]) {
    let buffers = curve_buffers(curves);
    job.guide_curve_kinds = buffers.kinds;
    job.guide_curve_point_offsets = buffers.point_offsets;
    job.guide_curve_points = buffers.points;
}

fn to_ffi_job(job: &KernelJobDto) -> Result<ffi::FfiJob, OcctError> {
    Ok(match job {
        KernelJobDto::Extrude(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 0);
            job.operation = operation_code(source.operation);
            job.require_single_solid = source.require_single_solid;
            set_profiles(&mut job, profile_buffers(&source.profiles));
            if let Some(face) = &source.source_face {
                job.source_body_id = face.body_id.0;
                job.source_face_index =
                    topology_indices(std::slice::from_ref(&face.face_key), "face")?[0];
                job.source_face_signature = vec![
                    face.signature.centroid.x,
                    face.signature.centroid.y,
                    face.signature.centroid.z,
                    face.signature.normal.x,
                    face.signature.normal.y,
                    face.signature.normal.z,
                    face.signature.area,
                    face.signature.perimeter,
                    f64::from(face.signature.wire_count),
                    f64::from(face.signature.edge_count),
                ];
            }
            job.normal_x = source.normal.x;
            job.normal_y = source.normal.y;
            job.normal_z = source.normal.z;
            job.start_offset = source.start_offset;
            job.end_offset = source.end_offset;
            job.taper_angle_deg = source.taper_angle_deg;
            job.target_body_ids = source.target_body_ids.iter().map(|id| id.0).collect();
            job.result_body_ids = source.result_body_ids.iter().map(|id| id.0).collect();
            job
        }
        KernelJobDto::Revolve(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 1);
            job.operation = operation_code(source.operation);
            job.require_single_solid = source.require_single_solid;
            set_profiles(&mut job, profile_buffers(&source.profiles));
            job.axis_origin_x = source.axis_origin.x;
            job.axis_origin_y = source.axis_origin.y;
            job.axis_origin_z = source.axis_origin.z;
            job.axis_direction_x = source.axis_direction.x;
            job.axis_direction_y = source.axis_direction.y;
            job.axis_direction_z = source.axis_direction.z;
            job.angle_rad = source.angle_rad;
            job.target_body_ids = source.target_body_ids.iter().map(|id| id.0).collect();
            job.result_body_ids = source.result_body_ids.iter().map(|id| id.0).collect();
            job
        }
        KernelJobDto::Sweep(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 2);
            job.operation = operation_code(source.operation);
            set_profiles(
                &mut job,
                profile_buffers(std::slice::from_ref(&source.profile)),
            );
            set_path(&mut job, &source.path);
            set_guide(&mut job, &source.guide_rail);
            job.orientation = match source.orientation {
                SweepOrientation::CorrectedFrenet => 0,
                SweepOrientation::Frenet => 1,
                SweepOrientation::Fixed => 2,
            };
            job.transition = match source.transition {
                SweepTransition::Transformed => 0,
                SweepTransition::RightCorner => 1,
                SweepTransition::RoundCorner => 2,
            };
            job.force_c1 = source.force_c1;
            job.target_body_ids = source.target_body_ids.iter().map(|id| id.0).collect();
            job.result_body_ids = source.result_body_ids.iter().map(|id| id.0).collect();
            job
        }
        KernelJobDto::Loft(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 3);
            job.operation = operation_code(source.operation);
            set_profiles(&mut job, profile_buffers(&source.sections));
            set_path(&mut job, &source.centerline);
            set_guide(&mut job, &source.guide_rail);
            job.ruled = source.ruled;
            job.continuity = match source.continuity {
                LoftContinuity::G0 => 0,
                LoftContinuity::G1 => 1,
                LoftContinuity::G2 => 2,
            };
            job.target_body_ids = source.target_body_ids.iter().map(|id| id.0).collect();
            job.result_body_ids = source.result_body_ids.iter().map(|id| id.0).collect();
            job
        }
        KernelJobDto::Rib(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 4);
            job.operation = operation_code(source.operation);
            set_profiles(&mut job, profile_buffers(&source.profiles));
            job.normal_x = source.normal.x;
            job.normal_y = source.normal.y;
            job.normal_z = source.normal.z;
            job.start_offset = source.start_offset;
            job.end_offset = source.end_offset;
            job.target_body_ids = source.target_body_ids.iter().map(|id| id.0).collect();
            job.result_body_ids = source.result_body_ids.iter().map(|id| id.0).collect();
            job
        }
        KernelJobDto::Fillet(source) => refinement_ffi_job(
            source.feature_id.0,
            5,
            source.target_body_id.0,
            topology_indices(&source.edge_keys, "edge")?,
            source.radius,
        ),
        KernelJobDto::Chamfer(source) => {
            let mut job = refinement_ffi_job(
                source.feature_id.0,
                6,
                source.target_body_id.0,
                topology_indices(&source.edge_keys, "edge")?,
                source.distance,
            );
            job.chamfer_angle_deg = source.angle_deg.unwrap_or(0.0);
            job.has_chamfer_angle = source.angle_deg.is_some();
            job
        }
        KernelJobDto::Hole(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 7);
            job.operation = 2;
            job.end_offset = match source.extent {
                HoleExtent::Distance { depth } => depth,
                HoleExtent::ThroughAll => 1_000_000.0,
            };
            job.axis_origin_x = source.center.x;
            job.axis_origin_y = source.center.y;
            job.axis_origin_z = source.center.z;
            job.axis_direction_x = source.direction.x;
            job.axis_direction_y = source.direction.y;
            job.axis_direction_z = source.direction.z;
            job.diameter = source.diameter;
            match source.style {
                HoleStyle::Simple => {}
                HoleStyle::Counterbore => {
                    job.hole_style = 1;
                    job.secondary_diameter = source.counterbore_diameter;
                    job.secondary_depth = source.counterbore_depth;
                }
                HoleStyle::Countersink => {
                    job.hole_style = 2;
                    job.secondary_diameter = source.countersink_diameter;
                    job.hole_angle_deg = source.countersink_angle_deg;
                }
            }
            job.hole_bottom_style = match source.bottom_style {
                HoleBottomStyle::Flat => 0,
                HoleBottomStyle::DrillPoint => 1,
            };
            job.drill_point_angle_deg = source.drill_point_angle_deg;
            if let Some(thread) = &source.thread {
                job.thread_mode = match thread.representation {
                    HoleThreadRepresentation::Simplified => 1,
                    HoleThreadRepresentation::Modeled => 2,
                };
                job.thread_nominal_diameter = thread.nominal_diameter;
                if let Some([major, pitch, minor]) =
                    rounded_thread_diameters(thread, ThreadFit::Internal).map_err(OcctError)?
                {
                    let profile = thread.rounded_profile.as_ref().unwrap();
                    job.thread_form = 1;
                    job.thread_corner_radius = profile.corner_radius;
                    job.thread_axial_clearance = profile.axial_clearance;
                    job.thread_major_diameter = major;
                    job.thread_pitch_diameter = pitch;
                    job.thread_minor_diameter = minor;
                    if source.diameter > minor + 1e-9 {
                        return Err(OcctError(
                            "predrill exceeds rounded thread minor diameter".into(),
                        ));
                    }
                } else if let Some(limits) =
                    iso_metric_thread_envelope(thread, ThreadFit::Internal).map_err(OcctError)?
                {
                    job.thread_major_diameter = limits.modeled_major;
                    job.thread_pitch_diameter = limits.modeled_pitch;
                    job.thread_minor_diameter = limits.modeled_minor;
                } else {
                    job.thread_major_diameter = thread.nominal_diameter;
                    job.thread_pitch_diameter =
                        thread.nominal_diameter - 0.649_519_052_838_329 * thread.pitch;
                    job.thread_minor_diameter = source.diameter;
                }
                job.thread_pitch = thread.pitch;
                job.thread_depth = thread.depth.unwrap_or(0.0);
                job.thread_left_hand = thread.hand == HoleThreadHand::Left;
            }
            job.through_all = matches!(source.extent, HoleExtent::ThroughAll);
            job.target_body_ids = vec![source.target_body_id.0];
            job.result_body_ids = vec![source.target_body_id.0];
            job
        }
        KernelJobDto::ExternalThread(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 13);
            job.operation = 2;
            job.face_indices = topology_indices(std::slice::from_ref(&source.face_key), "face")?;
            job.axis_origin_x = source.cylinder.origin.x;
            job.axis_origin_y = source.cylinder.origin.y;
            job.axis_origin_z = source.cylinder.origin.z;
            job.axis_direction_x = source.cylinder.axis.x;
            job.axis_direction_y = source.cylinder.axis.y;
            job.axis_direction_z = source.cylinder.axis.z;
            job.diameter = source.cylinder.radius * 2.0;
            job.thread_mode = match source.thread.representation {
                HoleThreadRepresentation::Simplified => 1,
                HoleThreadRepresentation::Modeled => 2,
            };
            job.thread_nominal_diameter = source.thread.nominal_diameter;
            if let Some([major, pitch, minor]) =
                rounded_thread_diameters(&source.thread, ThreadFit::External).map_err(OcctError)?
            {
                let profile = source.thread.rounded_profile.as_ref().unwrap();
                job.thread_form = 1;
                job.thread_corner_radius = profile.corner_radius;
                job.thread_major_diameter = major;
                job.thread_pitch_diameter = pitch;
                job.thread_minor_diameter = minor;
            } else if let Some(limits) =
                iso_metric_thread_envelope(&source.thread, ThreadFit::External)
                    .map_err(OcctError)?
            {
                job.thread_major_diameter = limits.modeled_major;
                job.thread_pitch_diameter = limits.modeled_pitch;
                job.thread_minor_diameter = limits.modeled_minor;
            } else {
                job.thread_major_diameter = source.thread.nominal_diameter;
                job.thread_pitch_diameter =
                    source.thread.nominal_diameter - 0.649_519_052_838_329 * source.thread.pitch;
                job.thread_minor_diameter =
                    source.thread.nominal_diameter - 1.226_869_322_027_954 * source.thread.pitch;
            }
            job.thread_pitch = source.thread.pitch;
            job.thread_depth = source.thread.depth.unwrap_or(0.0);
            job.thread_left_hand = source.thread.hand == HoleThreadHand::Left;
            job.through_all = source.thread.depth.is_none();
            job.inward = source.flip;
            job.target_body_ids = vec![source.target_body_id.0];
            job.result_body_ids = vec![source.target_body_id.0];
            job
        }
        KernelJobDto::Shell(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 8);
            job.target_body_ids = vec![source.target_body_id.0];
            job.result_body_ids = vec![source.target_body_id.0];
            job.face_indices = topology_indices(&source.face_keys, "face")?;
            job.radius = source.thickness;
            job.inward = source.inward;
            job
        }
        KernelJobDto::Transform(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 9);
            job.target_body_ids = source.source_body_ids.iter().map(|id| id.0).collect();
            job.result_body_ids = source.result_body_ids.iter().map(|id| id.0).collect();
            for transform in &source.transforms {
                match transform {
                    KernelTransformDto::Mirror { origin, normal } => {
                        job.transform_kinds.push(0);
                        job.transform_values.extend([
                            origin.x, origin.y, origin.z, normal.x, normal.y, normal.z, 0.0, 0.0,
                            0.0, 0.0,
                        ]);
                    }
                    KernelTransformDto::Translate { vector } => {
                        job.transform_kinds.push(1);
                        job.transform_values.extend([
                            vector.x, vector.y, vector.z, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                        ]);
                    }
                    KernelTransformDto::Rotate {
                        origin,
                        axis,
                        angle_rad,
                    } => {
                        job.transform_kinds.push(2);
                        job.transform_values.extend([
                            origin.x, origin.y, origin.z, axis.x, axis.y, axis.z, *angle_rad, 0.0,
                            0.0, 0.0,
                        ]);
                    }
                    KernelTransformDto::Rigid {
                        translation,
                        rotation,
                        pivot,
                    } => {
                        job.transform_kinds.push(3);
                        job.transform_values.extend([
                            translation.x,
                            translation.y,
                            translation.z,
                            rotation[0],
                            rotation[1],
                            rotation[2],
                            rotation[3],
                            pivot.x,
                            pivot.y,
                            pivot.z,
                        ]);
                    }
                }
            }
            job
        }
        KernelJobDto::Combine(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 10);
            job.operation = combine_operation_code(source.operation);
            job.target_body_ids = std::iter::once(source.target_body_id.0)
                .chain(source.tool_body_ids.iter().map(|id| id.0))
                .collect();
            job.result_body_ids = vec![source.target_body_id.0];
            job.keep_tools = source.keep_tools;
            job
        }
        KernelJobDto::SplitBody(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 11);
            job.target_body_ids = vec![source.target_body_id.0];
            job.result_body_ids = vec![source.target_body_id.0, source.new_body_id.0];
            job.axis_origin_x = source.plane_origin.x;
            job.axis_origin_y = source.plane_origin.y;
            job.axis_origin_z = source.plane_origin.z;
            job.axis_direction_x = source.plane_normal.x;
            job.axis_direction_y = source.plane_normal.y;
            job.axis_direction_z = source.plane_normal.z;
            job
        }
        KernelJobDto::ImportStep(source) => {
            let mut job = empty_ffi_job(source.feature_id.0, 12);
            job.step_data = decode_base64(&source.data_base64)?;
            job.result_body_ids = vec![source.result_body_id.0];
            job
        }
    })
}

fn decode_base64(value: &str) -> Result<Vec<u8>, OcctError> {
    fn digit(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }

    let bytes = value.as_bytes();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return Err(OcctError(
            "STEP import contains invalid base64 data".to_string(),
        ));
    }
    let mut output = Vec::with_capacity(bytes.len() / 4 * 3);
    for (chunk_index, chunk) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let last = chunk_index + 1 == bytes.len() / 4;
        let padding = usize::from(chunk[3] == b'=') + usize::from(chunk[2] == b'=');
        if padding > 0 && !last || chunk[2] == b'=' && chunk[3] != b'=' {
            return Err(OcctError(
                "STEP import contains invalid base64 padding".to_string(),
            ));
        }
        let a = digit(chunk[0]);
        let b = digit(chunk[1]);
        let c = if chunk[2] == b'=' {
            Some(0)
        } else {
            digit(chunk[2])
        };
        let d = if chunk[3] == b'=' {
            Some(0)
        } else {
            digit(chunk[3])
        };
        let [Some(a), Some(b), Some(c), Some(d)] = [a, b, c, d] else {
            return Err(OcctError(
                "STEP import contains invalid base64 data".to_string(),
            ));
        };
        let bits = (u32::from(a) << 18) | (u32::from(b) << 12) | (u32::from(c) << 6) | u32::from(d);
        output.push((bits >> 16) as u8);
        if padding < 2 {
            output.push((bits >> 8) as u8);
        }
        if padding == 0 {
            output.push(bits as u8);
        }
    }
    Ok(output)
}

// Resolve the entire selector set before entering C++. Dropping one malformed
// key could otherwise refine a subset of the requested selection.
/// How near a point of a mark has to be to an edge to be a point of it.
const MARK_REACH: f64 = 1.0e-4;

/// Whether `done` is what `asked` starts with, as work for the reference
/// kernel: see [`KernelJobDto::same_work`]. It follows any key with a colon
/// in it by itself, and reads the mark of any other.
fn same_prefix(done: &[KernelJobDto], asked: &[KernelJobDto]) -> bool {
    done.iter()
        .zip(asked)
        .all(|(a, b)| a.same_work(b, |key| key.contains(':')))
}

/// A job as this kernel can follow it, and what to tell the host of the
/// edges or faces it was given.
type ByCount<'j> = Result<
    (
        std::borrow::Cow<'j, KernelJobDto>,
        Option<limo_cad_solid::FeatureKeysDto>,
    ),
    OcctError,
>;

/// See [`finish_by_count`] for the jobs that are given edges and
/// [`faces_by_count`] for those that are given faces. Any other job is
/// followed as it is.
fn by_count<'j>(kernel: &ffi::Kernel, job: &'j KernelJobDto) -> ByCount<'j> {
    match job {
        KernelJobDto::Fillet(_) | KernelJobDto::Chamfer(_) => finish_by_count(kernel, job),
        KernelJobDto::Shell(_) | KernelJobDto::ExternalThread(_) => faces_by_count(kernel, job),
        _ => Ok((std::borrow::Cow::Borrowed(job), None)),
    }
}

/// A shell or an external thread as this kernel can follow it, and what to
/// tell the host of its faces.
///
/// This kernel knows a face by its place in the list of its body's faces.
/// A key the Limo kernel wrote is a name instead, which says nothing here:
/// the face is then whatever the points of its mark lie on, and the job
/// goes on under the counts of what was found. That may be more than one
/// face, where this kernel cuts in two what the other keeps whole.
fn faces_by_count<'j>(kernel: &ffi::Kernel, job: &'j KernelJobDto) -> ByCount<'j> {
    use limo_cad_solid::{FaceMarkDto, FeatureKeysDto, Point3Dto};
    use std::borrow::Cow;
    let (body, keys, marks): (_, &[String], &[FaceMarkDto]) = match job {
        KernelJobDto::Shell(j) => (j.target_body_id, &j.face_keys, &j.face_marks),
        KernelJobDto::ExternalThread(j) => (
            j.target_body_id,
            std::slice::from_ref(&j.face_key),
            j.face_mark.as_slice(),
        ),
        _ => return Ok((Cow::Borrowed(job), None)),
    };
    let mut counted: Vec<String> = Vec::with_capacity(keys.len());
    let mut foreign = false;
    for (at, key) in keys.iter().enumerate() {
        // Anything with a colon in it is this kernel's own to judge, a
        // malformed key of its own included.
        if key.contains(':') {
            counted.push(key.clone());
            continue;
        }
        foreign = true;
        let mark = marks
            .get(at)
            .filter(|mark| marks.len() == keys.len() && !mark.points.is_empty())
            .ok_or_else(|| {
                OcctError(format!(
                    "Face reference '{key}' was written by the other kernel and carries no mark to find it by; reselect the face on the feature input body"
                ))
            })?;
        let points: Vec<f64> = mark.points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
        let through = kernel
            .faces_through(body.0, &points, MARK_REACH)
            .map_err(|error| OcctError(error.to_string()))?;
        let mut rest = through.as_slice();
        while let Some((&many, tail)) = rest.split_first() {
            let many = many as usize;
            if many == 0 || tail.len() < many {
                return Err(OcctError(
                    "referenced face no longer exists where it was marked; reselect the face on the feature input body"
                        .into(),
                ));
            }
            for index in &tail[..many] {
                let key = format!("face:{index}");
                if !counted.contains(&key) {
                    counted.push(key);
                }
            }
            rest = &tail[many..];
        }
    }
    // One cylinder, one face. Where the other kernel had one face and
    // this one has several, which of them the thread was meant for is
    // not something to guess.
    if foreign && matches!(job, KernelJobDto::ExternalThread(_)) && counted.len() != 1 {
        return Err(OcctError(
            "the cylinder of this External Thread is more than one face on this kernel; reselect the face on the feature input body"
                .into(),
        ));
    }
    // Where each of them is now, for the way back. A face that is not
    // there any more is for the job itself to say.
    let report = topology_indices(&counted, "face")
        .ok()
        .and_then(|indices| kernel.face_marks(body.0, &indices).ok())
        .filter(|flat| !counted.is_empty() && flat.len() == 15 * counted.len())
        .map(|flat| FeatureKeysDto {
            face_keys: counted.clone(),
            face_marks: flat
                .chunks(15)
                .map(|face| FaceMarkDto {
                    points: face
                        .chunks(3)
                        .map(|p| Point3Dto {
                            x: p[0],
                            y: p[1],
                            z: p[2],
                        })
                        .collect(),
                })
                .collect(),
            ..FeatureKeysDto::of(job.feature_id())
        });
    if !foreign {
        return Ok((Cow::Borrowed(job), report));
    }
    let mut found = job.clone();
    match &mut found {
        KernelJobDto::Shell(j) => j.face_keys = counted,
        KernelJobDto::ExternalThread(j) => {
            j.face_key = counted.into_iter().next().unwrap_or_default();
        }
        _ => unreachable!(),
    }
    Ok((Cow::Owned(found), report))
}

/// A fillet or chamfer as this kernel can follow it, and what to tell the
/// host of its edges.
///
/// This kernel knows an edge by its place in the list of its body's edges.
/// A key the Limo kernel wrote is a name instead, which says nothing here:
/// the edge is then whatever passes through the points of its mark, and
/// the job goes on under the counts of what was found. That may be more
/// than one edge, where this kernel cuts in two what the other keeps
/// whole.
fn finish_by_count<'j>(kernel: &ffi::Kernel, job: &'j KernelJobDto) -> ByCount<'j> {
    use limo_cad_solid::{is_counted_edge_key, EdgeMarkDto, FeatureKeysDto, Point3Dto};
    use std::borrow::Cow;
    let (body, keys, marks) = match job {
        KernelJobDto::Fillet(j) => (j.target_body_id, &j.edge_keys, &j.edge_marks),
        KernelJobDto::Chamfer(j) => (j.target_body_id, &j.edge_keys, &j.edge_marks),
        _ => return Ok((Cow::Borrowed(job), None)),
    };
    let mut counted: Vec<String> = Vec::with_capacity(keys.len());
    let mut foreign = false;
    for (at, key) in keys.iter().enumerate() {
        // Anything with a colon in it is this kernel's own to judge, a
        // malformed key of its own included.
        if is_counted_edge_key(key) || key.contains(':') {
            counted.push(key.clone());
            continue;
        }
        foreign = true;
        let mark = marks
            .get(at)
            .filter(|mark| marks.len() == keys.len() && !mark.points.is_empty())
            .ok_or_else(|| {
                OcctError(format!(
                    "Edge reference '{key}' was written by the other kernel and carries no mark to find it by; reselect the edge on the feature input body"
                ))
            })?;
        let points: Vec<f64> = mark.points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
        let through = kernel
            .edges_through(body.0, &points, MARK_REACH)
            .map_err(|error| OcctError(error.to_string()))?;
        let mut rest = through.as_slice();
        while let Some((&many, tail)) = rest.split_first() {
            let many = many as usize;
            if many == 0 || tail.len() < many {
                return Err(OcctError(
                    "referenced edge no longer exists where it was marked; reselect the edge on the feature input body"
                        .into(),
                ));
            }
            for index in &tail[..many] {
                let key = format!("edge:{index}");
                if !counted.contains(&key) {
                    counted.push(key);
                }
            }
            rest = &tail[many..];
        }
    }
    // Where each of them is now, for the way back. An edge that is not
    // there any more is for the job itself to say.
    let report = topology_indices(&counted, "edge")
        .ok()
        .and_then(|indices| kernel.edge_marks(body.0, &indices).ok())
        .filter(|flat| flat.len() == 15 * counted.len())
        .map(|flat| FeatureKeysDto {
            edge_keys: counted.clone(),
            edge_marks: flat
                .chunks(15)
                .map(|edge| EdgeMarkDto {
                    points: edge
                        .chunks(3)
                        .map(|p| Point3Dto {
                            x: p[0],
                            y: p[1],
                            z: p[2],
                        })
                        .collect(),
                })
                .collect(),
            ..FeatureKeysDto::of(job.feature_id())
        });
    if !foreign {
        return Ok((Cow::Borrowed(job), report));
    }
    let mut found = job.clone();
    match &mut found {
        KernelJobDto::Fillet(j) => j.edge_keys = counted,
        KernelJobDto::Chamfer(j) => j.edge_keys = counted,
        _ => unreachable!(),
    }
    Ok((Cow::Owned(found), report))
}

/// A project saved before there were marks names the edges of its fillets
/// and chamfers, and the faces of its shells and external threads, by Open
/// CASCADE's count and by nothing else. A count means nothing to the Limo
/// kernel, which refuses it rather than round whatever edge, or open
/// whatever face, stands at that count in its own list.
///
/// Open CASCADE is at hand, though, and it can read its own counts. For a
/// plan with such a job it replays the history once and says where each of
/// those edges and faces is; the plan comes back with that written in as
/// the marks, and the Limo kernel finds them there. It then reports its own
/// names for them and the host keeps those, so the reference is asked when
/// such a project is first opened on the Limo kernel, and not again once
/// the project has been saved from there.
///
/// `None` when no job needs it, and when the reference cannot replay the
/// plan at all. A feature the reference could not reach stays unmarked,
/// and is refused.
fn marked_by_the_reference(plan: &RecomputePlanDto) -> Option<RecomputePlanDto> {
    use limo_cad_solid::{is_counted_edge_key, is_counted_face_key, EdgeMarkDto, FaceMarkDto};
    fn edges_ask(keys: &[String], marks: &[EdgeMarkDto]) -> bool {
        keys.iter().enumerate().any(|(at, key)| {
            is_counted_edge_key(key) && !(marks.len() == keys.len() && !marks[at].points.is_empty())
        })
    }
    fn faces_ask(keys: &[String], marks: &[FaceMarkDto]) -> bool {
        keys.iter().enumerate().any(|(at, key)| {
            is_counted_face_key(key) && !(marks.len() == keys.len() && !marks[at].points.is_empty())
        })
    }
    fn asks(job: &KernelJobDto) -> bool {
        match job {
            KernelJobDto::Fillet(j) => edges_ask(&j.edge_keys, &j.edge_marks),
            KernelJobDto::Chamfer(j) => edges_ask(&j.edge_keys, &j.edge_marks),
            KernelJobDto::Shell(j) => faces_ask(&j.face_keys, &j.face_marks),
            KernelJobDto::ExternalThread(j) => {
                faces_ask(std::slice::from_ref(&j.face_key), j.face_mark.as_slice())
            }
            _ => false,
        }
    }
    // The reference need not go on past the last job that asks.
    let last = plan.jobs.iter().rposition(asks)?;
    let mut so_far = plan.clone();
    so_far.jobs.truncate(last + 1);
    let mut reference = OcctKernel::new_on(false).ok()?;
    reference.recompute_untimed(&so_far, &[]).ok()?;
    let found = reference.feature_keys();
    let mut marked = plan.clone();
    for job in marked.jobs.iter_mut().filter(|job| asks(job)) {
        let feature = job.feature_id();
        let Some(report) = found.iter().find(|report| report.feature_id == feature) else {
            continue;
        };
        // Only what the reference found under the very keys the job has.
        let edges = |keys: &[String]| {
            (report.edge_keys == keys && report.edge_marks.len() == keys.len())
                .then(|| report.edge_marks.clone())
        };
        let faces = |keys: &[String]| {
            (report.face_keys == keys && report.face_marks.len() == keys.len())
                .then(|| report.face_marks.clone())
        };
        match job {
            KernelJobDto::Fillet(j) => {
                if let Some(marks) = edges(&j.edge_keys) {
                    j.edge_marks = marks;
                }
            }
            KernelJobDto::Chamfer(j) => {
                if let Some(marks) = edges(&j.edge_keys) {
                    j.edge_marks = marks;
                }
            }
            KernelJobDto::Shell(j) => {
                if let Some(marks) = faces(&j.face_keys) {
                    j.face_marks = marks;
                }
            }
            KernelJobDto::ExternalThread(j) => {
                if let Some(marks) = faces(std::slice::from_ref(&j.face_key)) {
                    j.face_mark = marks.into_iter().next();
                }
            }
            _ => {}
        }
    }
    Some(marked)
}

fn topology_indices(keys: &[String], kind: &str) -> Result<Vec<u32>, OcctError> {
    let prefix = format!("{kind}:");
    keys.iter()
        .map(|key| {
            key.strip_prefix(&prefix)
                .filter(|value| !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|value| value.parse::<u32>().ok())
                .ok_or_else(|| {
                    OcctError(format!(
                        "Invalid {kind} topology reference '{key}'; reselect the {kind} on the feature input body"
                    ))
                })
        })
        .collect()
}

fn refinement_ffi_job(
    feature_id: u64,
    kind: u8,
    body_id: u64,
    edge_indices: Vec<u32>,
    radius: f64,
) -> ffi::FfiJob {
    let mut job = empty_ffi_job(feature_id, kind);
    job.edge_indices = edge_indices;
    job.radius = radius;
    job.target_body_ids = vec![body_id];
    job.result_body_ids = vec![body_id];
    job
}

fn operation_code(operation: ExtrudeOperation) -> u8 {
    match operation {
        ExtrudeOperation::NewBody => 0,
        ExtrudeOperation::Join => 1,
        ExtrudeOperation::Cut => 2,
        ExtrudeOperation::Intersect => 3,
    }
}

fn combine_operation_code(operation: CombineOperation) -> u8 {
    match operation {
        CombineOperation::Join => 1,
        CombineOperation::Cut => 2,
        CombineOperation::Intersect => 3,
    }
}

fn from_ffi_mesh(raw: ffi::FfiMesh) -> Result<KernelBodyDto, OcctError> {
    if raw.display_warning_face_indices.len() != raw.display_warning_messages.len()
        || raw.display_warning_face_indices.iter().any(|index| {
            *index as usize >= raw.face_first_indices.len()
                || raw.face_index_counts.get(*index as usize) != Some(&0)
        })
    {
        return Err(OcctError(
            "OCCT bridge returned malformed display warnings".into(),
        ));
    }
    let display_warnings = raw
        .display_warning_face_indices
        .iter()
        .zip(&raw.display_warning_messages)
        .map(|(index, message)| limo_cad_solid::DisplayMeshWarningDto {
            face_key: format!("face:{index}"),
            message: message.chars().take(1024).collect(),
        })
        .collect();
    if raw.face_first_indices.len() != raw.face_index_counts.len()
        || raw.face_plane_data.len() != raw.face_first_indices.len() * 13
        || raw.face_signature_data.len() != raw.face_first_indices.len() * 8
        || raw.face_cylinder_data.len() != raw.face_first_indices.len() * 11
        || raw.face_cone_data.len() != raw.face_first_indices.len() * 5
        || raw.face_edge_linear_seams.len() != raw.face_edge_indices.len()
        || raw.face_edge_linear_seams.iter().any(|flag| *flag > 1)
        || raw.face_edge_planar_inner_rings.len() != raw.face_edge_indices.len()
        || raw
            .face_edge_planar_inner_rings
            .iter()
            .any(|flag| *flag > 1)
        || raw.face_outer_shell.len() != raw.face_first_indices.len()
        || raw.face_outer_shell.iter().any(|flag| *flag > 2)
        || raw.face_edge_offsets.len() != raw.face_first_indices.len() + 1
        || raw.face_edge_offsets.first() != Some(&0)
        || raw.face_edge_offsets.windows(2).any(|w| w[0] > w[1])
        || raw.face_edge_offsets.last().copied().unwrap_or(0) as usize
            != raw.face_edge_indices.len()
        || raw
            .face_edge_indices
            .iter()
            .any(|i| *i as usize + 1 >= raw.edge_point_offsets.len())
    {
        return Err(OcctError(
            "OCCT bridge returned malformed face metadata".to_string(),
        ));
    }
    let faces = raw
        .face_first_indices
        .iter()
        .zip(&raw.face_index_counts)
        .enumerate()
        .map(|(index, (first_index, index_count))| {
            let data = &raw.face_plane_data[index * 13..(index + 1) * 13];
            let signature = &raw.face_signature_data[index * 8..(index + 1) * 8];
            let cylinder = &raw.face_cylinder_data[index * 11..(index + 1) * 11];
            let cone = &raw.face_cone_data[index * 5..(index + 1) * 5];
            let point = |offset: usize| [data[offset], data[offset + 1], data[offset + 2]];
            let signature_point = |offset: usize| Point3Dto {
                x: signature[offset],
                y: signature[offset + 1],
                z: signature[offset + 2],
            };
            let plane = (data[0] != 0.0).then(|| limo_cad_core::PlaneBasis {
                origin: point(1),
                u: point(4),
                v: point(7),
                normal: point(10),
            });
            KernelFaceDto {
                outer_shell: match raw.face_outer_shell[index] {
                    1 => Some(true),
                    2 => Some(false),
                    _ => None,
                },
                linear_seam_edge_keys: (raw.face_edge_offsets[index] as usize
                    ..raw.face_edge_offsets[index + 1] as usize)
                    .filter(|slot| raw.face_edge_linear_seams[*slot] == 1)
                    .map(|slot| format!("edge:{}", raw.face_edge_indices[slot]))
                    .collect(),
                planar_inner_ring_edge_keys: (raw.face_edge_offsets[index] as usize
                    ..raw.face_edge_offsets[index + 1] as usize)
                    .filter(|slot| raw.face_edge_planar_inner_rings[*slot] == 1)
                    .map(|slot| format!("edge:{}", raw.face_edge_indices[slot]))
                    .collect(),
                key: format!("face:{index}"),
                first_index: *first_index,
                index_count: *index_count,
                plane,
                edge_keys: raw.face_edge_indices[raw.face_edge_offsets[index] as usize
                    ..raw.face_edge_offsets[index + 1] as usize]
                    .iter()
                    .map(|index| format!("edge:{index}"))
                    .collect(),
                cone: (cone[0] != 0.0).then(|| limo_cad_solid::ConicalSurfaceDto {
                    axis: Point3Dto {
                        x: cone[1],
                        y: cone[2],
                        z: cone[3],
                    },
                    semi_angle: cone[4],
                }),
                signature: (signature[0] != 0.0).then(|| limo_cad_solid::PlanarFaceSignatureDto {
                    centroid: signature_point(1),
                    normal: Point3Dto::from(plane.expect("signature requires plane").normal),
                    area: signature[4],
                    perimeter: signature[5],
                    wire_count: signature[6].round().max(0.0) as u32,
                    edge_count: signature[7].round().max(0.0) as u32,
                }),
                cylinder: (cylinder[0] != 0.0).then(|| limo_cad_solid::CylindricalSurfaceDto {
                    origin: Point3Dto {
                        x: cylinder[1],
                        y: cylinder[2],
                        z: cylinder[3],
                    },
                    axis: Point3Dto {
                        x: cylinder[4],
                        y: cylinder[5],
                        z: cylinder[6],
                    },
                    reference: Point3Dto {
                        x: cylinder[7],
                        y: cylinder[8],
                        z: cylinder[9],
                    },
                    radius: cylinder[10],
                }),
            }
        })
        .collect();

    if raw.edge_point_offsets.is_empty()
        || raw.edge_point_offsets[0] != 0
        || raw
            .edge_point_offsets
            .last()
            .is_none_or(|offset| *offset as usize * 3 != raw.edge_points.len())
        || raw.edge_refinable.len() + 1 != raw.edge_point_offsets.len()
        || raw.edge_circle_data.len() != raw.edge_refinable.len() * 12
    {
        return Err(OcctError(
            "OCCT bridge returned malformed edge metadata".to_string(),
        ));
    }
    let edges = raw
        .edge_point_offsets
        .windows(2)
        .enumerate()
        .map(|(index, offsets)| {
            let circle = &raw.edge_circle_data[index * 12..(index + 1) * 12];
            let points = (offsets[0] as usize..offsets[1] as usize)
                .map(|point_index| {
                    let offset = point_index * 3;
                    Point3Dto {
                        x: raw.edge_points[offset],
                        y: raw.edge_points[offset + 1],
                        z: raw.edge_points[offset + 2],
                    }
                })
                .collect();
            KernelEdgeDto {
                key: format!("edge:{index}"),
                points,
                circle: (circle[0] != 0.0).then(|| limo_cad_solid::CircularCurveDto {
                    center: Point3Dto {
                        x: circle[1],
                        y: circle[2],
                        z: circle[3],
                    },
                    normal: Point3Dto {
                        x: circle[4],
                        y: circle[5],
                        z: circle[6],
                    },
                    reference: Point3Dto {
                        x: circle[7],
                        y: circle[8],
                        z: circle[9],
                    },
                    radius: circle[10],
                    closed: circle[11] != 0.0,
                }),
                refinable: raw.edge_refinable[index] != 0,
            }
        })
        .collect();

    Ok(KernelBodyDto {
        body_id: limo_cad_core::BodyId(raw.body_id),
        topology_signature: raw.topology_signature,
        display_warnings,
        positions: raw.positions,
        normals: raw.normals,
        indices: raw.indices,
        faces,
        edges,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use limo_cad_core::{BodyId, FaceId, FeatureId};
    use limo_cad_solid::{
        iso_metric_grade6_envelope, CylindricalSurfaceDto, HoleBottomStyle, HoleExtent, HoleStyle,
        HoleThreadDto, HoleThreadHand, HoleThreadRepresentation, HoleThreadSeries,
        HoleThreadStandard, KernelChamferJobDto, KernelCombineJobDto, KernelCurveDto,
        KernelExternalThreadJobDto, KernelExtrudeJobDto, KernelFilletJobDto, KernelHoleJobDto,
        KernelImportStepJobDto, KernelJobDto, KernelLoftJobDto, KernelPlanarFaceSourceDto,
        KernelProfileDto, KernelRevolveJobDto, KernelRibJobDto, KernelSplitBodyJobDto,
        KernelSweepJobDto, LoftContinuity, Point3Dto, RecomputePlanDto, StepThreadMetadataDto,
        SweepOrientation, SweepTransition,
    };

    #[test]
    fn malformed_topology_selection_rejects_whole_native_operation() {
        let mut kernel = OcctKernel::new().unwrap();
        let mut plan = RecomputePlanDto {
            transaction_id: 1,
            errors: Vec::new(),
            jobs: vec![box_job(2, 1)],
        };
        let base = kernel.recompute(&plan).unwrap();
        assert!(base.errors.is_empty());
        let edge = base.bodies[0].edges[0].key.clone();
        let face = base.bodies[0].faces[0].key.clone();
        for job in [
            KernelJobDto::Fillet(KernelFilletJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                edge_keys: vec![edge.clone(), "edge:broken".into()],
                edge_marks: Vec::new(),
                radius: 0.5,
                tangent_chain: false,
            }),
            KernelJobDto::Chamfer(KernelChamferJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                edge_keys: vec![edge, "face:0".into()],
                edge_marks: Vec::new(),
                distance: 0.5,
                angle_deg: None,
                tangent_chain: false,
            }),
            KernelJobDto::Shell(limo_cad_solid::KernelShellJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                face_keys: vec![face, "face:4294967296".into()],
                face_marks: Vec::new(),
                thickness: 0.5,
                inward: true,
            }),
        ] {
            plan.jobs.truncate(1);
            plan.jobs.push(job);
            let rejected = kernel.recompute(&plan).unwrap();
            assert_eq!(rejected.errors.len(), 1);
            assert_eq!(rejected.errors[0].feature_id, FeatureId(3));
            assert!(rejected.errors[0].message.contains("reselect"));
            assert_eq!(
                rejected.bodies, base.bodies,
                "invalid selector changed the input body"
            );
            // A subsequent valid replay must still work after the rejected batch.
            plan.jobs.truncate(1);
            let recovered = kernel.recompute(&plan).unwrap();
            assert!(recovered.errors.is_empty());
            assert_eq!(recovered.bodies, base.bodies);
        }
    }

    fn square(z: f64, half: f64) -> KernelProfileDto {
        KernelProfileDto {
            profile_index: 0,
            points: vec![
                Point3Dto {
                    x: -half,
                    y: -half,
                    z,
                },
                Point3Dto {
                    x: half,
                    y: -half,
                    z,
                },
                Point3Dto {
                    x: half,
                    y: half,
                    z,
                },
                Point3Dto {
                    x: -half,
                    y: half,
                    z,
                },
            ],
            curves: Vec::new(),
            holes: Vec::new(),
        }
    }

    fn rectangle_profile(
        profile_index: u32,
        min_x: f64,
        max_x: f64,
        min_y: f64,
        max_y: f64,
    ) -> KernelProfileDto {
        KernelProfileDto {
            profile_index,
            points: vec![
                Point3Dto {
                    x: min_x,
                    y: min_y,
                    z: 0.0,
                },
                Point3Dto {
                    x: max_x,
                    y: min_y,
                    z: 0.0,
                },
                Point3Dto {
                    x: max_x,
                    y: max_y,
                    z: 0.0,
                },
                Point3Dto {
                    x: min_x,
                    y: max_y,
                    z: 0.0,
                },
            ],
            curves: Vec::new(),
            holes: Vec::new(),
        }
    }

    fn box_job(feature_id: u64, body_id: u64) -> KernelJobDto {
        KernelJobDto::Extrude(KernelExtrudeJobDto {
            require_single_solid: false,
            feature_id: FeatureId(feature_id),
            operation: ExtrudeOperation::NewBody,
            source_face: None,
            profiles: vec![square(0.0, 10.0)],
            normal: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            start_offset: 0.0,
            end_offset: 10.0,
            taper_angle_deg: 0.0,
            target_body_ids: Vec::new(),
            result_body_ids: vec![BodyId(body_id)],
        })
    }

    #[test]
    fn native_body_generations_follow_append_partial_failure_deletion_replay_and_owner() {
        let mut kernel = OcctKernel::new().unwrap();
        assert!(kernel.body_geometry_identities().unwrap().is_empty());
        let mut plan = RecomputePlanDto {
            transaction_id: 1,
            jobs: vec![box_job(1, 1), box_job(2, 2)],
            errors: vec![],
        };
        let initial = kernel.recompute(&plan).unwrap();
        assert!(initial.errors.is_empty());
        let identities = kernel.body_geometry_identities().unwrap();
        assert_eq!(identities.len(), 2);
        assert_eq!(kernel.recompute(&plan).unwrap(), initial);
        assert_eq!(kernel.body_geometry_identities().unwrap(), identities);
        plan.jobs.push(box_job(3, 3));
        let appended = kernel.recompute(&plan).unwrap();
        assert!(appended.errors.is_empty());
        let append_ids = kernel.body_geometry_identities().unwrap();
        assert_eq!(append_ids[&BodyId(1)], identities[&BodyId(1)]);
        assert_eq!(append_ids[&BodyId(2)], identities[&BodyId(2)]);
        assert_eq!(appended.bodies[0], initial.bodies[0]);
        assert_eq!(appended.bodies[1], initial.bodies[1]);

        let cut_job = |feature, targets, start, end| {
            let KernelJobDto::Extrude(mut job) = box_job(feature, 1) else {
                unreachable!()
            };
            job.operation = ExtrudeOperation::Cut;
            job.target_body_ids = targets;
            job.result_body_ids.clear();
            job.profiles = vec![rectangle_profile(0, start, end, start, end)];
            job.end_offset = 3.;
            KernelJobDto::Extrude(job)
        };
        plan.jobs.push(cut_job(4, vec![BodyId(1)], -2., 2.));
        let edited = kernel.recompute(&plan).unwrap();
        assert!(edited.errors.is_empty());
        let edited_ids = kernel.body_geometry_identities().unwrap();
        assert_ne!(edited_ids[&BodyId(1)], append_ids[&BodyId(1)]);
        assert_eq!(edited_ids[&BodyId(2)], append_ids[&BodyId(2)]);
        assert_eq!(edited_ids[&BodyId(3)], append_ids[&BodyId(3)]);
        assert_ne!(edited.bodies[0], appended.bodies[0]);
        let good = plan.clone();
        // The first target really changes before the second, absent target
        // throws. Partial failure must not lend its old geometry identity.
        plan.jobs
            .push(cut_job(5, vec![BodyId(1), BodyId(99)], 3., 7.));
        let failed = kernel.recompute(&plan).unwrap();
        assert!(!failed.errors.is_empty());
        let failed_ids = kernel.body_geometry_identities().unwrap();
        assert_ne!(failed_ids[&BodyId(1)], edited_ids[&BodyId(1)]);
        assert_ne!(failed.bodies[0], edited.bodies[0]);
        assert_eq!(failed_ids[&BodyId(2)], edited_ids[&BodyId(2)]);
        assert_eq!(failed_ids[&BodyId(3)], edited_ids[&BodyId(3)]);
        assert!(!failed_ids.contains_key(&BodyId(99)));
        assert_eq!(kernel.recompute(&good).unwrap(), edited);
        let replayed_ids = kernel.body_geometry_identities().unwrap();
        for body in [BodyId(1), BodyId(2), BodyId(3)] {
            assert_ne!(replayed_ids[&body], failed_ids[&body]);
        }
        plan = good;
        plan.jobs.push(KernelJobDto::Combine(KernelCombineJobDto {
            feature_id: FeatureId(6),
            target_body_id: BodyId(1),
            tool_body_ids: vec![BodyId(2)],
            operation: CombineOperation::Intersect,
            keep_tools: false,
        }));
        let combined = kernel.recompute(&plan).unwrap();
        assert!(combined.errors.is_empty());
        let combined_ids = kernel.body_geometry_identities().unwrap();
        assert!(!combined_ids.contains_key(&BodyId(2)));
        assert_ne!(combined_ids[&BodyId(1)], replayed_ids[&BodyId(1)]);
        assert_eq!(combined_ids[&BodyId(3)], replayed_ids[&BodyId(3)]);
        let mut replacement = OcctKernel::new().unwrap();
        assert_eq!(replacement.recompute(&plan).unwrap(), combined);
        let replacement_ids = replacement.body_geometry_identities().unwrap();
        assert_ne!(
            replacement_ids[&BodyId(1)].kernel_owner,
            combined_ids[&BodyId(1)].kernel_owner
        );
        let mut moved = kernel;
        assert_eq!(moved.body_geometry_identities().unwrap(), combined_ids);
        let empty = RecomputePlanDto {
            transaction_id: 9,
            jobs: vec![],
            errors: vec![],
        };
        assert!(moved.recompute(&empty).unwrap().bodies.is_empty());
        assert!(moved.body_geometry_identities().unwrap().is_empty());
        assert_eq!(moved.recompute(&plan).unwrap(), combined);
        let reborn = moved.body_geometry_identities().unwrap();
        assert_ne!(reborn[&BodyId(1)], combined_ids[&BodyId(1)]);
        assert_eq!(
            reborn[&BodyId(1)].kernel_owner,
            combined_ids[&BodyId(1)].kernel_owner
        );
    }

    #[test]
    fn native_body_generations_invalidate_kept_tool_dependencies_and_unknown_dispatch() {
        let mut kernel = OcctKernel::new().unwrap();
        let mut plan = RecomputePlanDto {
            transaction_id: 1,
            jobs: vec![box_job(1, 1), box_job(2, 2), box_job(3, 3)],
            errors: vec![],
        };
        assert!(kernel.recompute(&plan).unwrap().errors.is_empty());
        let independent = kernel.body_geometry_identities().unwrap();
        plan.jobs.push(KernelJobDto::Combine(KernelCombineJobDto {
            feature_id: FeatureId(4),
            target_body_id: BodyId(1),
            tool_body_ids: vec![BodyId(2)],
            operation: CombineOperation::Intersect,
            keep_tools: true,
        }));
        let connected = kernel.recompute(&plan).unwrap();
        assert!(connected.errors.is_empty() && connected.bodies.len() == 3);
        let connected_ids = kernel.body_geometry_identities().unwrap();
        assert_ne!(connected_ids[&BodyId(1)], independent[&BodyId(1)]);
        assert_ne!(connected_ids[&BodyId(2)], independent[&BodyId(2)]);
        assert_eq!(connected_ids[&BodyId(3)], independent[&BodyId(3)]);
        let KernelJobDto::Extrude(mut cut) = box_job(5, 1) else {
            unreachable!()
        };
        cut.operation = ExtrudeOperation::Cut;
        cut.target_body_ids = vec![BodyId(1)];
        cut.result_body_ids.clear();
        cut.profiles = vec![rectangle_profile(0, -2., 2., -2., 2.)];
        cut.end_offset = 3.;
        plan.jobs.push(KernelJobDto::Extrude(cut));
        let edited = kernel.recompute(&plan).unwrap();
        assert!(edited.errors.is_empty());
        assert_ne!(edited.bodies[0], connected.bodies[0]);
        let edited_ids = kernel.body_geometry_identities().unwrap();
        assert_ne!(edited_ids[&BodyId(1)], connected_ids[&BodyId(1)]);
        assert_ne!(edited_ids[&BodyId(2)], connected_ids[&BodyId(2)]);
        assert_eq!(edited_ids[&BodyId(3)], connected_ids[&BodyId(3)]);
        assert_eq!(edited.bodies[2], connected.bodies[2]);
        // No currently supported dispatch produces this job. Exercise the
        // native fail-closed guard itself, including all independent roots.
        let unknown = empty_ffi_job(99, u8::MAX);
        assert!(kernel.inner.pin_mut().apply_job(&unknown).is_err());
        let unknown_ids = kernel.body_geometry_identities().unwrap();
        for body in [BodyId(1), BodyId(2), BodyId(3)] {
            assert_ne!(unknown_ids[&body], edited_ids[&body]);
        }
        assert_eq!(unknown_ids.len(), edited_ids.len());
    }

    #[test]
    fn section_material_region_excludes_exact_pocket_endpoint_without_selecting_a_side() {
        use crate::section_review::{SectionOutcome, SectionPlane, SectionReviewRequest};

        let mut stock = box_job(1, 1);
        let KernelJobDto::Extrude(job) = &mut stock else {
            unreachable!()
        };
        job.profiles = vec![rectangle_profile(0, 0., 12., 0., 12.)];
        job.end_offset = 8.;
        let mut pocket = box_job(2, 1);
        let KernelJobDto::Extrude(job) = &mut pocket else {
            unreachable!()
        };
        job.operation = ExtrudeOperation::Cut;
        job.target_body_ids = vec![BodyId(1)];
        job.profiles = vec![rectangle_profile(0, 8., 14., 0., 6.)];
        job.end_offset = 4.;
        let plan = RecomputePlanDto {
            transaction_id: 1,
            errors: vec![],
            jobs: vec![stock, pocket],
        };
        let mut kernel = OcctKernel::new().unwrap();
        let source = kernel.recompute(&plan).unwrap();
        assert!(source.errors.is_empty(), "{:?}", source.errors);
        assert!((mesh_volume(&source.bodies[0]) - 1056.).abs() < 1e-5);
        for keep_positive in [false, true] {
            let request = SectionReviewRequest {
                body_id: BodyId(1),
                plane: SectionPlane::Xz,
                offset_mm: 6.,
                probe_mm: Some(2.),
                deflection_mm: 0.01,
                include_cutaway: true,
                keep_positive,
            };
            let geometry = kernel.section_geometry(&request).unwrap();
            assert_eq!(geometry.outcome, SectionOutcome::MaterialSection);
            assert!((simply_connected_section_area(&geometry.section) - 80.).abs() < 1e-6);
            assert_section_probe(&geometry.section, 2., 0., 8.);
            assert_section_probe(&geometry.section, 6., 0., 12.);
            // The positive retained cap also contains the old 16 mm² exterior
            // pocket-end face. It must not become cut-material hatching.
            let half = geometry.cutaway.as_ref().unwrap();
            let expected = if keep_positive { 576. } else { 480. };
            assert!((mesh_volume(half) - expected).abs() < 1e-5);
            assert!(half.positions.as_chunks::<3>().0.iter().all(|point| {
                if keep_positive {
                    f64::from(point[1]) >= 6. - 1e-6
                } else {
                    f64::from(point[1]) <= 6. + 1e-6
                }
            }));
            let report = crate::section_review::present(
                &request,
                section_projection(geometry.section),
                geometry.outcome,
            )
            .unwrap();
            assert!(
                !report.svg.is_empty(),
                "The exact endpoint must hatch successfully"
            );
            assert_eq!(report.probe_spans.len(), 1);
            assert!((report.probe_spans[0].length_mm - 8.).abs() < 1e-6);
            assert_eq!(kernel.recompute(&plan).unwrap(), source);
            assert_eq!(
                kernel.last_applied_jobs, 0,
                "Verification must read the retained source"
            );

            let mut boundary = request;
            for offset in [0., 12.] {
                boundary.offset_mm = offset;
                let geometry = kernel.section_geometry(&boundary).unwrap();
                assert_eq!(geometry.outcome, SectionOutcome::BoundaryContact);
                assert!(geometry.cutaway.is_none());
                let report = crate::section_review::present(
                    &boundary,
                    section_projection(geometry.section),
                    geometry.outcome,
                )
                .unwrap();
                assert!(report.probe_spans.is_empty());
            }
        }
        for normal_y in [-1., 1.] {
            let mut request = DrawingProjectionRequest {
                scope: Default::default(),
                occurrence_ids: vec![],
                resolved_occurrences: None,
                body_ids: vec![BodyId(1)],
                direction: [0., -1., 0.],
                up: [0., 0., 1.],
                include_hidden: true,
                include_tangent_edges: false,
                deflection: 0.01,
                section_plane: Some(crate::DrawingSectionPlaneDto {
                    point: [0., 6., 0.],
                    normal: [0., normal_y, 0.],
                    depth: None,
                }),
            };
            let projection = kernel.drawing_projection(&request).unwrap();
            assert!((simply_connected_section_area(&projection.section) - 80.).abs() < 1e-6);
            assert_section_probe(&projection.section, 2., 0., 8.);
            assert_section_probe(&projection.section, 6., 0., 12.);
            for offset in [0., 12.] {
                request.section_plane.as_mut().unwrap().point[1] = offset;
                let contact = kernel.drawing_projection(&request).unwrap();
                assert!(
                    contact.section.is_empty(),
                    "Exterior contact must not hatch"
                );
                assert!(
                    !contact.visible.is_empty(),
                    "Keep exterior contact outlines visible"
                );
            }
        }
        assert_eq!(kernel.recompute(&plan).unwrap(), source);
        assert_eq!(kernel.last_applied_jobs, 0);
    }

    #[test]
    fn section_compound_end_face_does_not_remove_another_solids_interior() {
        use crate::section_review::{SectionOutcome, SectionPlane, SectionReviewRequest};

        let mut crossing = box_job(1, 1);
        let KernelJobDto::Extrude(job) = &mut crossing else {
            unreachable!()
        };
        job.profiles = vec![rectangle_profile(0, 0., 12., 0., 12.)];
        job.end_offset = 8.;
        let mut contact = box_job(2, 2);
        let KernelJobDto::Extrude(job) = &mut contact else {
            unreachable!()
        };
        job.profiles = vec![rectangle_profile(0, 2., 6., 0., 6.)];
        job.start_offset = 2.;
        job.end_offset = 4.;
        let mut overlap = box_job(3, 3);
        let KernelJobDto::Extrude(job) = &mut overlap else {
            unreachable!()
        };
        job.profiles = vec![rectangle_profile(0, 8., 16., 0., 12.)];
        job.start_offset = 2.;
        job.end_offset = 6.;
        let mut exporter = OcctKernel::new().unwrap();
        let source = exporter
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: vec![],
                jobs: vec![crossing, contact, overlap],
            })
            .unwrap();
        assert!(source.errors.is_empty());
        assert_eq!(source.bodies.len(), 3);
        // Preserve all overlapping members as one imported compound; a
        // modeling Join would merge them and fail to exercise the mask bug.
        let step = exporter.export_step(&StepExportRequest::default()).unwrap();
        let plan = RecomputePlanDto {
            transaction_id: 2,
            errors: vec![],
            jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                feature_id: FeatureId(4),
                result_body_id: BodyId(4),
                data_base64: encode_base64(&step),
            })],
        };
        let mut kernel = OcctKernel::new().unwrap();
        let source = kernel.recompute(&plan).unwrap();
        assert!(source.errors.is_empty(), "{:?}", source.errors);
        for keep_positive in [false, true] {
            let request = SectionReviewRequest {
                body_id: BodyId(4),
                plane: SectionPlane::Xz,
                offset_mm: 6.,
                probe_mm: Some(3.),
                deflection_mm: 0.01,
                include_cutaway: false,
                keep_positive,
            };
            let geometry = kernel.section_geometry(&request).unwrap();
            assert_eq!(geometry.outcome, SectionOutcome::MaterialSection);
            assert!(geometry.cutaway.is_none());
            // Union the two crossing members, including their overlapping
            // strip, without subtracting the contact-only member's end face.
            assert!((simply_connected_section_area(&geometry.section) - 112.).abs() < 1e-6);
            assert_section_probe(&geometry.section, 3., 0., 16.);
            assert_section_probe(&geometry.section, 7., 0., 12.);
            let report = crate::section_review::present(
                &request,
                section_projection(geometry.section),
                geometry.outcome,
            )
            .unwrap();
            assert!(!report.svg.is_empty());
            assert_eq!(report.probe_spans.len(), 1);
        }
        assert_eq!(kernel.recompute(&plan).unwrap(), source);
        assert_eq!(kernel.last_applied_jobs, 0);
    }

    fn section_projection(section: Vec<DrawingPolylineDto>) -> DrawingProjectionDto {
        DrawingProjectionDto {
            topology_signatures: Default::default(),
            visible: vec![],
            hidden: vec![],
            anchors: vec![],
            circles: vec![],
            section,
            bounds: [0.; 4],
        }
    }

    fn assert_section_probe(lines: &[DrawingPolylineDto], at: f64, start: f64, end: f64) {
        let spans = crate::section_review::probe_spans(lines, at).unwrap();
        assert_eq!(spans.len(), 1, "Probe {at}: {spans:?}");
        assert!((spans[0].start_mm - start).abs() < 1e-6, "{spans:?}");
        assert!((spans[0].end_mm - end).abs() < 1e-6, "{spans:?}");
    }

    // These analytic fixtures have one simply connected, straight-edged
    // region. Reconstruct its complete closed boundary; reject leftover lines.
    fn simply_connected_section_area(lines: &[DrawingPolylineDto]) -> f64 {
        let near =
            |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 1e-8 && (a[1] - b[1]).abs() < 1e-8;
        let mut segments = lines
            .iter()
            .flat_map(|line| line.points.windows(2).map(|p| (p[0], p[1])))
            .collect::<Vec<_>>();
        assert!(
            segments.len() <= 64,
            "Unexpected analytic boundary complexity"
        );
        let (first, mut current) = segments.pop().expect("Missing material boundary");
        let mut twice_area = first[0] * current[1] - current[0] * first[1];
        while !near(first, current) {
            let index = segments
                .iter()
                .position(|(a, b)| near(*a, current) || near(*b, current))
                .expect("Material boundary is not a closed region");
            let (a, b) = segments.swap_remove(index);
            let next = if near(a, current) { b } else { a };
            twice_area += current[0] * next[1] - next[0] * current[1];
            current = next;
        }
        assert!(
            segments.is_empty(),
            "Material region has unexpected seams or extra loops"
        );
        twice_area.abs() / 2.
    }

    #[test]
    fn section_native_limits_and_deadline_fail_without_changing_source() {
        let mut kernel = OcctKernel::new().unwrap();
        let plan = RecomputePlanDto {
            transaction_id: 1,
            errors: vec![],
            jobs: vec![box_job(1, 1)],
        };
        let source = kernel.recompute(&plan).unwrap();
        let options = || ffi::FfiSectionOptions {
            axis: 2,
            offset: 5.,
            keep_positive: false,
            deflection: 0.01,
            include_cutaway: true,
            retain_unintersected: false,
            timeout_ms: 30_000,
            contour_points: 100_000,
            vertices: 1_000_000,
            edge_points: 100_000,
        };
        for kind in ["deadline", "contour", "vertices", "edges"] {
            let mut limited = options();
            match kind {
                "deadline" => limited.timeout_ms = 0,
                "contour" => limited.contour_points = 3,
                "vertices" => limited.vertices = 2,
                "edges" => limited.edge_points = 2,
                _ => unreachable!(),
            }
            let error = kernel
                .inner
                .section_geometry(1, &limited)
                .err()
                .unwrap()
                .to_string();
            assert!(
                error.contains(if kind == "deadline" {
                    "timed out"
                } else {
                    "budget"
                }),
                "{error}"
            );
            assert_eq!(kernel.recompute(&plan).unwrap(), source);
        }
        let mut diagram = options();
        diagram.include_cutaway = false;
        diagram.vertices = 0;
        diagram.edge_points = 0;
        let result = kernel.inner.section_geometry(1, &diagram).unwrap();
        assert_eq!(result.outcome, 2);
        assert!(!result.has_cutaway);
        assert!(result.cutaway.positions.is_empty());
        assert_eq!(
            kernel
                .projection_calculations
                .load(std::sync::atomic::Ordering::Relaxed),
            0
        );
        assert!(kernel.projection_cache.lock().unwrap().is_empty());
        assert_eq!(kernel.recompute(&plan).unwrap(), source);
        let mut compound_plan = plan.clone();
        let mut upper = box_job(2, 2);
        if let KernelJobDto::Extrude(job) = &mut upper {
            job.start_offset = 20.;
            job.end_offset = 30.;
        }
        compound_plan.jobs.push(upper);
        compound_plan
            .jobs
            .push(KernelJobDto::Combine(limo_cad_solid::KernelCombineJobDto {
                feature_id: limo_cad_core::FeatureId(3),
                target_body_id: BodyId(1),
                tool_body_ids: vec![BodyId(2)],
                operation: CombineOperation::Join,
                keep_tools: false,
            }));
        let compound = kernel.recompute(&compound_plan).unwrap();
        assert!(compound.errors.is_empty());
        for positive in [false, true] {
            let mut contact = options();
            contact.offset = 10.;
            contact.keep_positive = positive;
            let result = kernel.inner.section_geometry(1, &contact).unwrap();
            assert_eq!(
                result.outcome, 1,
                "Separating whole disjoint solids is boundary contact"
            );
            assert!(!result.has_cutaway);
            assert_eq!(kernel.recompute(&compound_plan).unwrap(), compound);
        }
    }

    fn assert_m6_6h_modeled_thread_go_no_go_envelope(scene: &KernelSceneDto, stage: &str) {
        let limits = iso_metric_grade6_envelope(6.0, 1.0, ThreadFit::Internal).unwrap();
        assert_eq!(limits.modeled_major, limits.major_min);
        assert_eq!(limits.modeled_pitch, limits.pitch_min);
        assert_eq!(limits.modeled_minor, limits.minor_min);
        assert!(limits.modeled_pitch <= limits.pitch_max);
        assert!(limits.modeled_minor <= limits.minor_max);

        let wall_samples = scene
            .bodies
            .iter()
            .flat_map(|body| body.positions.as_chunks::<3>().0.iter())
            .filter_map(|point| {
                let radius = (f64::from(point[0]).powi(2) + f64::from(point[1]).powi(2)).sqrt();
                (point[2] > 0.1 && point[2] < 9.9 && radius > 1.0 && radius < 4.0).then_some((
                    radius,
                    f64::from(point[0]),
                    f64::from(point[1]),
                    f64::from(point[2]),
                ))
            })
            .collect::<Vec<_>>();
        let minimum_wall_radius = wall_samples
            .iter()
            .map(|sample| sample.0)
            .fold(f64::INFINITY, f64::min);
        let maximum_wall_sample = wall_samples
            .iter()
            .copied()
            .max_by(|left, right| left.0.total_cmp(&right.0))
            .unwrap();
        let maximum_wall_radius = maximum_wall_sample.0;
        let mesh_tolerance = 0.03;
        assert!(
            minimum_wall_radius >= limits.modeled_minor * 0.5 - mesh_tolerance
                && minimum_wall_radius <= limits.modeled_minor * 0.5 + mesh_tolerance,
            "{stage}: internal 6H minor radius {minimum_wall_radius} does not follow the GO boundary {} (NO-GO maximum {})",
            limits.modeled_minor * 0.5,
            limits.minor_max * 0.5,
        );
        assert!(
            maximum_wall_radius >= limits.modeled_major * 0.5 - mesh_tolerance
                && maximum_wall_radius <= limits.modeled_major * 0.5 + mesh_tolerance,
            "{stage}: internal 6H major radius {maximum_wall_radius} at ({}, {}, {}) does not reach the GO boundary {}",
            maximum_wall_sample.1,
            maximum_wall_sample.2,
            maximum_wall_sample.3,
            limits.modeled_major * 0.5,
        );

        let mut minimum_hole_edge_chord_radius = f64::INFINITY;
        for body in &scene.bodies {
            for edge in &body.edges {
                for segment in edge.points.windows(2) {
                    let a = &segment[0];
                    let b = &segment[1];
                    if a.x.hypot(a.y) >= 4.0 || b.x.hypot(b.y) >= 4.0 {
                        continue;
                    }
                    let dx = b.x - a.x;
                    let dy = b.y - a.y;
                    let denominator = dx * dx + dy * dy;
                    let parameter = if denominator > 1e-12 {
                        (-(a.x * dx + a.y * dy) / denominator).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    minimum_hole_edge_chord_radius = minimum_hole_edge_chord_radius
                        .min((a.x + dx * parameter).hypot(a.y + dy * parameter));
                }
            }
        }
        assert!(
            minimum_hole_edge_chord_radius > limits.modeled_minor * 0.5 - 0.06,
            "{stage}: displayed thread edge chords cross the cavity at radius {minimum_hole_edge_chord_radius}"
        );

        let axis_cover_count = scene
            .bodies
            .iter()
            .map(|body| {
                body.indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .filter(|triangle| {
                        let point = |index: u32| {
                            let offset = index as usize * 3;
                            [
                                body.positions[offset] as f64,
                                body.positions[offset + 1] as f64,
                            ]
                        };
                        let a = point(triangle[0]);
                        let b = point(triangle[1]);
                        let c = point(triangle[2]);
                        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                        if area.abs() < 1e-10 {
                            return false;
                        }
                        let first = (b[0] * c[1] - b[1] * c[0]) / area;
                        let second = (c[0] * a[1] - c[1] * a[0]) / area;
                        let third = 1.0 - first - second;
                        first >= -1e-8 && second >= -1e-8 && third >= -1e-8
                    })
                    .count()
            })
            .sum::<usize>();
        assert_eq!(
            axis_cover_count, 0,
            "{stage}: modeled through-thread left triangular material across its center axis"
        );

        let internal_thread_cap_faces = scene
            .bodies
            .iter()
            .flat_map(|body| body.faces.iter().map(move |face| (body, face)))
            .filter(|(_, face)| face.plane.is_some())
            .filter(|(body, face)| {
                let begin = face.first_index as usize;
                let end = begin + face.index_count as usize;
                let mut minimum_radius = f64::INFINITY;
                let mut maximum_radius = f64::NEG_INFINITY;
                let mut minimum_z = f64::INFINITY;
                let mut maximum_z = f64::NEG_INFINITY;
                for index in &body.indices[begin..end] {
                    let offset = *index as usize * 3;
                    let x = f64::from(body.positions[offset]);
                    let y = f64::from(body.positions[offset + 1]);
                    let z = f64::from(body.positions[offset + 2]);
                    let radius = x.hypot(y);
                    minimum_radius = minimum_radius.min(radius);
                    maximum_radius = maximum_radius.max(radius);
                    minimum_z = minimum_z.min(z);
                    maximum_z = maximum_z.max(z);
                }
                minimum_radius > 2.2 && maximum_radius < 3.2 && minimum_z > 0.2 && maximum_z < 9.8
            })
            .count();
        assert_eq!(
            internal_thread_cap_faces, 0,
            "{stage}: modeled thread left planar cutter caps inside the hole"
        );
    }

    fn thread_handedness_score(body: &KernelBodyDto) -> f64 {
        body.edges
            .iter()
            .flat_map(|edge| edge.points.windows(2))
            .filter_map(|segment| {
                let first = &segment[0];
                let second = &segment[1];
                let first_radius = first.x.hypot(first.y);
                let second_radius = second.x.hypot(second.y);
                if first_radius < 2.2
                    || first_radius > 3.1
                    || second_radius < 2.2
                    || second_radius > 3.1
                    || (second.z - first.z).abs() < 1e-6
                {
                    return None;
                }
                let mut angular_delta = second.y.atan2(second.x) - first.y.atan2(first.x);
                if angular_delta > std::f64::consts::PI {
                    angular_delta -= std::f64::consts::TAU;
                } else if angular_delta < -std::f64::consts::PI {
                    angular_delta += std::f64::consts::TAU;
                }
                Some(angular_delta * (second.z - first.z))
            })
            .sum()
    }

    fn encode_base64(bytes: &[u8]) -> String {
        const ALPHABET: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let a = u32::from(chunk[0]);
            let b = u32::from(*chunk.get(1).unwrap_or(&0));
            let c = u32::from(*chunk.get(2).unwrap_or(&0));
            let bits = (a << 16) | (b << 8) | c;
            encoded.push(ALPHABET[((bits >> 18) & 63) as usize] as char);
            encoded.push(ALPHABET[((bits >> 12) & 63) as usize] as char);
            encoded.push(if chunk.len() > 1 {
                ALPHABET[((bits >> 6) & 63) as usize] as char
            } else {
                '='
            });
            encoded.push(if chunk.len() > 2 {
                ALPHABET[(bits & 63) as usize] as char
            } else {
                '='
            });
        }
        encoded
    }

    #[test]
    fn occt_extrudes_and_meshes_a_rectangle() {
        let mut kernel = OcctKernel::new().unwrap();
        let plan = RecomputePlanDto {
            transaction_id: 1,
            errors: Vec::new(),
            jobs: vec![KernelJobDto::Extrude(KernelExtrudeJobDto {
                require_single_solid: false,
                feature_id: FeatureId(2),
                operation: ExtrudeOperation::NewBody,
                source_face: None,
                profiles: vec![KernelProfileDto {
                    profile_index: 0,
                    points: vec![
                        Point3Dto {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 40.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 40.0,
                            y: 30.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 0.0,
                            y: 30.0,
                            z: 0.0,
                        },
                    ],
                    curves: Vec::new(),
                    holes: Vec::new(),
                }],
                normal: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                start_offset: 0.0,
                end_offset: 20.0,
                taper_angle_deg: 0.0,
                target_body_ids: vec![],
                result_body_ids: vec![BodyId(1)],
            })],
        };
        let scene = kernel.recompute(&plan).unwrap();
        assert!(scene.errors.is_empty());
        assert_eq!(scene.bodies.len(), 1);
        assert_eq!(scene.bodies[0].faces.len(), 6);
        assert_eq!(scene.bodies[0].edges.len(), 12);
        assert_eq!(scene.bodies[0].indices.len(), 36);
        assert!(scene.bodies[0]
            .faces
            .iter()
            .all(|face| face.plane.is_some()));
        assert!(scene.bodies[0]
            .faces
            .iter()
            .all(|face| face.outer_shell == Some(true)));

        let step = kernel.export_step(&StepExportRequest::default()).unwrap();
        let text = String::from_utf8(step).unwrap();
        assert!(text.starts_with("ISO-10303-21;"));
        assert!(
            text.to_ascii_uppercase().contains("AP242"),
            "{}",
            &text[..text.len().min(2_000)]
        );
        assert!(text.contains("MANIFOLD_SOLID_BREP"));
        assert!(text.ends_with("END-ISO-10303-21;\n"));

        let placed_step = kernel
            .export_step(&StepExportRequest {
                expected_model_json: None,
                body_ids: Vec::new(),
                thread_metadata: Vec::new(),
                occurrences: vec![StepOccurrencePlacementDto {
                    occurrence_id: 7,
                    component_id: 3,
                    body_id: BodyId(1),
                    name: "Placed box".to_string(),
                    translation: [125.0, 0.0, 0.0],
                    rotation: [0.0, 0.0, 0.0, 1.0],
                }],
            })
            .unwrap();
        let mut placed_kernel = OcctKernel::new().unwrap();
        let placed_scene = placed_kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 99,
                errors: Vec::new(),
                jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                    feature_id: FeatureId(99),
                    data_base64: encode_base64(&placed_step),
                    result_body_id: BodyId(99),
                })],
            })
            .unwrap();
        let minimum_x = placed_scene.bodies[0]
            .positions
            .as_chunks::<3>()
            .0
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min);
        assert!((minimum_x - 125.0).abs() < 1.0e-3);

        let metadata_step = kernel
            .export_step(&StepExportRequest {
                expected_model_json: None,
                body_ids: Vec::new(),
                thread_metadata: vec![StepThreadMetadataDto {
                    body_id: BodyId(1),
                    feature_id: FeatureId(3),
                    feature_name: "Hole1".to_string(),
                    position_count: 1,
                    external: false,
                    predrill_diameter: 5.0,
                    thread: HoleThreadDto {
                        standard: HoleThreadStandard::IsoMetric,
                        series: HoleThreadSeries::MetricCoarse,
                        designation: "M6 x 1 - 6H".to_string(),
                        class: "6H".to_string(),
                        nominal_diameter: 6.0,
                        pitch: 1.0,
                        threads_per_inch: None,
                        hand: HoleThreadHand::Right,
                        depth: None,
                        representation: HoleThreadRepresentation::Modeled,
                        tap_drill_designation: Some("5 mm".to_string()),
                        rounded_profile: None,
                    },
                }],
                occurrences: Vec::new(),
            })
            .unwrap();
        let metadata_text = String::from_utf8(metadata_step.clone()).unwrap();
        let compact_metadata = metadata_text
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>();
        assert!(compact_metadata.contains("LIMO_CAD_THREAD_METADATA_V1_HEX="));
        assert!(compact_metadata.contains("4d3620782031202d203648"));

        let mut roundtrip_kernel = OcctKernel::new().unwrap();
        let roundtrip = roundtrip_kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                    feature_id: FeatureId(4),
                    result_body_id: BodyId(8),
                    data_base64: encode_base64(&metadata_step),
                })],
            })
            .unwrap();
        assert!(roundtrip.errors.is_empty());
        assert_eq!(roundtrip.bodies.len(), 1);
    }

    #[test]
    fn native_shell_membership_distinguishes_sealed_cavities_compounds_and_open_surfaces() {
        let point = |x, y| Point3Dto { x, y, z: 0. };
        let mut cutter = box_job(2, 2);
        if let KernelJobDto::Extrude(job) = &mut cutter {
            job.start_offset = 2.;
            job.end_offset = 8.;
            job.profiles = vec![KernelProfileDto {
                profile_index: 0,
                points: (0..32)
                    .map(|i| {
                        let angle = std::f64::consts::TAU * i as f64 / 32.;
                        point(2. * angle.cos(), 2. * angle.sin())
                    })
                    .collect(),
                curves: vec![KernelCurveDto::Circle {
                    entity_id: 1,
                    center: point(0., 0.),
                    axis_point: point(2., 0.),
                    normal: Point3Dto {
                        x: 0.,
                        y: 0.,
                        z: 1.,
                    },
                }],
                holes: vec![],
            }];
        }
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: vec![],
                jobs: vec![
                    box_job(1, 1),
                    cutter,
                    KernelJobDto::Combine(KernelCombineJobDto {
                        feature_id: FeatureId(3),
                        target_body_id: BodyId(1),
                        tool_body_ids: vec![BodyId(2)],
                        operation: CombineOperation::Cut,
                        keep_tools: false,
                    }),
                ],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        // The Boolean cut retains OCCT's single-solid compound wrapper. It
        // must still distinguish an exterior shell from a sealed inner cavity.
        let native = &scene.bodies[0];
        assert_eq!(
            native
                .faces
                .iter()
                .filter(|face| face.outer_shell == Some(true))
                .count(),
            6
        );
        assert_eq!(
            native
                .faces
                .iter()
                .filter(|face| face.outer_shell == Some(false))
                .count(),
            3
        );
        assert_eq!(
            native
                .faces
                .iter()
                .find(|face| face.cylinder.is_some())
                .unwrap()
                .outer_shell,
            Some(false)
        );
        let step = kernel.export_step(&StepExportRequest::default()).unwrap();
        let mut imported = OcctKernel::new().unwrap();
        let scene = imported
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: vec![],
                jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                    feature_id: FeatureId(4),
                    result_body_id: BodyId(1),
                    data_base64: encode_base64(&step),
                })],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = &scene.bodies[0];
        assert_eq!(
            body.faces
                .iter()
                .filter(|face| face.outer_shell == Some(true))
                .count(),
            6,
            "only the six outer box faces border the exterior shell"
        );
        assert_eq!(
            body.faces
                .iter()
                .filter(|face| face.outer_shell == Some(false))
                .count(),
            3,
            "the sealed cylinder and both disks belong to an inner shell"
        );
        assert_eq!(
            body.faces
                .iter()
                .find(|face| face.cylinder.is_some())
                .unwrap()
                .outer_shell,
            Some(false)
        );

        // Two solids in one imported assembly cannot share one body-level
        // exterior classification, even when both are individually closed.
        let compound = kernel
            .export_step(&StepExportRequest {
                occurrences: [0., 40.]
                    .into_iter()
                    .enumerate()
                    .map(|(index, x)| StepOccurrencePlacementDto {
                        occurrence_id: index as u64 + 1,
                        component_id: 1,
                        body_id: BodyId(1),
                        name: format!("Cavity {index}"),
                        translation: [x, 0., 0.],
                        rotation: [0., 0., 0., 1.],
                    })
                    .collect(),
                ..StepExportRequest::default()
            })
            .unwrap();
        let scene = imported
            .recompute(&RecomputePlanDto {
                transaction_id: 3,
                errors: vec![],
                jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                    feature_id: FeatureId(5),
                    result_body_id: BodyId(1),
                    data_base64: encode_base64(&compound),
                })],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 1);
        assert_eq!(
            scene.bodies[0]
                .faces
                .iter()
                .filter(|face| face.cylinder.is_some())
                .count(),
            2,
            "the two native solids must both be present in the unsupported compound"
        );
        assert!(scene.bodies[0]
            .faces
            .iter()
            .all(|face| face.outer_shell.is_none()));
        // Use the production STEP writer's exact box faces to form a valid
        // five-face surface shell, rather than an invalid unclosed solid.
        let mut box_kernel = OcctKernel::new().unwrap();
        let boxed = box_kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 4,
                errors: vec![],
                jobs: vec![box_job(1, 1)],
            })
            .unwrap();
        assert!(boxed.errors.is_empty());
        let box_step = String::from_utf8(
            box_kernel
                .export_step(&StepExportRequest::default())
                .unwrap(),
        )
        .unwrap();
        let compact: String = box_step.chars().filter(|c| !c.is_whitespace()).collect();
        let statements: Vec<String> = compact
            .split(';')
            .map(|statement| {
                if let Some((label, entity)) = statement.split_once('=') {
                    if let Some(args) = entity.strip_prefix("MANIFOLD_SOLID_BREP('',") {
                        let shell = args.strip_suffix(')').unwrap();
                        return format!("{label}=SHELL_BASED_SURFACE_MODEL('',({shell}))");
                    }
                    if let Some(args) = entity.strip_prefix("CLOSED_SHELL('',(") {
                        let face_refs = args.strip_suffix("))").unwrap();
                        let faces: Vec<_> = face_refs.split(',').collect();
                        assert_eq!(faces.len(), 6);
                        return format!("{label}=OPEN_SHELL('',({}))", faces[1..].join(","));
                    }
                }
                statement.replace(
                    "ADVANCED_BREP_SHAPE_REPRESENTATION",
                    "MANIFOLD_SURFACE_SHAPE_REPRESENTATION",
                )
            })
            .collect();
        let open_step = statements.join(";");
        assert!(open_step.contains("OPEN_SHELL('',("));
        assert!(open_step.contains("SHELL_BASED_SURFACE_MODEL('',("));
        let scene = imported
            .recompute(&RecomputePlanDto {
                transaction_id: 5,
                errors: vec![],
                jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                    feature_id: FeatureId(6),
                    result_body_id: BodyId(1),
                    data_base64: encode_base64(open_step.as_bytes()),
                })],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies[0].faces.len(), 5);
        assert!(!scene.bodies[0].indices.is_empty());
        assert!(scene.bodies[0]
            .faces
            .iter()
            .all(|face| face.outer_shell.is_none()));
        let section = imported
            .drawing_projection(&DrawingProjectionRequest {
                scope: Default::default(),
                occurrence_ids: vec![],
                resolved_occurrences: None,
                body_ids: vec![BodyId(1)],
                direction: [0., -1., 0.],
                up: [0., 0., 1.],
                include_hidden: true,
                include_tangent_edges: false,
                deflection: 0.01,
                section_plane: Some(crate::DrawingSectionPlaneDto {
                    point: [0., 0., 5.],
                    normal: [0., 1., 0.],
                    depth: None,
                }),
            })
            .unwrap();
        assert!(
            section.section.is_empty(),
            "Open surfaces have no cut-material area"
        );
        assert!(
            !section.visible.is_empty(),
            "Keep open-surface section outlines visible"
        );

        // Export two real native shapes: a closed cavity solid and the open
        // five-face shell above. A mixed container cannot inherit the solid's
        // evidence merely because it has only one SOLID descendant.
        let mut mixed = OcctKernel::new().unwrap();
        let members = mixed
            .recompute(&RecomputePlanDto {
                transaction_id: 6,
                errors: vec![],
                jobs: vec![
                    KernelJobDto::ImportStep(KernelImportStepJobDto {
                        feature_id: FeatureId(7),
                        result_body_id: BodyId(1),
                        data_base64: encode_base64(&step),
                    }),
                    KernelJobDto::ImportStep(KernelImportStepJobDto {
                        feature_id: FeatureId(8),
                        result_body_id: BodyId(2),
                        data_base64: encode_base64(open_step.as_bytes()),
                    }),
                ],
            })
            .unwrap();
        assert!(members.errors.is_empty(), "{:?}", members.errors);
        assert_eq!(members.bodies.len(), 2);
        let mixed_step = mixed.export_step(&StepExportRequest::default()).unwrap();
        let scene = imported
            .recompute(&RecomputePlanDto {
                transaction_id: 7,
                errors: vec![],
                jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                    feature_id: FeatureId(9),
                    result_body_id: BodyId(1),
                    data_base64: encode_base64(&mixed_step),
                })],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 1);
        assert_eq!(scene.bodies[0].faces.len(), 14);
        assert!(scene.bodies[0]
            .faces
            .iter()
            .any(|face| face.cylinder.is_some()));
        assert!(scene.bodies[0].faces.iter().all(|face| {
            face.outer_shell.is_none() && face.planar_inner_ring_edge_keys.is_empty()
        }));
    }

    #[test]
    fn export_quality_does_not_change_retained_mesh_or_later_exports() {
        let point = |x, y| Point3Dto { x, y, z: 0. };
        let mut cylinder = box_job(1, 1);
        if let KernelJobDto::Extrude(job) = &mut cylinder {
            job.profiles = vec![KernelProfileDto {
                profile_index: 0,
                points: (0..64)
                    .map(|i| {
                        let angle = std::f64::consts::TAU * i as f64 / 64.;
                        point(10. * angle.cos(), 10. * angle.sin())
                    })
                    .collect(),
                curves: vec![KernelCurveDto::Circle {
                    entity_id: 1,
                    center: point(0., 0.),
                    axis_point: point(10., 0.),
                    normal: Point3Dto {
                        x: 0.,
                        y: 0.,
                        z: 1.,
                    },
                }],
                holes: vec![],
            }];
        }
        let mut plan = RecomputePlanDto {
            transaction_id: 1,
            jobs: vec![cylinder],
            errors: vec![],
        };
        let mut kernel = OcctKernel::new().unwrap();
        let initial = kernel.recompute(&plan).unwrap();
        assert!(initial.errors.is_empty());
        let request = crate::section_review::SectionReviewRequest {
            body_id: BodyId(1),
            plane: crate::section_review::SectionPlane::Xy,
            offset_mm: 5.,
            probe_mm: None,
            deflection_mm: 0.01,
            include_cutaway: true,
            keep_positive: false,
        };
        let section = kernel.section_geometry(&request).unwrap();
        assert_eq!(
            section.outcome,
            crate::section_review::SectionOutcome::MaterialSection
        );
        for line in &section.section {
            for pair in line.points.windows(2) {
                let midpoint = [
                    (pair[0][0] + pair[1][0]) / 2.,
                    (pair[0][1] + pair[1][1]) / 2.,
                ];
                let radius = midpoint[0].hypot(midpoint[1]);
                assert!(
                    10. - radius <= 0.010001,
                    "Section chord must respect sampling deflection: {radius}"
                );
            }
        }
        assert!(!section.cutaway.unwrap().indices.is_empty());
        assert_eq!(kernel.recompute(&plan).unwrap(), initial);
        let fine_request = MeshExportRequest {
            linear_deflection: 0.01,
            angular_deflection: 0.05,
            ..Default::default()
        };
        let coarse_request = MeshExportRequest {
            linear_deflection: 0.6,
            angular_deflection: 0.8,
            ..Default::default()
        };
        let fine = kernel.tessellate_bodies(&fine_request).unwrap();
        assert!(fine[0].indices.len() > initial.bodies[0].indices.len());
        let repeated = kernel.recompute(&plan).unwrap();
        assert_eq!(
            repeated.bodies[0].indices.len(),
            initial.bodies[0].indices.len(),
            "manufacturing export must not replace the retained render triangulation"
        );
        assert_eq!(repeated, initial);
        assert_eq!(
            kernel.last_applied_jobs, 0,
            "export must preserve native prefix reuse"
        );
        let coarse = kernel.tessellate_bodies(&coarse_request).unwrap();
        assert!(coarse[0].indices.len() < fine[0].indices.len());
        let mut cold = OcctKernel::new().unwrap();
        cold.recompute(&plan).unwrap();
        assert_eq!(
            coarse,
            cold.tessellate_bodies(&coarse_request).unwrap(),
            "requested export quality cannot depend on earlier exports"
        );
        assert_eq!(fine, kernel.tessellate_bodies(&fine_request).unwrap());
        plan.jobs.push(box_job(2, 2));
        assert_eq!(
            kernel.recompute(&plan).unwrap(),
            OcctKernel::new().unwrap().recompute(&plan).unwrap()
        );
        assert_eq!(kernel.last_applied_jobs, 1);
    }

    #[test]
    fn support_proofs_use_exact_prefix_and_invalidate_on_edit_or_failure() {
        use limo_cad_solid::{stable_face_id, HistorySupportQuery, KernelCombineJobDto};
        let mut kernel = OcctKernel::new().unwrap();
        let mut plan = RecomputePlanDto {
            transaction_id: 1,
            jobs: vec![
                box_job(1, 1),
                box_job(2, 2),
                KernelJobDto::Combine(KernelCombineJobDto {
                    feature_id: FeatureId(3),
                    target_body_id: BodyId(1),
                    tool_body_ids: vec![BodyId(2)],
                    operation: CombineOperation::Intersect,
                    keep_tools: false,
                }),
            ],
            errors: vec![],
        };
        let query = HistorySupportQuery {
            sketch_id: FeatureId(99),
            after_feature: FeatureId(2),
            face_id: stable_face_id(BodyId(2), "face:0"),
        };
        // A previously unqueried prefix must be inspected, not inferred from
        // the current final scene or a remembered sketch basis.
        kernel.recompute(&plan).unwrap();
        let (scene, proofs) = kernel.recompute_with_supports(&plan, &[query]).unwrap();
        assert!(scene.errors.is_empty());
        assert!(scene.bodies.iter().all(|body| body.body_id != BodyId(2)));
        assert_eq!(proofs, BTreeSet::from([query.sketch_id]));
        assert_eq!(kernel.last_applied_jobs, 3);
        assert_eq!(
            kernel.recompute_with_supports(&plan, &[query]).unwrap().1,
            proofs
        );
        assert_eq!(kernel.last_applied_jobs, 0);

        // Even when the queried prefix succeeds, a failed transaction cannot
        // lend its proofs to a later commit or cached append.
        let good = plan.clone();
        plan.jobs.push(KernelJobDto::Combine(KernelCombineJobDto {
            feature_id: FeatureId(4),
            target_body_id: BodyId(1),
            tool_body_ids: vec![BodyId(999)],
            operation: CombineOperation::Join,
            keep_tools: false,
        }));
        let (failed, proofs) = kernel.recompute_with_supports(&plan, &[query]).unwrap();
        assert!(!failed.errors.is_empty());
        assert!(proofs.is_empty());
        assert!(kernel.support_cache.is_empty());
        plan = good;
        assert_eq!(
            kernel.recompute_with_supports(&plan, &[query]).unwrap().1,
            BTreeSet::from([query.sketch_id])
        );
        assert_eq!(kernel.last_applied_jobs, 3);

        plan.jobs[1] = box_job(2, 7);
        if let KernelJobDto::Combine(job) = &mut plan.jobs[2] {
            job.tool_body_ids = vec![BodyId(7)];
        }
        let (edited, proofs) = kernel.recompute_with_supports(&plan, &[query]).unwrap();
        assert!(edited.errors.is_empty());
        assert!(
            proofs.is_empty(),
            "an edited prefix must not reuse its former support"
        );
        assert_eq!(kernel.last_applied_jobs, 3);
    }

    #[test]
    fn append_replay_matches_cold_geometry_and_rebuilds_on_edit_rollback_or_failure() {
        let mut kernel = OcctKernel::new().unwrap();
        let mut plan = RecomputePlanDto {
            transaction_id: 1,
            jobs: vec![box_job(1, 1)],
            errors: vec![],
        };
        let original = kernel.recompute(&plan).unwrap();
        assert_eq!(kernel.last_applied_jobs, 1);
        plan.transaction_id += 1;
        assert_eq!(kernel.recompute(&plan).unwrap(), original);
        assert_eq!(
            kernel.last_applied_jobs, 0,
            "transaction IDs alone do not invalidate geometry"
        );
        let mut second = box_job(2, 2);
        if let KernelJobDto::Extrude(job) = &mut second {
            for profile in &mut job.profiles {
                for p in &mut profile.points {
                    p.x += 5.;
                }
            }
        }
        plan.jobs.push(second);
        assert_eq!(
            kernel.recompute(&plan).unwrap(),
            OcctKernel::new().unwrap().recompute(&plan).unwrap()
        );
        assert_eq!(kernel.last_applied_jobs, 1);
        plan.jobs
            .push(KernelJobDto::Combine(limo_cad_solid::KernelCombineJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                tool_body_ids: vec![BodyId(2)],
                operation: CombineOperation::Join,
                keep_tools: false,
            }));
        let combined = kernel.recompute(&plan).unwrap();
        assert_eq!(combined.bodies.len(), 1);
        assert_eq!(
            combined,
            OcctKernel::new().unwrap().recompute(&plan).unwrap()
        );
        assert_eq!(kernel.last_applied_jobs, 1);
        let good = plan.clone();

        plan.jobs
            .push(KernelJobDto::Combine(limo_cad_solid::KernelCombineJobDto {
                feature_id: FeatureId(4),
                target_body_id: BodyId(1),
                tool_body_ids: vec![BodyId(999)],
                operation: CombineOperation::Join,
                keep_tools: false,
            }));
        assert!(!kernel.recompute(&plan).unwrap().errors.is_empty());
        assert!(kernel.successful_jobs.is_none());
        assert_eq!(kernel.recompute(&good).unwrap(), combined);
        assert_eq!(kernel.last_applied_jobs, 3);
        plan = good;
        if let KernelJobDto::Extrude(job) = &mut plan.jobs[0] {
            job.end_offset += 2.;
        }
        let edited = kernel.recompute(&plan).unwrap();
        assert_eq!(edited, OcctKernel::new().unwrap().recompute(&plan).unwrap());
        assert_ne!(edited, combined);
        assert_eq!(kernel.last_applied_jobs, 3);
        plan.jobs.truncate(1);
        assert_eq!(
            kernel.recompute(&plan).unwrap(),
            OcctKernel::new().unwrap().recompute(&plan).unwrap()
        );
        assert_eq!(kernel.last_applied_jobs, 1);
        plan.errors.push(KernelFeatureErrorDto {
            feature_id: FeatureId(9),
            message: "missing sketch".into(),
        });
        assert!(!kernel.recompute(&plan).unwrap().errors.is_empty());
        assert!(kernel.successful_jobs.is_none());
        plan.errors.clear();
        kernel.recompute(&plan).unwrap();
        assert_eq!(kernel.last_applied_jobs, 1);
    }

    #[test]
    fn exact_projection_cache_tracks_geometry_sections_and_solved_placements() {
        use limo_cad_assembly::{ComponentId, InstanceBodyPoseDto, OccurrenceId};
        use limo_cad_sketch::DrawingViewScope;
        let mut kernel = OcctKernel::new().unwrap();
        let mut plan = RecomputePlanDto {
            transaction_id: 1,
            errors: vec![],
            jobs: vec![box_job(1, 1)],
        };
        kernel.recompute(&plan).unwrap();
        let mut request = DrawingProjectionRequest {
            scope: DrawingViewScope::Definition,
            occurrence_ids: vec![],
            resolved_occurrences: None,
            body_ids: vec![BodyId(1)],
            direction: [0., -1., 0.],
            up: [0., 0., 1.],
            include_hidden: false,
            include_tangent_edges: false,
            deflection: 0.05,
            section_plane: None,
        };
        let first = kernel.drawing_projection(&request).unwrap();
        let value = |projection: DrawingProjectionDto| serde_json::to_value(projection).unwrap();
        assert_eq!(
            value(first.clone()),
            value(kernel.drawing_projection(&request).unwrap())
        );
        kernel.recompute(&plan).unwrap();
        assert_eq!(
            value(first.clone()),
            value(kernel.drawing_projection(&request).unwrap())
        );
        assert_eq!(
            kernel
                .projection_calculations
                .load(std::sync::atomic::Ordering::Relaxed),
            1
        );
        request.section_plane = Some(crate::DrawingSectionPlaneDto {
            point: [0., 0., 0.],
            normal: [0., -1., 0.],
            depth: Some(5.),
        });
        kernel.drawing_projection(&request).unwrap();
        assert_eq!(
            kernel
                .projection_calculations
                .load(std::sync::atomic::Ordering::Relaxed),
            2
        );
        request.section_plane = None;
        request.scope = DrawingViewScope::Assembly;
        request.resolved_occurrences = Some(vec![InstanceBodyPoseDto {
            occurrence_id: OccurrenceId(1),
            component_id: ComponentId(1),
            body_id: BodyId(1),
            translation: [0.; 3],
            rotation: [0., 0., 0., 1.],
            visible: true,
        }]);
        let home = kernel.drawing_projection(&request).unwrap();
        request.resolved_occurrences.as_mut().unwrap()[0].translation[0] = 40.;
        let moved = kernel.drawing_projection(&request).unwrap();
        assert!((moved.bounds[0] - home.bounds[0]).abs() > 39.);
        assert_eq!(
            kernel
                .projection_calculations
                .load(std::sync::atomic::Ordering::Relaxed),
            4
        );
        if let KernelJobDto::Extrude(job) = &mut plan.jobs[0] {
            job.end_offset += 7.;
        }
        kernel.recompute(&plan).unwrap();
        assert!(kernel.projection_cache.lock().unwrap().is_empty());
        let edited = kernel.drawing_projection(&request).unwrap();
        let mut cold = OcctKernel::new().unwrap();
        cold.recompute(&plan).unwrap();
        assert_eq!(
            value(edited),
            value(cold.drawing_projection(&request).unwrap())
        );
        for index in 0..20 {
            request.deflection = 0.01 + index as f64 * 0.01;
            kernel.drawing_projection(&request).unwrap();
        }
        assert!(kernel.projection_cache.lock().unwrap().len() <= 16);
        let retained_points: usize = kernel
            .projection_cache
            .lock()
            .unwrap()
            .iter()
            .flat_map(|(_, p)| p.visible.iter().chain(&p.hidden).chain(&p.section))
            .map(|line| line.points.len())
            .sum();
        assert!(retained_points <= 500_000);
        plan.errors.push(KernelFeatureErrorDto {
            feature_id: limo_cad_core::FeatureId(2),
            message: "missing sketch".into(),
        });
        kernel.recompute(&plan).unwrap();
        assert!(kernel.projection_cache.lock().unwrap().is_empty());
    }

    #[test]
    fn chamfer_face_boundaries_and_cones_survive_native_transport() {
        let mut kernel = OcctKernel::new().unwrap();
        let base = RecomputePlanDto {
            transaction_id: 1,
            errors: Vec::new(),
            jobs: vec![box_job(1, 1)],
        };
        let scene = kernel.recompute(&base).unwrap();
        let upper = scene.bodies[0]
            .edges
            .iter()
            .filter(|e| e.points.iter().all(|p| (p.z - 10.).abs() < 1e-7))
            .map(|e| e.key.clone())
            .collect::<Vec<_>>();
        assert_eq!(upper.len(), 4);
        let mut jobs = base.jobs;
        jobs.push(KernelJobDto::Chamfer(KernelChamferJobDto {
            feature_id: FeatureId(2),
            target_body_id: BodyId(1),
            edge_keys: upper,
            edge_marks: Vec::new(),
            distance: 0.5,
            angle_deg: None,
            tangent_chain: false,
        }));
        jobs.push(KernelJobDto::Hole(KernelHoleJobDto {
            feature_id: FeatureId(3),
            target_body_id: BodyId(1),
            center: Point3Dto {
                x: 0.,
                y: 0.,
                z: 10.,
            },
            direction: Point3Dto {
                x: 0.,
                y: 0.,
                z: -1.,
            },
            diameter: 4.,
            extent: HoleExtent::Distance { depth: 5. },
            style: HoleStyle::Simple,
            counterbore_diameter: 0.,
            counterbore_depth: 0.,
            countersink_diameter: 5.,
            countersink_angle_deg: 90.,
            bottom_style: HoleBottomStyle::Flat,
            drill_point_angle_deg: 118.,
            thread: None,
        }));
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: jobs.clone(),
            })
            .unwrap();
        let rim = scene.bodies[0]
            .edges
            .iter()
            .find(|e| {
                e.circle.is_some_and(|c| c.closed)
                    && e.points.iter().all(|p| (p.z - 10.).abs() < 1e-7)
            })
            .unwrap()
            .key
            .clone();
        jobs.push(KernelJobDto::Chamfer(KernelChamferJobDto {
            feature_id: FeatureId(4),
            target_body_id: BodyId(1),
            edge_keys: vec![rim],
            edge_marks: Vec::new(),
            distance: 0.5,
            angle_deg: None,
            tangent_chain: false,
        }));
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 3,
                errors: Vec::new(),
                jobs,
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = &scene.bodies[0];
        assert!(body.faces.iter().all(|f| {
            !f.edge_keys.is_empty()
                && f.edge_keys
                    .iter()
                    .all(|k| body.edges.iter().any(|e| &e.key == k))
        }));
        let top = body
            .faces
            .iter()
            .find(|f| {
                f.plane
                    .is_some_and(|p| p.normal[2] > 0.999 && (p.origin[2] - 10.).abs() < 1e-7)
            })
            .unwrap();
        assert_eq!(top.edge_keys.len(), 5, "four outer edges plus one hole rim");
        assert_eq!(
            body.faces
                .iter()
                .filter(|f| f
                    .plane
                    .is_some_and(
                        |p| (p.normal[2].abs() - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-7
                    ))
                .count(),
            4
        );
        let cones = body.faces.iter().filter_map(|f| f.cone).collect::<Vec<_>>();
        let cone = cones
            .iter()
            .find(|c| (c.semi_angle.abs() - std::f64::consts::FRAC_PI_4).abs() < 1e-7)
            .unwrap_or_else(|| panic!("missing 45-degree countersink in {cones:?}"));
        assert!((cone.axis.z.abs() - 1.).abs() < 1e-7);
        assert!((cone.semi_angle.abs() - std::f64::consts::FRAC_PI_4).abs() < 1e-7);
    }

    #[test]
    fn countersink_overlap_keeps_the_requested_angle_and_opening_size() {
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![
                    box_job(1, 1),
                    KernelJobDto::Hole(KernelHoleJobDto {
                        feature_id: FeatureId(2),
                        target_body_id: BodyId(1),
                        center: Point3Dto {
                            x: 0.,
                            y: 0.,
                            z: 10.,
                        },
                        direction: Point3Dto {
                            x: 0.,
                            y: 0.,
                            z: -1.,
                        },
                        diameter: 4.,
                        extent: HoleExtent::Distance { depth: 5. },
                        style: HoleStyle::Countersink,
                        counterbore_diameter: 0.,
                        counterbore_depth: 0.,
                        countersink_diameter: 5.,
                        countersink_angle_deg: 90.,
                        bottom_style: HoleBottomStyle::Flat,
                        drill_point_angle_deg: 118.,
                        thread: None,
                    }),
                ],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = &scene.bodies[0];
        let cone = body.faces.iter().find_map(|f| f.cone).unwrap();
        assert!((cone.semi_angle.abs() - std::f64::consts::FRAC_PI_4).abs() < 1e-7);
        let upper = body
            .edges
            .iter()
            .filter_map(|e| e.circle)
            .find(|c| (c.center.z - 10.).abs() < 1e-7)
            .unwrap();
        assert!((upper.radius - 2.5).abs() < 1e-7);
    }

    #[test]
    fn exact_hlr_projects_a_box_to_vector_edges() {
        let mut kernel = OcctKernel::new().unwrap();
        kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![box_job(1, 1)],
            })
            .unwrap();
        let projection = kernel
            .drawing_projection(&DrawingProjectionRequest {
                scope: Default::default(),
                occurrence_ids: vec![],
                resolved_occurrences: None,
                body_ids: vec![BodyId(1)],
                direction: [0.0, 0.0, 1.0],
                up: [0.0, 1.0, 0.0],
                include_hidden: true,
                include_tangent_edges: false,
                deflection: 0.05,
                section_plane: None,
            })
            .unwrap();
        assert!(projection.visible.len() >= 4);
        assert!((projection.bounds[0] + 10.0).abs() < 1.0e-6);
        assert!((projection.bounds[1] + 10.0).abs() < 1.0e-6);
        assert!((projection.bounds[2] - 10.0).abs() < 1.0e-6);
        assert!((projection.bounds[3] - 10.0).abs() < 1.0e-6);
    }

    #[test]
    fn measure_clearance_rejects_disjoint_native_containment_shortcuts() {
        let probe = ffi::clearance_regression_probe().unwrap();
        let expected = (28.0_f64.powi(2) + 18.0_f64.powi(2) + 3.0_f64.powi(2)).sqrt();
        for (label, result, point_a, point_b) in [
            (
                "reversed",
                probe.measure_reversed_disjoint,
                [30., 20., 5.],
                [2., 2., 2.],
            ),
            (
                "swapped",
                probe.measure_swapped_disjoint,
                [2., 2., 2.],
                [30., 20., 5.],
            ),
        ] {
            println!(
                "Measure {label}: distance={} witnesses={:?}/{:?}",
                result.distance, result.point_a, result.point_b
            );
            assert_ne!(result.flags & 1, 0);
            assert!(
                (result.distance - expected).abs() < 1.0e-7,
                "Measure {label}: {} differs from analytic {expected}",
                result.distance
            );
            for axis in 0..3 {
                assert!((result.point_a[axis] - point_a[axis]).abs() < 1.0e-7);
                assert!((result.point_b[axis] - point_b[axis]).abs() < 1.0e-7);
            }
        }
    }

    #[test]
    fn exact_clearance_rejects_disjoint_native_containment_shortcuts() {
        let probe = ffi::clearance_regression_probe().unwrap();
        // The reversed primitive intentionally has complement material in OCCT.
        // Its actual raw shortcut is a finite-CAD-boundary regression witness,
        // not an attribution of the separately reported imported STEP anomaly.
        assert!(probe.legacy_inner_solution);
        assert_eq!(probe.legacy_minimum_clearance_mm, 0.0);
        assert_eq!(probe.legacy_point_a, probe.legacy_point_b);
        println!(
            "synthetic raw InnerSolution={} clearance={} witnesses={:?}/{:?}",
            probe.legacy_inner_solution,
            probe.legacy_minimum_clearance_mm,
            probe.legacy_point_a,
            probe.legacy_point_b
        );

        let points = |result: &ffi::FfiInterferenceResult| {
            (
                [
                    result.closest_point_a_x,
                    result.closest_point_a_y,
                    result.closest_point_a_z,
                ],
                [
                    result.closest_point_b_x,
                    result.closest_point_b_y,
                    result.closest_point_b_z,
                ],
            )
        };
        let assert_point = |actual: [f64; 3], expected: [f64; 3]| {
            for axis in 0..3 {
                assert!(
                    (actual[axis] - expected[axis]).abs() < 1.0e-7,
                    "point {actual:?} differs from analytic {expected:?}"
                );
            }
        };
        // A 90-degree native location puts the reversed 10 mm box at
        // [30,40] x [20,30] x [5,15]; the other box occupies [0,2]^3.
        let analytic_clearance = (28.0_f64.powi(2) + 18.0_f64.powi(2) + 3.0_f64.powi(2)).sqrt();
        for (label, result, expected_a, expected_b) in [
            (
                "reversed placed solid",
                &probe.reversed_disjoint,
                [30.0, 20.0, 5.0],
                [2.0, 2.0, 2.0],
            ),
            (
                "swapped placed solid",
                &probe.swapped_disjoint,
                [2.0, 2.0, 2.0],
                [30.0, 20.0, 5.0],
            ),
        ] {
            assert!(
                (result.minimum_clearance_mm - analytic_clearance).abs() < 1.0e-7,
                "{label}: clearance {} differs from {analytic_clearance}",
                result.minimum_clearance_mm
            );
            assert!(result.overlap_volume_mm3.abs() < 1.0e-7);
            let interfering = result.overlap_volume_mm3 > 1.0e-7;
            assert!(!interfering, "{label} must not interfere");
            let (point_a, point_b) = points(result);
            assert_point(point_a, expected_a);
            assert_point(point_b, expected_b);
            println!(
                "{label}: clearance={} volume={} witnesses={point_a:?}/{point_b:?}",
                result.minimum_clearance_mm, result.overlap_volume_mm3
            );
        }
        for (label, result, expected_volume) in [
            ("contact", &probe.contact, 0.0),
            ("contained", &probe.contained, 8.0),
            ("partial overlap", &probe.partial_overlap, 1.0),
        ] {
            assert!(result.minimum_clearance_mm.abs() < 1.0e-7, "{label}");
            assert!(
                (result.overlap_volume_mm3 - expected_volume).abs() < 1.0e-7,
                "{label}"
            );
            let (point_a, point_b) = points(result);
            assert!(
                point_a.into_iter().chain(point_b).all(f64::is_finite),
                "{label}"
            );
        }
        // A compound's envelope encloses the query box, but neither native
        // member does. A box-bound approximation would incorrectly return zero.
        assert!(
            (probe.overlapping_envelopes.minimum_clearance_mm - 27.0_f64.sqrt()).abs() < 1.0e-7
        );
        assert!(probe.overlapping_envelopes.overlap_volume_mm3.abs() < 1.0e-7);
        let (point_a, point_b) = points(&probe.overlapping_envelopes);
        let close_to = |point: [f64; 3], expected: [f64; 3]| {
            point
                .into_iter()
                .zip(expected)
                .all(|(a, b)| (a - b).abs() < 1.0e-7)
        };
        assert!(
            close_to(point_a, [2.0, 2.0, 2.0]) || close_to(point_a, [10.0, 10.0, 10.0]),
            "compound witness must lie on an actual member: {point_a:?}"
        );
        assert!(
            close_to(point_b, [5.0, 5.0, 5.0]) || close_to(point_b, [7.0, 7.0, 7.0]),
            "query witness must lie on its native boundary: {point_b:?}"
        );
        let compound_witness_distance = point_a
            .into_iter()
            .zip(point_b)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            (compound_witness_distance - probe.overlapping_envelopes.minimum_clearance_mm).abs()
                < 1.0e-7,
            "compound witnesses must describe the reported native clearance"
        );

        // Optional read-only local evidence in this SAME case. The private
        // component is never bundled or published, and ordinary CI exercises
        // the synthetic native regression above without requiring private data.
        let Some(step_path) = std::env::var_os("LIMO_CAD_NATIVE_DISTANCE_REPRO_STEP") else {
            println!("authenticated local STEP probe not requested");
            return;
        };
        let step = std::fs::read(&step_path).unwrap();
        let source_hash = limo_cad_export::slicer_verification::sha256(&step);
        assert_eq!(
            source_hash, "05cf085685dee6425f67409a4ea9853b36afd9ca05345e350b631f94164f2125",
            "local probe must use the authenticated reported STEP"
        );
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![
                    KernelJobDto::ImportStep(KernelImportStepJobDto {
                        feature_id: FeatureId(1),
                        result_body_id: BodyId(1),
                        data_base64: encode_base64(&step),
                    }),
                    KernelJobDto::Extrude(KernelExtrudeJobDto {
                        require_single_solid: false,
                        feature_id: FeatureId(2),
                        operation: ExtrudeOperation::NewBody,
                        source_face: None,
                        profiles: vec![rectangle_profile(0, 4.4, 15.6, 57.2, 62.8)],
                        normal: Point3Dto {
                            x: 0.0,
                            y: 0.0,
                            z: 1.0,
                        },
                        start_offset: 9.9,
                        end_offset: 153.1,
                        taper_angle_deg: 0.0,
                        target_body_ids: Vec::new(),
                        result_body_ids: vec![BodyId(2)],
                    }),
                ],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 2);
        let native_identities = kernel.body_geometry_identities().unwrap();
        let identity = |body_id| PlacedBodyQueryDto {
            body_id: BodyId(body_id),
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
        };
        let result = kernel.exact_interference(identity(2), identity(1)).unwrap();
        // Retained independent native enclosure/prism query proved this lower
        // bound, not the screw's exact clearance. Keep the two distinct.
        assert!(result.minimum_clearance_mm >= 148.2038368765174 - 1.0e-6);
        assert!(result.overlap_volume_mm3.abs() < 1.0e-7);
        let interfering = result.overlap_volume_mm3 > 1.0e-7;
        assert!(!interfering);
        let witness_distance = result
            .closest_point_a
            .into_iter()
            .zip(result.closest_point_b)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((witness_distance - result.minimum_clearance_mm).abs() < 1.0e-6);
        for (point, min, max) in [
            (
                result.closest_point_a,
                [4.4, 57.2, 9.9],
                [15.6, 62.8, 153.1],
            ),
            (
                result.closest_point_b,
                [45.772299194335936, -98.29999694824218, 119.0999969482422],
                [53.5723014831543, -87.9, 126.9000030517578],
            ),
        ] {
            for axis in 0..3 {
                assert!(point[axis].is_finite());
                assert!(point[axis] >= min[axis] - 1.0e-6 && point[axis] <= max[axis] + 1.0e-6);
            }
        }
        assert_eq!(
            kernel.body_geometry_identities().unwrap(),
            native_identities
        );
        assert_eq!(std::fs::read(&step_path).unwrap(), step);
        println!(
            "authenticated local STEP {source_hash}: clearance={} volume={} witnesses={:?}/{:?}",
            result.minimum_clearance_mm,
            result.overlap_volume_mm3,
            result.closest_point_a,
            result.closest_point_b
        );
    }

    #[test]
    fn exact_interference_uses_placed_retained_breps() {
        let mut kernel = OcctKernel::new().unwrap();
        kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![box_job(1, 1), box_job(2, 2)],
            })
            .unwrap();
        let identity = |body_id| PlacedBodyQueryDto {
            body_id: BodyId(body_id),
            translation: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        };

        let separated = kernel
            .exact_interference(
                identity(1),
                PlacedBodyQueryDto {
                    translation: [22.0, 0.0, 0.0],
                    ..identity(2)
                },
            )
            .unwrap();
        assert!((separated.minimum_clearance_mm - 2.0).abs() < 1.0e-7);
        assert!(separated.overlap_volume_mm3.abs() < 1.0e-7);

        let overlapping = kernel
            .exact_interference(
                identity(1),
                PlacedBodyQueryDto {
                    translation: [15.0, 0.0, 0.0],
                    ..identity(2)
                },
            )
            .unwrap();
        assert!(overlapping.minimum_clearance_mm.abs() < 1.0e-7);
        assert!((overlapping.overlap_volume_mm3 - 1_000.0).abs() < 1.0e-5);
    }

    #[test]
    fn exact_section_hlr_clips_the_retained_half_space_and_depth_slab() {
        let mut kernel = OcctKernel::new().unwrap();
        kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![box_job(1, 1)],
            })
            .unwrap();

        let request = |depth| DrawingProjectionRequest {
            scope: Default::default(),
            occurrence_ids: vec![],
            resolved_occurrences: None,
            body_ids: vec![BodyId(1)],
            direction: [0.0, 0.0, 1.0],
            up: [0.0, 1.0, 0.0],
            include_hidden: true,
            include_tangent_edges: false,
            deflection: 0.05,
            section_plane: Some(crate::DrawingSectionPlaneDto {
                point: [0.0, 0.0, 5.0],
                normal: [1.0, 0.0, 0.0],
                depth,
            }),
        };

        let full = kernel.drawing_projection(&request(None)).unwrap();
        assert!(!full.visible.is_empty());
        assert!(!full.section.is_empty());
        assert!((full.bounds[0] + 10.0).abs() < 1.0e-6);
        assert!(full.bounds[2].abs() < 1.0e-6);

        let depth = kernel.drawing_projection(&request(Some(4.0))).unwrap();
        assert!(!depth.visible.is_empty());
        assert!(!depth.section.is_empty());
        assert!((depth.bounds[0] + 4.0).abs() < 1.0e-6);
        assert!(depth.bounds[2].abs() < 1.0e-6);

        let error = kernel.drawing_projection(&request(Some(0.0))).unwrap_err();
        assert!(error.to_string().contains("section depth"));

        let mut invalid = request(None);
        invalid.deflection = f64::NAN;
        let error = kernel.drawing_projection(&invalid).unwrap_err();
        assert!(error.to_string().contains("deflection"));

        let mut invalid = request(None);
        invalid.section_plane.as_mut().unwrap().normal = [0.0; 3];
        let error = kernel.drawing_projection(&invalid).unwrap_err();
        assert!(error.to_string().contains("section plane"));
    }

    #[test]
    fn occt_imports_an_exported_step_as_a_recomputable_body() {
        let mut source_kernel = OcctKernel::new().unwrap();
        let source_scene = source_kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![box_job(1, 1)],
            })
            .unwrap();
        assert!(source_scene.errors.is_empty());
        let step = source_kernel
            .export_step(&StepExportRequest::default())
            .unwrap();

        let mut imported_kernel = OcctKernel::new().unwrap();
        let imported_scene = imported_kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: vec![KernelJobDto::ImportStep(KernelImportStepJobDto {
                    feature_id: FeatureId(2),
                    result_body_id: BodyId(7),
                    data_base64: encode_base64(&step),
                })],
            })
            .unwrap();

        assert!(imported_scene.errors.is_empty());
        assert_eq!(imported_scene.bodies.len(), 1);
        assert_eq!(imported_scene.bodies[0].body_id, BodyId(7));
        assert!(!imported_scene.bodies[0].positions.is_empty());
        let reexported = imported_kernel
            .export_step(&StepExportRequest::default())
            .unwrap();
        assert!(reexported.starts_with(b"ISO-10303-21;"));
    }

    #[test]
    fn occt_joins_adjacent_extrude_profiles_without_an_existing_target() {
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![KernelJobDto::Extrude(KernelExtrudeJobDto {
                    require_single_solid: false,
                    feature_id: FeatureId(2),
                    operation: ExtrudeOperation::Join,
                    source_face: None,
                    profiles: vec![
                        rectangle_profile(0, -10.0, 0.0, -5.0, 5.0),
                        rectangle_profile(1, 0.0, 10.0, -5.0, 5.0),
                    ],
                    normal: Point3Dto {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    start_offset: 0.0,
                    end_offset: 10.0,
                    taper_angle_deg: 0.0,
                    target_body_ids: Vec::new(),
                    result_body_ids: vec![BodyId(1)],
                })],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 1);
        assert_eq!(
            scene.bodies[0].faces.len(),
            6,
            "same-domain cap and wall faces should be unified"
        );
        assert_eq!(
            scene.bodies[0].edges.len(),
            12,
            "the shared profile boundary must not survive as a seam"
        );
        assert!(scene.bodies[0].edges.iter().all(|edge| edge.refinable));
    }

    #[test]
    fn occt_combine_join_unifies_coplanar_faces_and_removes_the_seam() {
        let new_body = |feature_id, body_id, profile| {
            KernelJobDto::Extrude(KernelExtrudeJobDto {
                require_single_solid: false,
                feature_id: FeatureId(feature_id),
                operation: ExtrudeOperation::NewBody,
                source_face: None,
                profiles: vec![profile],
                normal: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                start_offset: 0.0,
                end_offset: 10.0,
                taper_angle_deg: 0.0,
                target_body_ids: Vec::new(),
                result_body_ids: vec![BodyId(body_id)],
            })
        };
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![
                    new_body(1, 1, rectangle_profile(0, -10.0, 0.0, -5.0, 5.0)),
                    new_body(2, 2, rectangle_profile(0, 0.0, 10.0, -5.0, 5.0)),
                    KernelJobDto::Combine(KernelCombineJobDto {
                        feature_id: FeatureId(3),
                        target_body_id: BodyId(1),
                        tool_body_ids: vec![BodyId(2)],
                        operation: CombineOperation::Join,
                        keep_tools: false,
                    }),
                ],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 1);
        assert_eq!(scene.bodies[0].body_id, BodyId(1));
        assert_eq!(scene.bodies[0].faces.len(), 6);
        assert_eq!(scene.bodies[0].edges.len(), 12);
        assert!(scene.bodies[0].edges.iter().all(|edge| edge.refinable));
    }

    #[test]
    fn occt_extrudes_one_analytic_arc_into_one_curved_face() {
        let p = |x, y| Point3Dto { x, y, z: 0.0 };
        let profile = KernelProfileDto {
            profile_index: 0,

            points: vec![
                p(-10.0, 0.0),
                p(10.0, 0.0),
                p(7.071, 7.071),
                p(0.0, 10.0),
                p(-7.071, 7.071),
            ],
            curves: vec![
                KernelCurveDto::Line {
                    entity_id: 1,
                    start: p(-10.0, 0.0),
                    end: p(10.0, 0.0),
                },
                KernelCurveDto::Arc {
                    entity_id: 2,
                    start: p(10.0, 0.0),
                    mid: p(0.0, 10.0),
                    end: p(-10.0, 0.0),
                },
            ],
            holes: Vec::new(),
        };
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![KernelJobDto::Extrude(KernelExtrudeJobDto {
                    require_single_solid: false,
                    feature_id: FeatureId(2),
                    operation: ExtrudeOperation::NewBody,
                    source_face: None,
                    profiles: vec![profile],
                    normal: Point3Dto {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    start_offset: 0.0,
                    end_offset: 5.0,
                    taper_angle_deg: 0.0,
                    target_body_ids: Vec::new(),
                    result_body_ids: vec![BodyId(1)],
                })],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = &scene.bodies[0];
        assert_eq!(body.faces.len(), 4, "caps + line side + one arc side");
        assert_eq!(
            body.faces
                .iter()
                .filter(|face| face.plane.is_none())
                .count(),
            1,
            "the analytic arc must create one cylindrical face"
        );
        assert_eq!(
            body.edges.len(),
            6,
            "two profile edges at each cap + uprights"
        );

        let curved_face = body.faces.iter().find(|face| face.plane.is_none()).unwrap();
        let first = curved_face.first_index as usize;
        let last = first + curved_face.index_count as usize;
        let mut curved_normals = body.indices[first..last]
            .iter()
            .map(|index| {
                let offset = *index as usize * 3;
                (
                    (body.normals[offset] * 100.0).round() as i32,
                    (body.normals[offset + 1] * 100.0).round() as i32,
                    (body.normals[offset + 2] * 100.0).round() as i32,
                )
            })
            .collect::<Vec<_>>();
        curved_normals.sort_unstable();
        curved_normals.dedup();
        assert!(
            curved_normals.len() > 3,
            "the curved face should use varying vertex normals instead of flat facets"
        );

        let step =
            String::from_utf8(kernel.export_step(&StepExportRequest::default()).unwrap()).unwrap();
        assert!(step.contains("CYLINDRICAL_SURFACE"));
    }

    #[test]
    fn occt_extrudes_nested_profile_as_one_body_with_a_real_hole() {
        let mut outer = square(0.0, 20.0);
        let mut inner = square(0.0, 6.0);
        inner.profile_index = 1;
        outer.holes.push(inner);

        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![KernelJobDto::Extrude(KernelExtrudeJobDto {
                    require_single_solid: false,
                    feature_id: FeatureId(2),
                    operation: ExtrudeOperation::NewBody,
                    source_face: None,
                    profiles: vec![outer],
                    normal: Point3Dto {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    start_offset: 0.0,
                    end_offset: 10.0,
                    taper_angle_deg: 0.0,
                    target_body_ids: Vec::new(),
                    result_body_ids: vec![BodyId(1)],
                })],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 1);
        assert_eq!(scene.bodies[0].faces.len(), 10, "two caps plus eight walls");
        assert_eq!(scene.bodies[0].edges.len(), 24);
        let body = &scene.bodies[0];
        for face in body
            .faces
            .iter()
            .filter(|face| face.plane.is_some_and(|basis| basis.normal[2].abs() > 0.9))
        {
            let begin = face.first_index as usize;
            let end = begin + face.index_count as usize;
            for triangle in body.indices[begin..end].as_chunks::<3>().0 {
                let centroid = triangle.iter().fold([0.0f64; 3], |mut sum, index| {
                    let offset = *index as usize * 3;
                    sum[0] += body.positions[offset] as f64 / 3.0;
                    sum[1] += body.positions[offset + 1] as f64 / 3.0;
                    sum[2] += body.positions[offset + 2] as f64 / 3.0;
                    sum
                });
                assert!(
                    centroid[0].abs() >= 5.5 || centroid[1].abs() >= 5.5,
                    "a cap triangle filled the intended inner void at {centroid:?}"
                );
            }
        }
    }

    #[test]
    fn occt_extrudes_an_arch_profile_with_an_analytic_circular_hole() {
        let p = |x, y| Point3Dto { x, y, z: 0.0 };
        let mut outer = KernelProfileDto {
            profile_index: 0,
            points: vec![
                p(-10.0, 0.0),
                p(10.0, 0.0),
                p(10.0, 30.0),
                p(0.0, 40.0),
                p(-10.0, 30.0),
            ],
            curves: vec![
                KernelCurveDto::Line {
                    entity_id: 1,
                    start: p(-10.0, 0.0),
                    end: p(10.0, 0.0),
                },
                KernelCurveDto::Line {
                    entity_id: 2,
                    start: p(10.0, 0.0),
                    end: p(10.0, 30.0),
                },
                KernelCurveDto::Arc {
                    entity_id: 3,
                    start: p(10.0, 30.0),
                    mid: p(0.0, 40.0),
                    end: p(-10.0, 30.0),
                },
                KernelCurveDto::Line {
                    entity_id: 4,
                    start: p(-10.0, 30.0),
                    end: p(-10.0, 0.0),
                },
            ],
            holes: Vec::new(),
        };
        outer.holes.push(KernelProfileDto {
            profile_index: 1,
            points: (0..64)
                .map(|index| {
                    let angle = std::f64::consts::TAU * index as f64 / 64.0;
                    p(5.0 * angle.cos(), 30.0 + 5.0 * angle.sin())
                })
                .collect(),
            curves: vec![KernelCurveDto::Circle {
                entity_id: 5,
                center: p(0.0, 30.0),
                axis_point: p(5.0, 30.0),
                normal: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            }],
            holes: Vec::new(),
        });

        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![KernelJobDto::Extrude(KernelExtrudeJobDto {
                    require_single_solid: false,
                    feature_id: FeatureId(2),
                    operation: ExtrudeOperation::NewBody,
                    source_face: None,
                    profiles: vec![outer],
                    normal: Point3Dto {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    start_offset: 0.0,
                    end_offset: 10.0,
                    taper_angle_deg: 0.0,
                    target_body_ids: Vec::new(),
                    result_body_ids: vec![BodyId(1)],
                })],
            })
            .unwrap();

        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 1);
        assert!(scene.bodies[0].faces.iter().any(|face| {
            face.cylinder
                .is_some_and(|cylinder| (cylinder.radius - 5.0).abs() < 1e-6)
        }));

        // The semicircle joins its vertical sides tangentially. Preserve the
        // analytic domain, including the circular void, through refinement.
        let pose = || PlacedBodyQueryDto {
            body_id: BodyId(1),
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
        };
        let volume = kernel
            .exact_interference(pose(), pose())
            .unwrap()
            .overlap_volume_mm3;
        let expected_volume = (600.0 + 25.0 * std::f64::consts::PI) * 10.0;
        assert!(
            (volume - expected_volume).abs() < 1e-5,
            "tangent arch volume {volume}, expected {expected_volume}"
        );
        // Production export enforces directed mesh closure and requested
        // source precision; a successful display mesh alone is insufficient.
        for request in [
            MeshExportRequest::default(),
            MeshExportRequest {
                linear_deflection: 0.0375,
                angular_deflection: 0.175,
                ..Default::default()
            },
        ] {
            let exported = kernel.export_3mf(&request, &[]);
            assert!(
                exported.is_ok(),
                "tangent arch export at linear/angular deflection {}/{}: {exported:?}",
                request.linear_deflection,
                request.angular_deflection
            );
        }
    }

    #[test]
    fn occt_exposes_exact_cylinder_and_both_countersink_rims() {
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: vec![
                    box_job(2, 1),
                    KernelJobDto::Hole(KernelHoleJobDto {
                        feature_id: FeatureId(3),
                        target_body_id: BodyId(1),
                        center: Point3Dto {
                            x: 0.0,
                            y: 0.0,
                            z: 10.0,
                        },
                        direction: Point3Dto {
                            x: 0.0,
                            y: 0.0,
                            z: -1.0,
                        },
                        diameter: 4.0,
                        extent: HoleExtent::ThroughAll,
                        style: HoleStyle::Countersink,
                        counterbore_diameter: 0.0,
                        counterbore_depth: 0.0,
                        countersink_diameter: 8.0,
                        countersink_angle_deg: 90.0,
                        bottom_style: HoleBottomStyle::Flat,
                        drill_point_angle_deg: 118.0,
                        thread: None,
                    }),
                ],
            })
            .unwrap();

        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let wall = scene.bodies[0]
            .faces
            .iter()
            .find(|face| face.cylinder.is_some())
            .expect("the through-hole wall must retain its exact OCCT cylinder");
        let cylinder = wall.cylinder.as_ref().unwrap();
        assert_eq!(
            wall.linear_seam_edge_keys.len(),
            1,
            "full cylindrical wall has one exact linear seam"
        );
        let seam = &wall.linear_seam_edge_keys[0];
        assert!(wall.edge_keys.contains(seam));
        let seam_edge = scene.bodies[0]
            .edges
            .iter()
            .find(|edge| &edge.key == seam)
            .unwrap();
        assert!(
            seam_edge.circle.is_none(),
            "circular rims are not linear seams"
        );
        assert!(
            scene.bodies[0]
                .faces
                .iter()
                .filter(|face| face.plane.is_some())
                .all(|face| face.linear_seam_edge_keys.is_empty()),
            "ordinary planar boundary lines are not seams"
        );
        assert!((cylinder.radius - 2.0).abs() < 1e-8);
        assert!((cylinder.axis.x.abs() + cylinder.axis.y.abs()) < 1e-8);
        assert!((cylinder.axis.z.abs() - 1.0).abs() < 1e-8);
        assert!((cylinder.reference.x.hypot(cylinder.reference.y) - 1.0).abs() < 1e-8);

        let mut closed_radii = scene.bodies[0]
            .edges
            .iter()
            .filter_map(|edge| edge.circle.filter(|circle| circle.closed))
            .map(|circle| circle.radius)
            .collect::<Vec<_>>();
        closed_radii.sort_by(f64::total_cmp);
        assert!(
            closed_radii
                .iter()
                .any(|radius| (*radius - 2.0).abs() < 1e-8),
            "the inner hole rim must remain an exact selectable OCCT circle: {closed_radii:?}"
        );
        assert!(
            closed_radii
                .iter()
                .any(|radius| (*radius - 4.0).abs() < 2e-4),
            "the outer countersink rim must remain an exact selectable OCCT circle: {closed_radii:?}"
        );
    }

    #[test]
    fn occt_exact_planar_face_extrude_preserves_inner_boundary_wires() {
        let mut outer = square(0.0, 20.0);
        let mut inner = square(0.0, 6.0);
        inner.profile_index = 1;
        outer.holes.push(inner);
        let base_job = KernelJobDto::Extrude(KernelExtrudeJobDto {
            require_single_solid: false,
            feature_id: FeatureId(2),
            operation: ExtrudeOperation::NewBody,
            source_face: None,
            profiles: vec![outer],
            normal: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            start_offset: 0.0,
            end_offset: 10.0,
            taper_angle_deg: 0.0,
            target_body_ids: Vec::new(),
            result_body_ids: vec![BodyId(1)],
        });

        let mut kernel = OcctKernel::new().unwrap();
        let base_scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![base_job.clone()],
            })
            .unwrap();
        let source = base_scene.bodies[0]
            .faces
            .iter()
            .find(|face| {
                face.plane
                    .is_some_and(|basis| basis.normal[2] > 0.9 && basis.origin[2] > 9.0)
            })
            .expect("hollow body should expose a planar top face");
        let basis = source.plane.unwrap();
        let signature = source.signature.expect("planar face signature");
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: vec![
                    base_job.clone(),
                    KernelJobDto::Extrude(KernelExtrudeJobDto {
                        require_single_solid: false,
                        feature_id: FeatureId(3),
                        operation: ExtrudeOperation::NewBody,
                        source_face: Some(KernelPlanarFaceSourceDto {
                            body_id: BodyId(1),
                            face_id: FaceId(42),

                            face_key: "face:999".to_string(),
                            signature,
                        }),
                        profiles: Vec::new(),
                        normal: basis.normal.into(),
                        start_offset: 0.0,
                        end_offset: 5.0,
                        taper_angle_deg: 0.0,
                        target_body_ids: Vec::new(),
                        result_body_ids: vec![BodyId(2)],
                    }),
                ],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = scene
            .bodies
            .iter()
            .find(|body| body.body_id == BodyId(2))
            .expect("exact-face Extrude should create its reserved body");
        assert_eq!(body.faces.len(), 10, "two annular caps plus eight walls");
        for face in body
            .faces
            .iter()
            .filter(|face| face.plane.is_some_and(|plane| plane.normal[2].abs() > 0.9))
        {
            let begin = face.first_index as usize;
            let end = begin + face.index_count as usize;
            for triangle in body.indices[begin..end].as_chunks::<3>().0 {
                let centroid = triangle.iter().fold([0.0f64; 2], |mut sum, index| {
                    let offset = *index as usize * 3;
                    sum[0] += body.positions[offset] as f64 / 3.0;
                    sum[1] += body.positions[offset + 1] as f64 / 3.0;
                    sum
                });
                assert!(
                    centroid[0].abs() >= 5.5 || centroid[1].abs() >= 5.5,
                    "exact-face cap filled its inner wire at {centroid:?}"
                );
            }
        }

        let mut changed_signature = signature;
        changed_signature.centroid.x += 1.0;
        let broken_reference = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 3,
                errors: Vec::new(),
                jobs: vec![
                    base_job,
                    KernelJobDto::Extrude(KernelExtrudeJobDto {
                        require_single_solid: false,
                        feature_id: FeatureId(3),
                        operation: ExtrudeOperation::NewBody,
                        source_face: Some(KernelPlanarFaceSourceDto {
                            body_id: BodyId(1),
                            face_id: FaceId(42),
                            face_key: source.key.clone(),
                            signature: changed_signature,
                        }),
                        profiles: Vec::new(),
                        normal: basis.normal.into(),
                        start_offset: 0.0,
                        end_offset: 5.0,
                        taper_angle_deg: 0.0,
                        target_body_ids: Vec::new(),
                        result_body_ids: vec![BodyId(2)],
                    }),
                ],
            })
            .unwrap();
        assert_eq!(broken_reference.errors.len(), 1);
        assert_eq!(broken_reference.errors[0].feature_id, FeatureId(3));
        assert!(
            broken_reference.errors[0]
                .message
                .contains("source face changed or no longer exists"),
            "unexpected broken-reference diagnostic: {:?}",
            broken_reference.errors
        );
    }

    #[test]
    fn occt_modeled_through_thread_removes_the_predrill_core() {
        let mut kernel = OcctKernel::new().unwrap();
        let base_job = box_job(2, 1);
        let hole_job = KernelJobDto::Hole(KernelHoleJobDto {
            feature_id: FeatureId(3),
            target_body_id: BodyId(1),
            center: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 10.0,
            },
            direction: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
            diameter: 5.0,
            extent: HoleExtent::ThroughAll,
            style: HoleStyle::Simple,
            counterbore_diameter: 0.0,
            counterbore_depth: 0.0,
            countersink_diameter: 0.0,
            countersink_angle_deg: 90.0,
            bottom_style: HoleBottomStyle::Flat,
            drill_point_angle_deg: 118.0,
            thread: Some(HoleThreadDto {
                standard: HoleThreadStandard::IsoMetric,
                series: HoleThreadSeries::MetricCoarse,
                designation: "M6 x 1 - 6H".to_string(),
                class: "6H".to_string(),
                nominal_diameter: 6.0,
                pitch: 1.0,
                threads_per_inch: None,
                hand: HoleThreadHand::Right,
                depth: None,
                representation: HoleThreadRepresentation::Modeled,
                tap_drill_designation: Some("5 mm".to_string()),
                rounded_profile: None,
            }),
        });
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 3,
                errors: Vec::new(),
                jobs: vec![base_job.clone(), hole_job.clone()],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_m6_6h_modeled_thread_go_no_go_envelope(&scene, "before Split Body");
        let step =
            String::from_utf8(kernel.export_step(&StepExportRequest::default()).unwrap()).unwrap();
        assert_eq!(
            step.matches("MANIFOLD_SOLID_BREP").count(),
            1,
            "threaded-hole STEP must contain one connected solid"
        );
        assert!(
            step.contains("B_SPLINE_CURVE_WITH_KNOTS") || step.contains("SURFACE_CURVE"),
            "threaded-hole STEP must contain helical B-rep geometry"
        );

        let split_scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 4,
                errors: Vec::new(),
                jobs: vec![
                    base_job,
                    hole_job,
                    KernelJobDto::SplitBody(KernelSplitBodyJobDto {
                        feature_id: FeatureId(4),
                        target_body_id: BodyId(1),
                        plane_origin: Point3Dto {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        plane_normal: Point3Dto {
                            x: 1.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        new_body_id: BodyId(2),
                    }),
                ],
            })
            .unwrap();
        assert!(split_scene.errors.is_empty(), "{:?}", split_scene.errors);
        assert_eq!(
            split_scene.bodies.len(),
            2,
            "Split Body must retain both halves"
        );
        assert_m6_6h_modeled_thread_go_no_go_envelope(&split_scene, "after Split Body");
        let split_step =
            String::from_utf8(kernel.export_step(&StepExportRequest::default()).unwrap()).unwrap();
        assert_eq!(
            split_step.matches("MANIFOLD_SOLID_BREP").count(),
            2,
            "split threaded-hole STEP must contain two connected solids"
        );
    }

    #[test]
    fn occt_models_an_external_thread_on_an_exact_cylindrical_face() {
        let limits = iso_metric_grade6_envelope(6.0, 1.0, ThreadFit::External).unwrap();
        assert_eq!(limits.modeled_major, limits.major_max);
        assert_eq!(limits.modeled_pitch, limits.pitch_max);
        assert_eq!(limits.modeled_minor, limits.minor_max);
        assert!(limits.modeled_major >= limits.major_min);
        assert!(limits.modeled_pitch >= limits.pitch_min);
        assert!(limits.modeled_minor >= limits.minor_min);

        let circle_profile = KernelProfileDto {
            profile_index: 0,
            points: (0..64)
                .map(|index| {
                    let angle = std::f64::consts::TAU * index as f64 / 64.0;
                    Point3Dto {
                        x: 3.0 * angle.cos(),
                        y: 3.0 * angle.sin(),
                        z: 0.0,
                    }
                })
                .collect(),
            curves: vec![KernelCurveDto::Circle {
                entity_id: 1,
                center: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                axis_point: Point3Dto {
                    x: 3.0,
                    y: 0.0,
                    z: 0.0,
                },
                normal: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            }],
            holes: Vec::new(),
        };
        let base_job = KernelJobDto::Extrude(KernelExtrudeJobDto {
            require_single_solid: false,
            feature_id: FeatureId(2),
            operation: ExtrudeOperation::NewBody,
            source_face: None,
            profiles: vec![circle_profile],
            normal: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            start_offset: 0.0,
            end_offset: 10.0,
            taper_angle_deg: 0.0,
            target_body_ids: Vec::new(),
            result_body_ids: vec![BodyId(1)],
        });
        let mut kernel = OcctKernel::new().unwrap();
        let base_scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![base_job.clone()],
            })
            .unwrap();
        let shaft_face = base_scene.bodies[0]
            .faces
            .iter()
            .find(|face| {
                face.cylinder
                    .as_ref()
                    .is_some_and(|cylinder| (cylinder.radius - 3.0).abs() < 1e-6)
            })
            .expect("extruded shaft must expose an analytic cylinder");
        let face_key = shaft_face.key.clone();
        let cylinder: CylindricalSurfaceDto = shaft_face.cylinder.unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: vec![
                    base_job.clone(),
                    KernelJobDto::ExternalThread(KernelExternalThreadJobDto {
                        feature_id: FeatureId(3),
                        target_body_id: BodyId(1),
                        face_key: face_key.clone(),
                        face_mark: None,
                        cylinder,
                        thread: HoleThreadDto {
                            standard: HoleThreadStandard::IsoMetric,
                            series: HoleThreadSeries::MetricCoarse,
                            designation: "M6 x 1 - 6g".to_string(),
                            class: "6g".to_string(),
                            nominal_diameter: 6.0,
                            pitch: 1.0,
                            threads_per_inch: None,
                            hand: HoleThreadHand::Right,
                            depth: None,
                            representation: HoleThreadRepresentation::Modeled,
                            tap_drill_designation: None,
                            rounded_profile: None,
                        },
                        flip: false,
                    }),
                ],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = &scene.bodies[0];
        assert!(
            body.faces.len() > 3,
            "modeled thread must add helical faces"
        );
        assert!(
            body.edges.len() > 3,
            "modeled thread must add helical edges"
        );
        let wall_radii = body
            .positions
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|point| {
                let radius = f64::from(point[0]).hypot(f64::from(point[1]));
                (point[2] > 0.1 && point[2] < 9.9).then_some(radius)
            })
            .collect::<Vec<_>>();
        let minimum_wall_radius = wall_radii.iter().copied().fold(f64::INFINITY, f64::min);
        let maximum_wall_radius = wall_radii.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let edge_radii = body
            .edges
            .iter()
            .flat_map(|edge| edge.points.iter())
            .filter_map(|point| {
                let radius = point.x.hypot(point.y);
                (point.z > 0.1 && point.z < 9.9).then_some(radius)
            })
            .collect::<Vec<_>>();
        let minimum_edge_radius = edge_radii.iter().copied().fold(f64::INFINITY, f64::min);
        let maximum_edge_radius = edge_radii.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mesh_tolerance = 0.03;
        assert!(
            minimum_wall_radius >= limits.minor_min * 0.5 - mesh_tolerance
                && minimum_wall_radius <= limits.modeled_minor * 0.5 + mesh_tolerance,
            "external 6g root radius {minimum_wall_radius} falls outside the GO/NO-GO envelope {}..{}; edge radius {minimum_edge_radius}..{maximum_edge_radius}",
            limits.minor_min * 0.5,
            limits.modeled_minor * 0.5,
        );
        assert!(
            (minimum_wall_radius - limits.modeled_minor * 0.5).abs() <= mesh_tolerance,
            "external 6g root radius {minimum_wall_radius} does not reach the maximum-material GO boundary {}",
            limits.modeled_minor * 0.5,
        );
        assert!(
            maximum_wall_radius >= limits.major_min * 0.5 - mesh_tolerance
                && maximum_wall_radius <= limits.modeled_major * 0.5 + mesh_tolerance,
            "external 6g crest radius {maximum_wall_radius} falls outside the GO/NO-GO envelope {}..{}",
            limits.major_min * 0.5,
            limits.modeled_major * 0.5,
        );
        assert!(
            (maximum_wall_radius - limits.modeled_major * 0.5).abs() <= mesh_tolerance,
            "external 6g crest radius {maximum_wall_radius} does not reach the maximum-material GO boundary {}",
            limits.modeled_major * 0.5,
        );
        let right_hand_score = thread_handedness_score(body);
        assert!(
            right_hand_score > 0.1,
            "right-hand external thread has the wrong helical direction: {right_hand_score}"
        );
        let step =
            String::from_utf8(kernel.export_step(&StepExportRequest::default()).unwrap()).unwrap();
        assert_eq!(
            step.matches("MANIFOLD_SOLID_BREP").count(),
            1,
            "external thread STEP must contain one connected solid"
        );
        assert!(
            step.contains("B_SPLINE_CURVE_WITH_KNOTS") || step.contains("SURFACE_CURVE"),
            "external thread STEP must contain helical B-rep geometry"
        );

        let left_scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 3,
                errors: Vec::new(),
                jobs: vec![
                    base_job,
                    KernelJobDto::ExternalThread(KernelExternalThreadJobDto {
                        feature_id: FeatureId(3),
                        target_body_id: BodyId(1),
                        face_key,
                        face_mark: None,
                        cylinder,
                        thread: HoleThreadDto {
                            standard: HoleThreadStandard::IsoMetric,
                            series: HoleThreadSeries::MetricCoarse,
                            designation: "M6 x 1 - 6g LH".to_string(),
                            class: "6g".to_string(),
                            nominal_diameter: 6.0,
                            pitch: 1.0,
                            threads_per_inch: None,
                            hand: HoleThreadHand::Left,
                            depth: None,
                            representation: HoleThreadRepresentation::Modeled,
                            tap_drill_designation: None,
                            rounded_profile: None,
                        },
                        flip: false,
                    }),
                ],
            })
            .unwrap();
        assert!(left_scene.errors.is_empty(), "{:?}", left_scene.errors);
        let left_body = &left_scene.bodies[0];
        let left_hand_score = thread_handedness_score(left_body);
        assert!(
            left_hand_score < -0.1,
            "left-hand external thread has the wrong helical direction: {left_hand_score}"
        );
        let left_wall_radii = left_body
            .positions
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|point| {
                let radius = f64::from(point[0]).hypot(f64::from(point[1]));
                (point[2] > 0.1 && point[2] < 9.9).then_some(radius)
            })
            .collect::<Vec<_>>();
        let left_minimum_radius = left_wall_radii
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let left_maximum_radius = left_wall_radii
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (left_minimum_radius - limits.modeled_minor * 0.5).abs() <= mesh_tolerance,
            "left-hand external 6g root {left_minimum_radius} misses the GO boundary {}",
            limits.modeled_minor * 0.5,
        );
        assert!(
            (left_maximum_radius - limits.modeled_major * 0.5).abs() <= mesh_tolerance,
            "left-hand external 6g crest {left_maximum_radius} misses the GO boundary {}",
            limits.modeled_major * 0.5,
        );
    }

    #[test]
    fn occt_models_a_full_length_m10_thread_on_a_reversed_axis_cylinder() {
        let limits = iso_metric_grade6_envelope(10.0, 1.5, ThreadFit::External).unwrap();
        assert_eq!(limits.modeled_major, limits.major_max);
        assert_eq!(limits.modeled_pitch, limits.pitch_max);
        assert_eq!(limits.modeled_minor, limits.minor_max);

        let circle_profile = KernelProfileDto {
            profile_index: 0,
            points: (0..64)
                .map(|index| {
                    let angle = std::f64::consts::TAU * index as f64 / 64.0;
                    Point3Dto {
                        x: 5.0 * angle.cos(),
                        y: 5.0 * angle.sin(),
                        z: 0.0,
                    }
                })
                .collect(),
            curves: vec![KernelCurveDto::Circle {
                entity_id: 1,
                center: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                axis_point: Point3Dto {
                    x: 5.0,
                    y: 0.0,
                    z: 0.0,
                },
                normal: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            }],
            holes: Vec::new(),
        };
        let base_job = KernelJobDto::Extrude(KernelExtrudeJobDto {
            require_single_solid: false,
            feature_id: FeatureId(2),
            operation: ExtrudeOperation::NewBody,
            source_face: None,
            profiles: vec![circle_profile],
            normal: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            start_offset: 0.0,
            end_offset: 20.0,
            taper_angle_deg: 0.0,
            target_body_ids: Vec::new(),
            result_body_ids: vec![BodyId(1)],
        });
        let mut kernel = OcctKernel::new().unwrap();
        let base_scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![base_job.clone()],
            })
            .unwrap();
        let shaft_face = base_scene.bodies[0]
            .faces
            .iter()
            .find(|face| {
                face.cylinder
                    .as_ref()
                    .is_some_and(|cylinder| (cylinder.radius - 5.0).abs() < 1e-6)
            })
            .expect("extruded M10 shaft must expose an analytic cylinder");
        let cylinder = shaft_face.cylinder.unwrap();
        assert!(
            cylinder.axis.z < -0.99,
            "regression requires the OCCT cylinder's reversed -Z axis, got {:?}",
            cylinder.axis
        );

        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: vec![
                    base_job,
                    KernelJobDto::ExternalThread(KernelExternalThreadJobDto {
                        feature_id: FeatureId(3),
                        target_body_id: BodyId(1),
                        face_key: shaft_face.key.clone(),
                        face_mark: None,
                        cylinder,
                        thread: HoleThreadDto {
                            standard: HoleThreadStandard::IsoMetric,
                            series: HoleThreadSeries::MetricCoarse,
                            designation: "M10 x 1.5 - 6g".to_string(),
                            class: "6g".to_string(),
                            nominal_diameter: 10.0,
                            pitch: 1.5,
                            threads_per_inch: None,
                            hand: HoleThreadHand::Right,
                            depth: None,
                            representation: HoleThreadRepresentation::Modeled,
                            tap_drill_designation: None,
                            rounded_profile: None,
                        },
                        flip: false,
                    }),
                ],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = &scene.bodies[0];
        assert!(
            body.faces.len() > 3,
            "modeled M10 thread adds helical faces"
        );
        assert!(
            body.edges.len() > 3,
            "modeled M10 thread adds helical edges"
        );
        let wall_radii = body
            .positions
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|point| {
                let radius = f64::from(point[0]).hypot(f64::from(point[1]));
                (point[2] > 0.1 && point[2] < 19.9).then_some(radius)
            })
            .collect::<Vec<_>>();
        let minimum_wall_radius = wall_radii.iter().copied().fold(f64::INFINITY, f64::min);
        let maximum_wall_radius = wall_radii.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mesh_tolerance = 0.04;
        assert!(
            minimum_wall_radius >= limits.minor_min * 0.5 - mesh_tolerance
                && minimum_wall_radius <= limits.modeled_minor * 0.5 + mesh_tolerance,
            "reversed-axis M10 6g root radius {minimum_wall_radius} falls outside the GO/NO-GO envelope {}..{}",
            limits.minor_min * 0.5,
            limits.modeled_minor * 0.5,
        );
        assert!(
            (minimum_wall_radius - limits.modeled_minor * 0.5).abs() <= mesh_tolerance,
            "reversed-axis M10 6g root radius {minimum_wall_radius} does not reach the maximum-material GO boundary {}",
            limits.modeled_minor * 0.5,
        );
        assert!(
            maximum_wall_radius >= limits.major_min * 0.5 - mesh_tolerance
                && maximum_wall_radius <= limits.modeled_major * 0.5 + mesh_tolerance,
            "reversed-axis M10 6g crest radius {maximum_wall_radius} falls outside the GO/NO-GO envelope {}..{}",
            limits.major_min * 0.5,
            limits.modeled_major * 0.5,
        );
        assert!(
            (maximum_wall_radius - limits.modeled_major * 0.5).abs() <= mesh_tolerance,
            "reversed-axis M10 6g crest radius {maximum_wall_radius} does not reach the maximum-material GO boundary {}",
            limits.modeled_major * 0.5,
        );

        let minimum_material_cap_area = std::f64::consts::PI * (limits.modeled_minor * 0.5).powi(2);
        let maximum_material_cap_area = std::f64::consts::PI * (limits.modeled_major * 0.5).powi(2);
        for expected_z in [0.0, 20.0] {
            let preserved_area = body
                .faces
                .iter()
                .filter_map(|face| face.signature.as_ref())
                .filter(|signature| {
                    signature.normal.z.abs() > 0.99
                        && (signature.centroid.z - expected_z).abs() < 1e-5
                })
                .map(|signature| signature.area)
                .sum::<f64>();
            assert!(
                preserved_area > minimum_material_cap_area * 0.98
                    && preserved_area < maximum_material_cap_area * 1.02,
                "modeled M10 thread end at z={expected_z} must remain inside its ISO 6g radial envelope; cap area {preserved_area} vs {minimum_material_cap_area}..{maximum_material_cap_area}"
            );
        }
        let step =
            String::from_utf8(kernel.export_step(&StepExportRequest::default()).unwrap()).unwrap();
        assert_eq!(
            step.matches("MANIFOLD_SOLID_BREP").count(),
            1,
            "full-length M10 thread must remain one connected solid"
        );
    }

    #[test]
    fn occt_builds_multi_edge_refinements_and_all_first_hole_styles() {
        let refinements = vec![
            KernelJobDto::Fillet(KernelFilletJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                edge_keys: vec!["edge:0".to_string(), "edge:1".to_string()],
                edge_marks: Vec::new(),
                radius: 1.0,
                tangent_chain: false,
            }),
            KernelJobDto::Chamfer(KernelChamferJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                edge_keys: vec!["edge:0".to_string(), "edge:1".to_string()],
                edge_marks: Vec::new(),
                distance: 1.0,
                angle_deg: None,
                tangent_chain: false,
            }),
            KernelJobDto::Hole(KernelHoleJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                center: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 10.0,
                },
                direction: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                diameter: 4.0,
                extent: HoleExtent::Distance { depth: 5.0 },
                style: HoleStyle::Simple,
                counterbore_diameter: 0.0,
                counterbore_depth: 0.0,
                countersink_diameter: 0.0,
                countersink_angle_deg: 90.0,
                bottom_style: HoleBottomStyle::DrillPoint,
                drill_point_angle_deg: 118.0,
                thread: None,
            }),
            KernelJobDto::Hole(KernelHoleJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                center: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 10.0,
                },
                direction: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                diameter: 4.0,
                extent: HoleExtent::ThroughAll,
                style: HoleStyle::Simple,
                counterbore_diameter: 0.0,
                counterbore_depth: 0.0,
                countersink_diameter: 0.0,
                countersink_angle_deg: 90.0,
                bottom_style: HoleBottomStyle::Flat,
                drill_point_angle_deg: 118.0,
                thread: None,
            }),
            KernelJobDto::Hole(KernelHoleJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                center: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 10.0,
                },
                direction: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                diameter: 4.0,
                extent: HoleExtent::Distance { depth: 8.0 },
                style: HoleStyle::Counterbore,
                counterbore_diameter: 8.0,
                counterbore_depth: 2.0,
                countersink_diameter: 0.0,
                countersink_angle_deg: 90.0,
                bottom_style: HoleBottomStyle::Flat,
                drill_point_angle_deg: 118.0,
                thread: None,
            }),
            KernelJobDto::Hole(KernelHoleJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                center: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 10.0,
                },
                direction: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                diameter: 4.0,
                extent: HoleExtent::Distance { depth: 8.0 },
                style: HoleStyle::Countersink,
                counterbore_diameter: 0.0,
                counterbore_depth: 0.0,
                countersink_diameter: 8.0,
                countersink_angle_deg: 90.0,
                bottom_style: HoleBottomStyle::Flat,
                drill_point_angle_deg: 118.0,
                thread: None,
            }),
            KernelJobDto::Hole(KernelHoleJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                center: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 10.0,
                },
                direction: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                diameter: 5.0,
                extent: HoleExtent::Distance { depth: 8.0 },
                style: HoleStyle::Simple,
                counterbore_diameter: 0.0,
                counterbore_depth: 0.0,
                countersink_diameter: 0.0,
                countersink_angle_deg: 90.0,
                bottom_style: HoleBottomStyle::DrillPoint,
                drill_point_angle_deg: 118.0,
                thread: Some(HoleThreadDto {
                    standard: HoleThreadStandard::IsoMetric,
                    series: HoleThreadSeries::MetricCoarse,
                    designation: "M6 x 1 - 6H".to_string(),
                    class: "6H".to_string(),
                    nominal_diameter: 6.0,
                    pitch: 1.0,
                    threads_per_inch: None,
                    hand: HoleThreadHand::Right,
                    depth: Some(7.0),
                    representation: HoleThreadRepresentation::Modeled,
                    tap_drill_designation: Some("5 mm".to_string()),
                    rounded_profile: None,
                }),
            }),
        ];

        for refinement in refinements {
            let feature_id = refinement.feature_id();
            let mut kernel = OcctKernel::new().unwrap();
            let scene = kernel
                .recompute(&RecomputePlanDto {
                    transaction_id: feature_id.0,
                    errors: Vec::new(),
                    jobs: vec![box_job(2, 1), refinement],
                })
                .unwrap();
            assert!(
                scene.errors.is_empty(),
                "feature {feature_id:?} failed: {:?}",
                scene.errors
            );
            assert_eq!(scene.bodies.len(), 1);
            assert!(!scene.bodies[0].indices.is_empty());
            assert_ne!(scene.bodies[0].edges.len(), 12);
        }
    }

    /// A 25 mm square plate, 5 mm thick, with a 5 x 20 mm strip taken out of
    /// its right side so a 5 mm wide arm remains along the back. The vertical
    /// edge at (20, 20) is concave and the arm's underside beside it is
    /// exactly 5 mm wide, so a 5 mm blend consumes that wall whole; the
    /// vertical edge at (25, 25) is convex with the arm's 5 mm end face.
    fn notched_plate_job() -> KernelJobDto {
        let corner = |x: f64, y: f64| Point3Dto { x, y, z: 0.0 };
        KernelJobDto::Extrude(KernelExtrudeJobDto {
            require_single_solid: false,
            feature_id: FeatureId(2),
            operation: ExtrudeOperation::NewBody,
            source_face: None,
            profiles: vec![KernelProfileDto {
                profile_index: 0,
                points: vec![
                    corner(0.0, 0.0),
                    corner(0.0, 25.0),
                    corner(25.0, 25.0),
                    corner(25.0, 20.0),
                    corner(20.0, 20.0),
                    corner(20.0, 0.0),
                ],
                curves: Vec::new(),
                holes: Vec::new(),
            }],
            normal: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            start_offset: 0.0,
            end_offset: 5.0,
            taper_angle_deg: 0.0,
            target_body_ids: Vec::new(),
            result_body_ids: vec![BodyId(1)],
        })
    }

    fn vertical_edge_key(scene: &KernelSceneDto, x: f64, y: f64) -> String {
        scene.bodies[0]
            .edges
            .iter()
            .find(|edge| {
                edge.points.len() >= 2
                    && edge
                        .points
                        .iter()
                        .all(|point| (point.x - x).abs() < 1e-6 && (point.y - y).abs() < 1e-6)
            })
            .map(|edge| edge.key.clone())
            .unwrap_or_else(|| panic!("no vertical edge at ({x}, {y})"))
    }

    /// Signed tetrahedron sum over the closed tessellation.
    fn mesh_volume(body: &KernelBodyDto) -> f64 {
        let point = |index: u32| {
            let index = index as usize * 3;
            [
                f64::from(body.positions[index]),
                f64::from(body.positions[index + 1]),
                f64::from(body.positions[index + 2]),
            ]
        };
        body.indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|triangle| {
                let (a, b, c) = (point(triangle[0]), point(triangle[1]), point(triangle[2]));
                (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]))
                    / 6.0
            })
            .sum::<f64>()
            .abs()
    }

    fn blend_notched_plate(job: KernelJobDto) -> KernelSceneDto {
        let mut kernel = OcctKernel::new().unwrap();
        kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 3,
                errors: Vec::new(),
                jobs: vec![notched_plate_job(), job],
            })
            .unwrap()
    }

    fn annular_chamfer_plan(reference_is_plane: bool) -> RecomputePlanDto {
        // Rotating the same rectangular profile changes the adjacent-face order,
        // letting both distance/angle reference conventions exercise a 2 mm rim.
        let points = if reference_is_plane {
            [(3.4, 11.), (5.4, 11.), (5.4, 0.), (3.4, 0.)]
        } else {
            [(5.4, 0.), (3.4, 0.), (3.4, 11.), (5.4, 11.)]
        };
        RecomputePlanDto {
            transaction_id: 1,
            errors: Vec::new(),
            jobs: vec![KernelJobDto::Revolve(KernelRevolveJobDto {
                require_single_solid: false,
                feature_id: FeatureId(2),
                operation: ExtrudeOperation::NewBody,
                profiles: vec![KernelProfileDto {
                    profile_index: 0,
                    points: points
                        .into_iter()
                        .map(|(x, y)| Point3Dto { x, y, z: 0. })
                        .collect(),
                    curves: Vec::new(),
                    holes: Vec::new(),
                }],
                axis_origin: Point3Dto {
                    x: 0.,
                    y: 0.,
                    z: 0.,
                },
                axis_direction: Point3Dto {
                    x: 0.,
                    y: 1.,
                    z: 0.,
                },
                angle_rad: std::f64::consts::TAU,
                target_body_ids: Vec::new(),
                result_body_ids: vec![BodyId(1)],
            })],
        }
    }

    #[test]
    fn hollow_flange_deleting_inner_fillet_does_not_retarget_outer_chamfer() {
        let mut kernel = OcctKernel::new().unwrap();
        let mut plan = annular_chamfer_plan(false);
        if let KernelJobDto::Revolve(job) = &mut plan.jobs[0] {
            job.profiles[0].points = [
                (10., 0.),
                (10., 30.),
                (15., 30.),
                (15., 3.),
                (22., 3.),
                (22., 0.),
            ]
            .into_iter()
            .map(|(x, y)| Point3Dto { x, y, z: 0. })
            .collect();
        }
        let base = kernel.recompute(&plan).unwrap();
        assert!(base.errors.is_empty(), "{:?}", base.errors);
        let rim = |scene: &KernelSceneDto, radius: f64, y: f64| {
            scene.bodies[0]
                .edges
                .iter()
                .find(|edge| {
                    edge.circle.is_some_and(|c| {
                        (c.radius - radius).abs() < 1e-6 && (c.center.y - y).abs() < 1e-6
                    })
                })
                .unwrap()
                .key
                .clone()
        };
        let inner = rim(&base, 10., 30.);
        plan.jobs.push(KernelJobDto::Fillet(KernelFilletJobDto {
            feature_id: FeatureId(3),
            target_body_id: BodyId(1),
            edge_keys: vec![inner.clone()],
            edge_marks: Vec::new(),
            radius: 1.,
            tangent_chain: false,
        }));
        let rounded = kernel.recompute(&plan).unwrap();
        assert!(rounded.errors.is_empty(), "{:?}", rounded.errors);
        let outer = rim(&rounded, 22., 3.);
        let support = rounded.bodies[0]
            .edges
            .iter()
            .find(|e| e.key == outer)
            .unwrap()
            .circle;
        plan.jobs.push(KernelJobDto::Chamfer(KernelChamferJobDto {
            feature_id: FeatureId(4),
            target_body_id: BodyId(1),
            edge_keys: vec![outer.clone()],
            edge_marks: Vec::new(),
            distance: 0.5,
            angle_deg: None,
            tangent_chain: false,
        }));
        let finished = kernel.recompute(&plan).unwrap();
        assert!(finished.errors.is_empty(), "{:?}", finished.errors);
        assert!(
            finished.bodies[0].edges.iter().any(|e| e
                .circle
                .is_some_and(|c| (c.radius - 21.5).abs() < 1e-6 && (c.center.y - 3.).abs() < 1e-6)),
            "outer rim chamfer exists"
        );
        let reused = base.bodies[0]
            .edges
            .iter()
            .find(|e| e.key == outer)
            .and_then(|e| e.circle);
        eprintln!("536 intended {outer}: {support:?}; same index without fillet: {reused:?}");
        assert_ne!(reused, support, "fixture must expose positional aliasing");
        let mut unsafe_replay = plan.clone();
        unsafe_replay.jobs.remove(1);
        let retargeted = kernel.recompute(&unsafe_replay).unwrap();
        assert!(retargeted.errors.is_empty());
        let _unchamfered_original_support = rim(&retargeted, 22., 3.);
        assert!(
            retargeted.bodies[0].edges.iter().any(|e| e
                .circle
                .is_some_and(|c| (c.radius - 21.5).abs() < 1e-6 && c.center.y.abs() < 1e-6)),
            "raw replay chamfers the wrong bottom rim"
        );
        // Exercise the same document deletion planner used by the UI. The
        // persisted selections come from the actual kernel shapes above.
        let mut doc = limo_cad_solid::SolidDocument::restore_feature_definitions(
            limo_cad_solid::SolidFeatureDefinitions {
                revolves: vec![serde_json::from_value(serde_json::json!({
                    "feature_id":2,"name":"Flanged tube","sketch_name":"Port",
                    "profile_indices":[0],"axis_origin":{"x":0.,"y":0.},
                    "axis_direction":{"x":0.,"y":1.},"angle_deg":360.,"flip":false,
                    "new_body_ids":[1]
                }))
                .unwrap()],
                fillets: vec![serde_json::from_value(serde_json::json!({
                    "feature_id":3,"name":"Inside lip","body_id":1,
                    "edge_ids":[1],"edge_keys":[inner],"radius":1.
                }))
                .unwrap()],
                chamfers: vec![serde_json::from_value(serde_json::json!({
                    "feature_id":4,"name":"Outside flange","body_id":1,
                    "edge_ids":[2],"edge_keys":[outer],"distance":0.5
                }))
                .unwrap()],
                ..Default::default()
            },
        )
        .unwrap();
        let KernelJobDto::Revolve(revolve) = &plan.jobs[0] else {
            unreachable!()
        };
        let basis = limo_cad_core::PlaneRef::OriginPlane {
            plane: limo_cad_core::OriginPlane::Xy,
        }
        .origin_basis()
        .unwrap();
        let catalog = serde_json::from_value::<Vec<limo_cad_solid::ProfileCatalogItemDto>>(
            serde_json::json!([{
                "sketch_name":"Port","feature_id":1,"basis":basis,
                "profiles":[{"index":0,"area":171.,"points":revolve.profiles[0].points
                    .iter().map(|p| serde_json::json!({"x":p.x,"y":p.y})).collect::<Vec<_>>()}]
            }]),
        )
        .unwrap();
        let active = [FeatureId(1), FeatureId(2), FeatureId(3), FeatureId(4)]
            .into_iter()
            .collect();
        let restored = doc.prepare_recompute(&catalog, &active).unwrap();
        let restored_scene = kernel.recompute(&restored).unwrap();
        assert!(
            restored_scene.errors.is_empty(),
            "{:?}",
            restored_scene.errors
        );
        doc.commit(restored.transaction_id, restored_scene).unwrap();
        let previous_scene = doc.scene().clone();
        let before = (
            doc.fillet_definitions().to_vec(),
            doc.chamfer_definitions().to_vec(),
        );
        let error = doc
            .prepare_delete_feature(FeatureId(3), &catalog, &active)
            .unwrap_err();
        assert!(error.to_string().contains("downstream"));
        assert_eq!(doc.scene(), &previous_scene);
        assert_eq!(
            (
                doc.fillet_definitions().to_vec(),
                doc.chamfer_definitions().to_vec()
            ),
            before
        );
    }

    fn annular_top_inner_edge(scene: &KernelSceneDto, reference_is_plane: bool) -> String {
        let body = &scene.bodies[0];
        let edge = body
            .edges
            .iter()
            .find(|edge| {
                edge.circle.is_some_and(|circle| {
                    (circle.radius - 3.4).abs() < 1e-7 && (circle.center.y - 11.).abs() < 1e-7
                })
            })
            .unwrap();
        let reference = body
            .faces
            .iter()
            .find(|face| face.edge_keys.contains(&edge.key))
            .unwrap();
        assert_eq!(reference.plane.is_some(), reference_is_plane);
        assert_eq!(reference.cylinder.is_some(), !reference_is_plane);
        edge.key.clone()
    }

    fn annular_chamfer(
        base: &RecomputePlanDto,
        key: &str,
        distance: f64,
        angle_deg: Option<f64>,
    ) -> RecomputePlanDto {
        let mut plan = base.clone();
        plan.jobs.push(KernelJobDto::Chamfer(KernelChamferJobDto {
            feature_id: FeatureId(3),
            target_body_id: BodyId(1),
            edge_keys: vec![key.to_owned()],
            edge_marks: Vec::new(),
            distance,
            angle_deg,
            tangent_chain: false,
        }));
        plan
    }

    #[test]
    fn circular_chamfers_explain_insufficient_wall_and_allow_smaller_sixty_degree_cuts() {
        let mut kernel = OcctKernel::new().unwrap();
        let plan = annular_chamfer_plan(false);
        let base = kernel.recompute(&plan).unwrap();
        assert!(base.errors.is_empty(), "{:?}", base.errors);
        let key = annular_top_inner_edge(&base, false);
        for (distance, angle) in [
            (1.5, None),
            (1.5, Some(45.)),
            (1.5, Some(30.)),
            (1.15, Some(60.)),
        ] {
            let scene = kernel
                .recompute(&annular_chamfer(&plan, &key, distance, angle))
                .unwrap();
            assert!(
                scene.errors.is_empty(),
                "{distance} mm at {angle:?}: {:?}",
                scene.errors
            );
        }
        for (distance, required) in [(1.16, "2.009"), (1.5, "2.598")] {
            let scene = kernel
                .recompute(&annular_chamfer(&plan, &key, distance, Some(60.)))
                .unwrap();
            assert_eq!(scene.errors.len(), 1, "{:?}", scene.errors);
            assert_eq!(scene.errors[0].feature_id, FeatureId(3));
            let message = &scene.errors[0].message;
            assert!(
                message.contains(&format!("needs {required} mm across the planar face")),
                "{message}"
            );
            assert!(message.contains("only 2 mm is available"), "{message}");
            assert!(
                message.ends_with("Reduce the distance or angle."),
                "{message}"
            );
            assert_eq!(
                scene.bodies, base.bodies,
                "failed chamfer preserves the body"
            );
        }
        // A valid retry on the same kernel must still build the requested angle
        // and radial setback, rather than clamp the rejected chamfer.
        let scene = kernel
            .recompute(&annular_chamfer(&plan, &key, 1., Some(60.)))
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let body = &scene.bodies[0];
        let cone = body.faces.iter().find_map(|face| face.cone).unwrap();
        assert!((cone.semi_angle.abs() - 60_f64.to_radians()).abs() < 1e-7);
        let expected_radius = 3.4 + 60_f64.to_radians().tan();
        assert!(body
            .edges
            .iter()
            .filter_map(|edge| edge.circle)
            .any(|circle| {
                (circle.center.y - 11.).abs() < 1e-7
                    && (circle.radius - expected_radius).abs() < 1e-7
            }));
    }

    #[test]
    fn circular_chamfers_measure_radial_distance_from_the_planar_reference_face() {
        let mut kernel = OcctKernel::new().unwrap();
        let plan = annular_chamfer_plan(true);
        let base = kernel.recompute(&plan).unwrap();
        assert!(base.errors.is_empty(), "{:?}", base.errors);
        let key = annular_top_inner_edge(&base, true);
        let scene = kernel
            .recompute(&annular_chamfer(&plan, &key, 1.5, Some(60.)))
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let cone = scene.bodies[0]
            .faces
            .iter()
            .find_map(|face| face.cone)
            .unwrap();
        assert!((cone.semi_angle.abs() - 30_f64.to_radians()).abs() < 1e-7);
        let rejected = kernel
            .recompute(&annular_chamfer(&plan, &key, 2.1, Some(60.)))
            .unwrap();
        assert_eq!(rejected.errors.len(), 1, "{:?}", rejected.errors);
        let message = &rejected.errors[0].message;
        assert!(
            message.contains("needs 2.1 mm across the planar face"),
            "{message}"
        );
        assert!(message.contains("only 2 mm is available"), "{message}");
        assert!(message.ends_with("Reduce the distance."), "{message}");
        assert_eq!(rejected.bodies, base.bodies);
    }

    #[test]
    fn angled_chamfers_have_the_requested_cutback_and_volume() {
        let mut kernel = OcctKernel::new().unwrap();
        let base = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![notched_plate_job()],
            })
            .unwrap();
        assert!(base.errors.is_empty());
        for (x, y, sign) in [(25., 25., -1.), (20., 20., 1.)] {
            let key = vertical_edge_key(&base, x, y);
            for angle in [15_f64, 30., 45., 60., 75., 85.] {
                let distance = 0.25;
                let scene = blend_notched_plate(KernelJobDto::Chamfer(KernelChamferJobDto {
                    feature_id: FeatureId(3),
                    target_body_id: BodyId(1),
                    edge_keys: vec![key.clone()],
                    edge_marks: Vec::new(),
                    distance,
                    angle_deg: Some(angle),
                    tangent_chain: false,
                }));
                assert!(
                    scene.errors.is_empty(),
                    "{angle} degrees at ({x}, {y}): {:?}",
                    scene.errors
                );
                assert_eq!(scene.bodies.len(), 1);
                let expected =
                    2625. + sign * 0.5 * distance * distance * angle.to_radians().tan() * 5.;
                assert!(
                    (mesh_volume(&scene.bodies[0]) - expected).abs() < 0.01,
                    "{angle} degree chamfer volume: {}, expected {expected}",
                    mesh_volume(&scene.bodies[0])
                );
                assert_eq!(scene.bodies[0].faces.len(), 9);
                let repeat = blend_notched_plate(KernelJobDto::Chamfer(KernelChamferJobDto {
                    feature_id: FeatureId(3),
                    target_body_id: BodyId(1),
                    edge_keys: vec![key.clone()],
                    edge_marks: Vec::new(),
                    distance,
                    angle_deg: Some(angle),
                    tangent_chain: false,
                }));
                assert_eq!(
                    scene.bodies, repeat.bodies,
                    "same reference face and geometry after replay"
                );
            }
        }
        let key = vertical_edge_key(&base, 25., 25.);
        for angle in [0., 90., -1., 91., f64::NAN, f64::INFINITY] {
            let scene = blend_notched_plate(KernelJobDto::Chamfer(KernelChamferJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                edge_keys: vec![key.clone()],
                edge_marks: Vec::new(),
                distance: 1.,
                angle_deg: Some(angle),
                tangent_chain: false,
            }));
            assert!(
                !scene.errors.is_empty(),
                "invalid angle {angle} must be rejected by the kernel"
            );
            assert!((mesh_volume(&scene.bodies[0]) - 2625.).abs() < 1e-3);
        }
    }

    #[test]
    fn occt_blends_an_edge_whose_size_consumes_its_walls() {
        let mut kernel = OcctKernel::new().unwrap();
        let base = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 2,
                errors: Vec::new(),
                jobs: vec![notched_plate_job()],
            })
            .unwrap();
        assert!(base.errors.is_empty(), "{:?}", base.errors);
        let plate_volume = 2625.0;
        let base_volume = mesh_volume(&base.bodies[0]);
        assert!(
            (base_volume - plate_volume).abs() < 1e-3,
            "notched plate volume {base_volume} with {} faces and {} edges",
            base.bodies[0].faces.len(),
            base.bodies[0].edges.len()
        );
        assert_eq!(base.bodies[0].faces.len(), 8);
        let concave = vertical_edge_key(&base, 20.0, 20.0);
        let convex = vertical_edge_key(&base, 25.0, 25.0);
        let fillet = |edge: &str, radius: f64| {
            KernelJobDto::Fillet(KernelFilletJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                edge_keys: vec![edge.to_string()],
                edge_marks: Vec::new(),
                radius,
                tangent_chain: false,
            })
        };
        let chamfer = |edge: &str, distance: f64| {
            KernelJobDto::Chamfer(KernelChamferJobDto {
                feature_id: FeatureId(3),
                target_body_id: BodyId(1),
                edge_keys: vec![edge.to_string()],
                edge_marks: Vec::new(),
                distance,
                angle_deg: None,
                tangent_chain: false,
            })
        };

        let fillet_fill = |radius: f64| radius * radius * (1.0 - std::f64::consts::FRAC_PI_4);
        let curved_faces = |scene: &KernelSceneDto| {
            scene.bodies[0]
                .faces
                .iter()
                .filter(|face| face.plane.is_none())
                .count()
        };

        let inside = blend_notched_plate(fillet(&concave, 4.0));
        assert!(inside.errors.is_empty(), "{:?}", inside.errors);
        assert_eq!(inside.bodies[0].faces.len(), 9);
        assert_eq!(curved_faces(&inside), 1);
        assert!(
            (mesh_volume(&inside.bodies[0]) - (plate_volume + fillet_fill(4.0) * 5.0)).abs() < 1.0
        );

        let consumed = blend_notched_plate(fillet(&concave, 5.0));
        assert!(
            consumed.errors.is_empty(),
            "R5 on a 5 mm step must build: {:?}",
            consumed.errors
        );
        assert_eq!(consumed.bodies.len(), 1);
        assert_eq!(
            consumed.bodies[0].faces.len(),
            8,
            "the 5 mm wall becomes the cylinder"
        );
        assert_eq!(curved_faces(&consumed), 1);
        assert!(
            (mesh_volume(&consumed.bodies[0]) - (plate_volume + fillet_fill(5.0) * 5.0)).abs()
                < 1.5
        );

        let outer = blend_notched_plate(fillet(&convex, 5.0));
        assert!(
            outer.errors.is_empty(),
            "R5 on a convex 5 mm wall must build: {:?}",
            outer.errors
        );
        assert_eq!(outer.bodies[0].faces.len(), 8);
        assert_eq!(curved_faces(&outer), 1);
        assert!(
            (mesh_volume(&outer.bodies[0]) - (plate_volume - fillet_fill(5.0) * 5.0)).abs() < 1.5
        );

        let flat = blend_notched_plate(chamfer(&concave, 5.0));
        assert!(
            flat.errors.is_empty(),
            "C5 on a 5 mm step must build: {:?}",
            flat.errors
        );
        assert_eq!(flat.bodies[0].faces.len(), 8);
        assert_eq!(curved_faces(&flat), 0);
        assert!((mesh_volume(&flat.bodies[0]) - (plate_volume + 12.5 * 5.0)).abs() < 1e-2);

        let beyond = blend_notched_plate(fillet(&concave, 6.0));
        assert_eq!(beyond.errors.len(), 1, "{:?}", beyond.errors);
        assert!(
            beyond.errors[0].message.contains("5 mm"),
            "the failure must name the wall width: {}",
            beyond.errors[0].message
        );
    }

    #[test]
    fn occt_revolves_and_meshes_a_profile() {
        let mut kernel = OcctKernel::new().unwrap();
        let plan = RecomputePlanDto {
            transaction_id: 1,
            errors: Vec::new(),
            jobs: vec![KernelJobDto::Revolve(KernelRevolveJobDto {
                require_single_solid: false,
                feature_id: FeatureId(2),
                operation: ExtrudeOperation::NewBody,
                profiles: vec![KernelProfileDto {
                    profile_index: 0,
                    points: vec![
                        Point3Dto {
                            x: 10.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 20.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 20.0,
                            y: 15.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 10.0,
                            y: 15.0,
                            z: 0.0,
                        },
                    ],
                    curves: Vec::new(),
                    holes: Vec::new(),
                }],
                axis_origin: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                axis_direction: Point3Dto {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                angle_rad: std::f64::consts::TAU,
                target_body_ids: Vec::new(),
                result_body_ids: vec![BodyId(1)],
            })],
        };
        let scene = kernel.recompute(&plan).unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.bodies.len(), 1);
        assert!(!scene.bodies[0].indices.is_empty());
        assert!(scene.bodies[0]
            .faces
            .iter()
            .any(|face| face.plane.is_none()));
        let body = &scene.bodies[0];
        let caps = body
            .faces
            .iter()
            .filter_map(|face| face.plane.map(|plane| (face, plane)))
            .collect::<Vec<_>>();
        assert_eq!(caps.len(), 2);
        for (face, plane) in caps {
            let expected_y = if plane.origin[1].abs() < 1e-7 {
                -1.
            } else {
                assert!((plane.origin[1] - 15.).abs() < 1e-7);
                1.
            };
            assert!(
                plane.normal[0].abs() < 1e-7
                    && (plane.normal[1] - expected_y).abs() < 1e-7
                    && plane.normal[2].abs() < 1e-7,
                "Revolved cap must face outward: {plane:?}"
            );
            assert_eq!(face.outer_shell, Some(true));
            assert!(face.index_count > 0);
            // Display normals come independently from the surface derivatives;
            // reported planar frames must agree with them on either cap.
            let first = face.first_index as usize;
            let last = first + face.index_count as usize;
            for vertex in &body.indices[first..last] {
                let offset = *vertex as usize * 3;
                let dot = (0..3)
                    .map(|axis| f64::from(body.normals[offset + axis]) * plane.normal[axis])
                    .sum::<f64>();
                assert!(dot > 1. - 1e-6, "Plane/display normal mismatch: {plane:?}");
            }
        }
    }

    #[test]
    fn occt_sweeps_lofts_and_builds_ribs() {
        let cases = vec![
            KernelJobDto::Sweep(KernelSweepJobDto {
                feature_id: FeatureId(3),
                operation: ExtrudeOperation::NewBody,
                profile: square(0.0, 3.0),
                path: vec![KernelCurveDto::Polyline {
                    entity_id: 1,
                    points: vec![
                        Point3Dto {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 0.0,
                            y: 0.0,
                            z: 20.0,
                        },
                        Point3Dto {
                            x: 10.0,
                            y: 0.0,
                            z: 30.0,
                        },
                    ],
                }],
                guide_rail: Vec::new(),
                orientation: SweepOrientation::CorrectedFrenet,
                transition: SweepTransition::Transformed,
                force_c1: false,
                target_body_ids: Vec::new(),
                result_body_ids: vec![BodyId(1)],
            }),
            KernelJobDto::Loft(KernelLoftJobDto {
                feature_id: FeatureId(4),
                operation: ExtrudeOperation::NewBody,
                sections: vec![square(0.0, 3.0), square(20.0, 7.0)],
                ruled: false,
                continuity: LoftContinuity::G1,
                centerline: Vec::new(),
                guide_rail: Vec::new(),
                target_body_ids: Vec::new(),
                result_body_ids: vec![BodyId(1)],
            }),
            KernelJobDto::Rib(KernelRibJobDto {
                feature_id: FeatureId(5),
                operation: ExtrudeOperation::NewBody,
                profiles: vec![KernelProfileDto {
                    profile_index: 0,
                    points: vec![
                        Point3Dto {
                            x: -10.0,
                            y: -1.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 10.0,
                            y: -1.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: 10.0,
                            y: 1.0,
                            z: 0.0,
                        },
                        Point3Dto {
                            x: -10.0,
                            y: 1.0,
                            z: 0.0,
                        },
                    ],
                    curves: Vec::new(),
                    holes: Vec::new(),
                }],
                normal: Point3Dto {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                start_offset: 0.0,
                end_offset: 12.0,
                target_body_ids: Vec::new(),
                result_body_ids: vec![BodyId(1)],
            }),
        ];
        for job in cases {
            let mut kernel = OcctKernel::new().unwrap();
            let scene = kernel
                .recompute(&RecomputePlanDto {
                    transaction_id: 1,
                    errors: Vec::new(),
                    jobs: vec![job],
                })
                .unwrap();
            assert!(scene.errors.is_empty(), "{:?}", scene.errors);
            assert_eq!(scene.bodies.len(), 1);
            assert!(!scene.bodies[0].indices.is_empty());
        }
    }

    #[test]
    fn occt_applies_revolve_boolean_to_an_existing_body() {
        let base = KernelJobDto::Extrude(KernelExtrudeJobDto {
            require_single_solid: false,
            feature_id: FeatureId(2),
            operation: ExtrudeOperation::NewBody,
            source_face: None,
            profiles: vec![KernelProfileDto {
                profile_index: 0,
                points: vec![
                    Point3Dto {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3Dto {
                        x: 20.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3Dto {
                        x: 20.0,
                        y: 20.0,
                        z: 0.0,
                    },
                    Point3Dto {
                        x: 0.0,
                        y: 20.0,
                        z: 0.0,
                    },
                ],
                curves: Vec::new(),
                holes: Vec::new(),
            }],
            normal: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            start_offset: -10.0,
            end_offset: 10.0,
            taper_angle_deg: 0.0,
            target_body_ids: Vec::new(),
            result_body_ids: vec![BodyId(1)],
        });
        let cut = KernelJobDto::Revolve(KernelRevolveJobDto {
            require_single_solid: false,
            feature_id: FeatureId(3),
            operation: ExtrudeOperation::Cut,
            profiles: vec![KernelProfileDto {
                profile_index: 0,
                points: vec![
                    Point3Dto {
                        x: 4.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3Dto {
                        x: 8.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3Dto {
                        x: 8.0,
                        y: 20.0,
                        z: 0.0,
                    },
                    Point3Dto {
                        x: 4.0,
                        y: 20.0,
                        z: 0.0,
                    },
                ],
                curves: Vec::new(),
                holes: Vec::new(),
            }],
            axis_origin: Point3Dto {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            axis_direction: Point3Dto {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            angle_rad: std::f64::consts::TAU,
            target_body_ids: vec![BodyId(1)],
            result_body_ids: vec![BodyId(1)],
        });
        let mut kernel = OcctKernel::new().unwrap();
        let scene = kernel
            .recompute(&RecomputePlanDto {
                transaction_id: 1,
                errors: Vec::new(),
                jobs: vec![base, cut],
            })
            .unwrap();
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(
            scene
                .bodies
                .iter()
                .map(|body| body.body_id)
                .collect::<Vec<_>>(),
            vec![BodyId(1)]
        );
        assert!(!scene.bodies[0].indices.is_empty());
    }
}

#[cfg(test)]
mod rounded_thread_tests;

#[cfg(test)]
mod drawing_quality_tests;
