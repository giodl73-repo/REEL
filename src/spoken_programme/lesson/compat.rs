use std::time::Duration;

use anyhow::Result;
use reel_music::{score_validation::operations, validation_inputs::ValidationInputs};
use reel_music_contract::validation_input::ValidationInput;

use super::{CaptureScoreBytes, Inputs, Prepared, Request, prepare_with_operations};

fn admit_score_inputs<'a>(capture: &'a mut CaptureScoreBytes<'a>) -> Box<dyn ValidationInput + 'a> {
    Box::new(ValidationInputs::admitted(capture))
}

pub fn prepare<'a>(
    request: Request,
    inputs: Inputs<'a>,
    timeout: Duration,
) -> Result<Prepared<'a>> {
    prepare_with_operations(&operations(), admit_score_inputs, request, inputs, timeout)
}
