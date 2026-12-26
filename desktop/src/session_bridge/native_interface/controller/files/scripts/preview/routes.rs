//! Bind the actual commands (including aliases and dynamic CAM rows) to Help.
//! No translated captions, document writes or command replay.
use super::super::super::super::{
    assembly,
    body_appearance::{self, Command as Appearance},
    browser::BrowserCommand,
    history::HistoryCommand,
    named_views::Command as View,
    presentation::Command as Present,
    print_intent::Command as Print,
    workbench::{
        cam, cam_export, cam_view, drawing_authoring as draw, drawing_editor, Command as Work,
        Workspace,
    },
};
use super::*;
use limo_cad_sketch::{DrawingChainDimensionLayout as Layout, DrawingRadialDimensionMode as Round};

fn drawing(tool: draw::Tool) -> &'static str {
    use draw::{TechnicalTool as T, Tool::*};
    match tool {
        Note => "drawing_note",
        HoleNote => "drawing_hole_note",
        Linear => "drawing_dimension",
        Angular => "drawing_angle",
        Radial(Round::Diameter) => "drawing_diameter",
        Radial(Round::Radius) => "drawing_radius",
        Series(Layout::Baseline) => "drawing_baseline_dimension",
        Series(Layout::Chain) => "drawing_chain_dimension",
        Series(Layout::Continued) => "drawing_continued_dimension",
        Ordinate => "drawing_ordinate_dimension",
        Chamfer => "drawing_chamfer_note",
        RevisionCloud => "drawing_revision_cloud",
        CenterMark => "drawing_center_mark",
        CenterLine => "drawing_center_line",
        Technical(T::Repair) => "drawing_repair",
        Technical(T::CenterEdges) => "drawing_center_edges",
        Technical(T::Symmetry) => "drawing_symmetry_axis",
        Technical(T::BoltCircle) => "drawing_bolt_circle",
        Technical(T::ArcLength) => "drawing_arc_length",
        Technical(T::JoggedRadius) => "drawing_jogged_radius",
        Technical(T::Datum) => "drawing_datum",
        Technical(T::Gdt) => "drawing_gdt",
        Technical(T::Surface) => "drawing_surface_texture",
        Technical(T::Edge) => "drawing_edge_requirement",
        Technical(T::Weld) => "drawing_weld",
        Technical(T::Balloon) => "drawing_balloon",
    }
}

pub(super) fn guide(world: &World, command: &NativeCommand) -> Option<&'static str> {
    use assembly::Command as A;
    use cam::{Command as C, Tab};
    use drawing_editor::Command as D;
    use NativeCommand as N;
    Some(match command {
        N::Assembly(A::Show(_) | A::Tab(assembly::Tab::Structure)) => "assembly_workspace",
        N::Assembly(A::Joint(assembly::joint::Command::Open(_))) => "assembly_joint",
        N::Assembly(A::Tab(assembly::Tab::Motion)) => "assembly_motion",
        N::Assembly(A::Tab(assembly::Tab::Inspect)) => "assembly_inspect",
        // Keep the result directly below Who moves? free of hover cards.
        // The Structure book remains available with the current reading.
        N::Assembly(A::Move(_) | A::ApplyTransform(..)) => "assembly_move",
        N::Assembly(A::Study(
            assembly::studies::Action::Create
            | assembly::studies::Action::Play
            | assembly::studies::Action::AddDriver
            | assembly::studies::Action::Capture,
        )) => "assembly_study",
        N::Assembly(A::Motion(assembly::motion::Action::Demo)) => "assembly_motion",
        N::Assembly(
            A::Components | A::Definitions | A::Add(_) | A::Ground(_) | A::Visibility(_),
        ) => "assembly_workspace",
        N::Browser(
            BrowserCommand::Expand(_) | BrowserCommand::Visibility(_) | BrowserCommand::Select(_),
        ) => "browser",
        N::Browser(BrowserCommand::Edit(_)) => "history_edit",
        N::BodyAppearance(
            _,
            Appearance::Details
            | Appearance::Reset
            | Appearance::Compare
            | Appearance::Reveal
            | Appearance::Info,
        ) => "appearance",
        N::BodyAppearance(_, Appearance::PrintSettings) | N::NamedView(_, View::PrintSettings) => {
            "print_prep"
        }
        N::BodyAppearance(_, Appearance::SlicerTarget) => "files_3mf",
        N::NamedView(
            _,
            View::Create
            | View::Capture
            | View::Recall
            | View::Rename
            | View::Save
            | View::Info
            | View::Preview
            | View::Back
            | View::Discard,
        ) => "views",
        N::NamedView(_, View::Parts(_)) => "print_parts",
        N::NamedView(_, View::Check | View::ApplyCorrections) => "print_prep",
        N::PrintIntent(_, Print::Modifier(_)) => "print_modifier",
        N::PrintIntent(_, Print::Height(_)) => "print_height",
        N::PrintIntent(_, Print::SavePreset | Print::DeletePreset | Print::Inherit) => {
            "print_presets"
        }
        N::PrintIntent(_, Print::Info | Print::Apply) => "print_prep",
        N::Presentation(Present::Configure | Present::Show | Present::Step) => "present",
        N::Drawing(D::Annotation(_, draw::Command::Tool(tool))) => drawing(*tool),
        N::Drawing(D::Annotation(
            _,
            draw::Command::TrySize
            | draw::Command::TryExample
            | draw::Command::TrialDiameter(_)
            | draw::Command::TryMate(_),
        )) => "drawing_mates",
        N::Drawing(D::AutoLayout) => "drawing_auto_layout",
        N::Drawing(D::Sheet | D::SheetChoice) => "drawing_sheet",
        N::Drawing(D::ViewChoice) => "drawing_projected_view",
        N::Drawing(D::Table(_)) => "drawing_tables",
        N::Mutation { operation, .. } => match operation.as_str() {
            "drawing_create_sheet" | "drawing_select_sheet" => "drawing_sheet",
            "drawing_delete_sheet" => "drawing_delete",
            "drawing_add_view" => "drawing_projected_view",
            _ => return None,
        },
        N::Cam(C::Tab(Tab::Setups) | C::New(Tab::Setups)) => "cam_new_setup",
        N::Cam(C::Tab(Tab::Tools) | C::New(Tab::Tools)) => "cam_tool_library",
        N::Cam(C::Tab(Tab::Toolpaths) | C::New(Tab::Toolpaths) | C::Generate) => "cam_toolpaths",
        N::Cam(
            C::Select(cam::Selection::Operation(id))
            | C::PickGeometry(cam::Selection::Operation(id), _),
        ) => cam::guide(world, *id)?,
        N::Cam(C::Select(cam::Selection::Tool(_))) => "cam_tool_library",
        N::Cam(C::Select(cam::Selection::Setup(_)) | C::SetupPage(_)) => "cam_work_zero",
        N::Workbench(Work::CamView(cam_view::Command::SimulationControls)) => "cam_cam_sim",
        N::Workbench(Work::CamView(cam_view::Command::Simulate)) => "cam_cam_sim",
        N::Workbench(Work::CamView(cam_view::Command::Nc(
            _,
            cam_view::nc_dialog::Command::Open,
        ))) => "cam_nc_sim",
        N::Workbench(Work::CamExport(cam_export::Command::Open)) => "cam_post_nc",
        N::Workbench(Work::CamExport(cam_export::Command::OpenEvents)) => "cam_post_events",
        N::Workbench(Work::Workspace(Workspace::Solid)) => "cam_return_model",
        N::Workbench(Work::Workspace(Workspace::Cam)) => "cam_new_setup",
        N::Workbench(Work::Workspace(Workspace::Drawing)) => "drawing_sheet",
        N::Drawing(D::SlideView(_) | D::RestoreSlide) => "drawing_slide",
        N::Drawing(D::SwapPreview | D::ApplySwap) => "drawing_order",
        N::Workbench(Work::DrawingFit | Work::DrawingZoom(_))
        | N::Drawing(D::Paper | D::PaperView(_) | D::EditPaperView | D::TryFullSize) => {
            "drawing_pdf"
        }
        N::Drawing(cmd) if drawing_editor::edits_view(world, cmd) => "drawing_pdf",
        // The imported landmarks sit directly above Fit on a short canvas.
        // The dial's book still opens the complete navigation guide.
        N::Fit if body_appearance::received::showing(world) => return None,
        N::Fit | N::Orient(_) | N::Workbench(Work::Navigation(_)) => "navigate",
        N::Undo | N::Redo => "undo",
        N::History(HistoryCommand::Rollback(_) | HistoryCommand::RollbackMarker) => "history",
        N::History(
            HistoryCommand::Edit(_)
            | HistoryCommand::Trace(_)
            | HistoryCommand::Rename(_)
            | HistoryCommand::Reorder { .. }
            | HistoryCommand::Delete(_),
        ) => "history_edit",
        N::File(FileCommand::OpenSavedCopy) => "startup",
        N::File(FileCommand::DuplicateCurrent) => "files_trial",
        N::File(
            FileCommand::New
            | FileCommand::Open
            | FileCommand::Documents(_)
            | FileCommand::Activate(_),
        ) => "files_new",
        N::File(FileCommand::Save | FileCommand::SaveAs | FileCommand::Rename) => "files_save",
        N::File(FileCommand::Close | FileCommand::CloseTab(_) | FileCommand::Exit) => "files_close",
        N::File(FileCommand::ReportMcp) => "mcp",
        N::File(FileCommand::ImportStep) => "files_step",
        N::File(FileCommand::Export(super::super::super::io::Format::Step, _)) => "files_step_out",
        N::File(FileCommand::Export(super::super::super::io::Format::Stl, _)) => "files_stl",
        N::File(FileCommand::Export(super::super::super::io::Format::ThreeMf, _)) => "files_3mf",
        N::File(FileCommand::ExportDrawing(super::super::super::drawing_output::Format::Svg)) => {
            "drawing_svg"
        }
        N::SixDof(_) => "mouse",
        N::File(FileCommand::ExportDrawing(super::super::super::drawing_output::Format::Dxf)) => {
            "drawing_export_drawing_dxf"
        }
        N::File(FileCommand::ExportDrawing(super::super::super::drawing_output::Format::Pdf)) => {
            "drawing_pdf"
        }
        N::File(FileCommand::PrintDrawing) => "drawing_print_drawing",
        N::File(FileCommand::ExportProfile) => "drawing_export_profile_dxf",
        N::File(
            FileCommand::ShowScripts | FileCommand::OpenScript | FileCommand::BrowseExamples,
        ) => "scripts",
        N::File(FileCommand::ShowSettings) => "settings",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn book_follows_the_tool_even_with_no_live_document() {
        let world = World::new();
        for (command, id) in [
            (
                NativeCommand::Drawing(drawing_editor::Command::Annotation(
                    17,
                    draw::Command::Tool(draw::Tool::Series(Layout::Baseline)),
                )),
                "drawing_baseline_dimension",
            ),
            (
                NativeCommand::Drawing(drawing_editor::Command::Annotation(
                    3,
                    draw::Command::Tool(draw::Tool::Technical(draw::TechnicalTool::BoltCircle)),
                )),
                "drawing_bolt_circle",
            ),
            (
                NativeCommand::Browser(BrowserCommand::Visibility(56)),
                "browser",
            ),
            (
                NativeCommand::PrintIntent(9, Print::SavePreset),
                "print_presets",
            ),
            (NativeCommand::NamedView(3, View::Recall), "views"),
            (
                NativeCommand::BodyAppearance(2, Appearance::PrintSettings),
                "print_prep",
            ),
            (
                NativeCommand::Assembly(assembly::Command::Study(assembly::studies::Action::Play)),
                "assembly_study",
            ),
            (
                NativeCommand::Cam(cam::Command::New(cam::Tab::Tools)),
                "cam_tool_library",
            ),
            (
                NativeCommand::Assembly(assembly::Command::Joint(assembly::joint::Command::Open(
                    None,
                ))),
                "assembly_joint",
            ),
            (
                NativeCommand::Workbench(Work::CamExport(cam_export::Command::OpenEvents)),
                "cam_post_events",
            ),
        ] {
            assert_eq!(guide(&world, &command), Some(id));
            assert!(limo_cad_help::guides::find(id).is_some());
        }
        assert!(guide(
            &world,
            &NativeCommand::Cam(cam::Command::Select(cam::Selection::Operation(42)))
        )
        .is_none());
    }
}
