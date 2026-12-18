//! Trusted local paths for immutable path-free boards; never changes board identity.
use crate::{Board, MAX_CONTROL_BYTES, Media, error, model::absolute};
use reel_workflow::{ErrorKind, Result, digest};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub const BOARD_SCHEMA: &str = "reel.workflow-board.v2";
pub const BINDINGS_SCHEMA: &str = "reel.workflow-preview-bindings.v1";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bindings {
    schema: String,
    board_pin: String,
    paths: BTreeMap<String, PathBuf>,
}

pub struct Input<'a> {
    pub path: &'a Path,
    pub sha256: &'a str,
}

/// Extract only this transport option; the existing host owns other options.
pub fn split_options(args: &[String]) -> Result<(Vec<String>, Option<Input<'_>>)> {
    let mut remaining = Vec::new();
    let mut binding = None;
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--preview-bindings" {
            if binding.is_some() || index + 2 >= args.len() {
                return Err(error(ErrorKind::Invalid, "board-preview-binding-option"));
            }
            binding = Some(Input {
                path: Path::new(&args[index + 1]),
                sha256: &args[index + 2],
            });
            index += 3;
        } else {
            remaining.push(args[index].clone());
            index += 1;
        }
    }
    Ok((remaining, binding))
}

/// Resolve path declarations only. Existing native/snapshot preview readers
/// remain the owners of ordinary-file checks, byte identity and access scope.
pub(crate) fn resolve(
    board: &Board,
    pin: &str,
    raw: &[u8],
    binding_pin: &str,
) -> Result<BTreeMap<String, Media>> {
    board.check()?;
    if board.schema != BOARD_SCHEMA {
        return Err(error(
            ErrorKind::Unsupported,
            "board-preview-binding-schema",
        ));
    }
    if raw.len() as u64 > MAX_CONTROL_BYTES || digest(raw) != binding_pin {
        return Err(error(ErrorKind::Integrity, "board-preview-binding-pin"));
    }
    let binding: Bindings = serde_json::from_slice(raw)
        .map_err(|_| error(ErrorKind::Invalid, "board-preview-binding-json"))?;
    if binding.schema != BINDINGS_SCHEMA
        || binding.board_pin != pin
        || !binding.paths.keys().eq(board.media.keys())
        || !binding.paths.values().all(|path| absolute(path))
    {
        return Err(error(ErrorKind::Conflict, "board-preview-binding-identity"));
    }
    Ok(board
        .media
        .iter()
        .map(|(key, media)| {
            let mut media = media.clone();
            media.path = binding.paths[key].clone();
            (key.clone(), media)
        })
        .collect())
}

pub(crate) fn unconfigured(board: &Board) -> Option<BTreeMap<String, Media>> {
    if board.schema == BOARD_SCHEMA && !board.media.is_empty() {
        None
    } else {
        Some(board.media.clone())
    }
}
