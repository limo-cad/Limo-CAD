use super::input::Design;
pub(super) use limo_cad_session_publication::annie::finding::Candidate;

pub(super) fn for_design(design: &Design, practice: bool) -> Option<Candidate> {
    limo_cad_session_publication::annie::finding::for_model(design.model.as_deref()?, practice)
}
