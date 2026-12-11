#!/usr/bin/env bash
set -euo pipefail

brew install ffmpeg
runtime="$(brew --prefix ffmpeg)/bin"
ffmpeg_version="$("$runtime/ffmpeg" -version)"
ffprobe_version="$("$runtime/ffprobe" -version)"
printf '%s\n' "$ffmpeg_version" | grep -E '^ffmpeg version 9\.1([[:space:].-]|$)'
printf '%s\n' "$ffprobe_version" | grep -E '^ffprobe version 9\.1([[:space:].-]|$)'
printf '%s\n' "$runtime" >> "$GITHUB_PATH"
