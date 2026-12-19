//! Canonical offline authoring operations used by native editors.

use reel_music_contract::editor::EditorOperations;

pub fn offline_editor_operations() -> EditorOperations {
    EditorOperations {
        export_notes: crate::note_editor::export_bytes,
        propose_notes: crate::note_editor::propose_bytes,
        export_underlay: crate::underlay_editor::export_bytes,
        propose_underlay: crate::underlay_editor::propose_bytes,
    }
}
