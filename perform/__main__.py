"""PERFORM command-line entry point."""

import argparse
import hashlib
import json
from pathlib import Path

from .analysis import analyze
from .mix import mix_passage
from .performance_score import apply_score_candidate, export_ustx, import_ustx, relationship_summary, validate_performance_score
from .server import Workbench, serve
from .session import read_json, validate_session, verify_asset


def main():
    parser = argparse.ArgumentParser(prog="perform")
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("validate", "analyze", "serve"):
        command = sub.add_parser(name)
        command.add_argument("session", type=Path)
        command.add_argument("--cache-root", type=Path, required=True)
        if name == "serve":
            command.add_argument("--candidate", type=Path, required=True)
            command.add_argument("--performance-score", type=Path)
            command.add_argument("--score-candidate", type=Path)
            command.add_argument("--port", type=int, default=8765)
        elif name == "analyze":
            command.add_argument("--out", type=Path, required=True)
    mix = sub.add_parser("mix")
    mix.add_argument("session", type=Path)
    mix.add_argument("job", type=Path)
    mix.add_argument("--candidate", type=Path, required=True)
    mix.add_argument("--cache-root", type=Path, required=True)
    mix.add_argument("--out-dir", type=Path, required=True)
    imported = sub.add_parser("import-ustx")
    imported.add_argument("session", type=Path)
    imported.add_argument("--source-key", required=True)
    imported.add_argument("--language", choices=("es", "en"), required=True)
    imported.add_argument("--cache-root", type=Path, required=True)
    imported.add_argument("--out", type=Path, required=True)
    exported = sub.add_parser("export-ustx")
    exported.add_argument("session", type=Path)
    exported.add_argument("score", type=Path)
    exported.add_argument("--candidate", type=Path)
    exported.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    if args.command in ("validate", "analyze"):
        session = read_json(args.session)
        validate_session(session)
        for source in session["sources"].values():
            verify_asset(args.cache_root, source)
        if args.command == "analyze":
            args.out.parent.mkdir(parents=True, exist_ok=True)
            report = analyze(session)
            args.out.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
            print(f"OK {session['session_id']}: {len(report['findings'])} review findings -> {args.out}")
        else:
            print(f"OK {session['session_id']}: {len(session['events'])} events, {len(session['sources'])} verified sources")
    elif args.command == "serve":
        serve(Workbench(args.session, args.candidate, args.cache_root,
                        args.performance_score, args.score_candidate), args.port)
    elif args.command == "mix":
        receipt = mix_passage(args.session, args.candidate, args.job, args.cache_root, args.out_dir)
        print(f"OK {receipt['job_id']}: {receipt['output']['cache_uri']}")
    elif args.command == "import-ustx":
        session = read_json(args.session)
        validate_session(session)
        if args.source_key not in session["sources"]:
            parser.error(f"source key absent from session: {args.source_key}")
        source_path = verify_asset(args.cache_root, session["sources"][args.source_key])
        score = import_ustx(session, args.source_key, source_path, args.language)
        args.out.parent.mkdir(parents=True, exist_ok=True)
        if args.out.exists():
            parser.error(f"refusing to overwrite: {args.out}")
        args.out.write_text(json.dumps(score, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(relationship_summary(session, score)))
    else:
        session, score = read_json(args.session), read_json(args.score)
        validate_performance_score(session, score)
        if args.candidate:
            candidate = read_json(args.candidate)
            score = apply_score_candidate(session, score, candidate,
                                          hashlib.sha256(args.score.read_bytes()).hexdigest())
        export_ustx(session, score, args.out)
        print(f"OK {score['score_id']}: unselected USTX -> {args.out}")


if __name__ == "__main__":
    main()
