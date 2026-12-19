//! Default offline implementation for existing library callers.

use super::{Editor, Profile, Result};

impl Editor {
    pub fn open(profile: Profile) -> Result<Self> {
        Self::open_with_operations(profile, reel_music::editor::offline_editor_operations())
    }
}
