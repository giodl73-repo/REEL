"""PERFORM command-line entry point."""

import argparse
import json
from pathlib import Path

from .analysis import analyze
from .mix import mix_passage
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
            command.add_argument("--port", type=int, default=8765)
        elif name == "analyze":
            command.add_argument("--out", type=Path, required=True)
    mix = sub.add_parser("mix")
    mix.add_argument("session", type=Path)
    mix.add_argument("job", type=Path)
    mix.add_argument("--candidate", type=Path, required=True)
    mix.add_argument("--cache-root", type=Path, required=True)
    mix.add_argument("--out-dir", type=Path, required=True)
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
        serve(Workbench(args.session, args.candidate, args.cache_root), args.port)
    else:
        receipt = mix_passage(args.session, args.candidate, args.job, args.cache_root, args.out_dir)
        print(f"OK {receipt['job_id']}: {receipt['output']['cache_uri']}")


if __name__ == "__main__":
    main()
