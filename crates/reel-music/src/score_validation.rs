//! Music implementation of score validation operations.

use reel_music_contract::score_validation::ScoreValidationOperations;

use crate::{export, model};

pub fn operations() -> ScoreValidationOperations {
    ScoreValidationOperations {
        validate_plan: export::validate_from,
        load_plan: export::load_from,
        validate_model: model::validate_from,
        load_model: model::load_from,
    }
}
