//! Music-side operations required by the FFmpeg repair renderer.

use std::path::Path;

use anyhow::Result;

use crate::{edl::EditDecisionList, evidence::WriteReport};

pub type LoadValidatedEdl = fn(&Path, &Path) -> Result<EditDecisionList>;
pub type WriteCandidateEvidence = fn(&Path, &Path, &Path, &Path, &str) -> Result<WriteReport>;
pub type CheckCandidateEvidence = fn(&Path, &Path, &Path, &Path) -> Result<WriteReport>;

pub struct RepairOperations {
    pub load_validated_edl: LoadValidatedEdl,
    pub write_candidate_evidence: WriteCandidateEvidence,
    pub check_candidate_evidence: CheckCandidateEvidence,
}
