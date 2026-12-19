//! Explicit authority to admit exact job resources.

use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceRole {
    Input,
    Tool,
    InstalledTool,
    Checkpoint,
}
pub trait ResourceAuthority {
    fn require(&self, role: ResourceRole, sha256: &str, bytes: u64) -> Result<()>;
}
