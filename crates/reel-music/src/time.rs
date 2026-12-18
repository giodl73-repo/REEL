//! Compatibility imports for the shared REEL music timing contract.
pub(crate) use reel_music_contract::time::validate_ordered_nonoverlapping;
pub use reel_music_contract::time::{AudioTimebase, MusicalTimebase, RoundingMode, SampleRange};
