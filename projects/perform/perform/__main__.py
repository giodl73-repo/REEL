"""PERFORM command-line entry point."""

import argparse
import hashlib
import json
from pathlib import Path

from .analysis import analyze
from .assembly import assemble_song
from .mix import mix_passage
from .model_registry import register_model, verify_model
from .openutau_engine import render_openutau
from .performance_score import apply_score_candidate, export_ustx, import_ustx, relationship_summary, validate_performance_score
from .preview import prepare_openutau_preview, render_openutau_preview
from .render_audit import audit_dry_render
from .server import Workbench, serve
from .source_pitch_audit import audit_source_pitch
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
            command.add_argument("--audition-receipt", type=Path)
            command.add_argument("--dry-audit", type=Path, action="append", default=[])
            command.add_argument("--source-pitch-audit", type=Path)
            command.add_argument("--preview-profile", type=Path)
            command.add_argument("--preview-out-root", type=Path)
            command.add_argument("--preview-runtime-root", type=Path)
            command.add_argument("--preview-singer-root", type=Path)
            command.add_argument("--preview-vocoder-root", type=Path)
            command.add_argument("--port", type=int, default=8765)
        elif name == "analyze":
            command.add_argument("--out", type=Path, required=True)
    mix = sub.add_parser("mix")
    mix.add_argument("session", type=Path)
    mix.add_argument("job", type=Path)
    mix.add_argument("--candidate", type=Path, required=True)
    mix.add_argument("--cache-root", type=Path, required=True)
    mix.add_argument("--out-dir", type=Path, required=True)
    assembly = sub.add_parser("assemble-song")
    assembly.add_argument("job", type=Path)
    assembly.add_argument("--cache-root", type=Path, required=True)
    assembly.add_argument("--out-dir", type=Path, required=True)
    dry_audit = sub.add_parser("audit-dry")
    dry_audit.add_argument("session", type=Path)
    dry_audit.add_argument("mix_job", type=Path)
    dry_audit.add_argument("--candidate", type=Path, required=True)
    dry_audit.add_argument("--cache-root", type=Path, required=True)
    dry_audit.add_argument("--out", type=Path, required=True)
    source_pitch = sub.add_parser("audit-source-pitch")
    source_pitch.add_argument("session", type=Path)
    source_pitch.add_argument("--performance-score", type=Path, required=True)
    source_pitch.add_argument("--cache-root", type=Path, required=True)
    source_pitch.add_argument("--out", type=Path, required=True)
    preview = sub.add_parser("preview-openutau")
    preview.add_argument("session", type=Path)
    preview.add_argument("--candidate", type=Path, required=True)
    preview.add_argument("--performance-score", type=Path, required=True)
    preview.add_argument("--score-candidate", type=Path, required=True)
    preview.add_argument("--profile", type=Path, required=True)
    preview.add_argument("--cache-root", type=Path, required=True)
    preview.add_argument("--out-root", type=Path, required=True)
    preview.add_argument("--prepare-only", action="store_true")
    preview.add_argument("--runtime-root", type=Path)
    preview.add_argument("--singer-root", type=Path)
    preview.add_argument("--vocoder-root", type=Path)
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
    registered = sub.add_parser("register-model")
    registered.add_argument("--model-root", type=Path, required=True)
    registered.add_argument("--model-id", required=True)
    registered.add_argument("--component-kind", choices=("singer", "vocoder"), default="singer")
    registered.add_argument("--voice-kind", choices=("synthetic", "human", "none"), required=True)
    registered.add_argument("--source-archive", type=Path, required=True)
    registered.add_argument("--license-ref", required=True)
    registered.add_argument("--cache-root", type=Path, required=True)
    registered.add_argument("--out", type=Path, required=True)
    model_check = sub.add_parser("verify-model")
    model_check.add_argument("bundle", type=Path)
    model_check.add_argument("--model-root", type=Path, required=True)
    model_check.add_argument("--cache-root", type=Path, required=True)
    engine = sub.add_parser("render-openutau")
    engine.add_argument("job", type=Path)
    engine.add_argument("--singer-bundle", type=Path, required=True)
    engine.add_argument("--vocoder-bundle", type=Path, required=True)
    engine.add_argument("--runtime-root", type=Path, required=True)
    engine.add_argument("--singer-root", type=Path, required=True)
    engine.add_argument("--vocoder-root", type=Path, required=True)
    engine.add_argument("--cache-root", type=Path, required=True)
    engine.add_argument("--out-dir", type=Path, required=True)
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
                        args.performance_score, args.score_candidate,
                        args.audition_receipt, args.dry_audit,
                        args.preview_profile, args.preview_out_root, args.preview_runtime_root,
                        args.preview_singer_root, args.preview_vocoder_root,
                        source_pitch_audit_path=args.source_pitch_audit), args.port)
    elif args.command == "mix":
        receipt = mix_passage(args.session, args.candidate, args.job, args.cache_root, args.out_dir)
        print(f"OK {receipt['job_id']}: {receipt['output']['cache_uri']}")
    elif args.command == "assemble-song":
        receipt = assemble_song(args.job, args.cache_root, args.out_dir)
        print(f"OK {receipt['job_id']}: {receipt['source_event_count']} events -> {receipt['output']['cache_uri']}")
    elif args.command == "audit-dry":
        report = audit_dry_render(args.session, args.candidate, args.mix_job, args.cache_root, args.out)
        print(f"OK {report['mix_job_id']}: {report['summary']['notes']} notes, {report['summary']['isolated_low_energy_slots']} low-energy prompts")
    elif args.command == "audit-source-pitch":
        report = audit_source_pitch(args.session, args.performance_score, args.cache_root, args.out)
        print(f"OK {report['session_id']}: {report['summary']['notes']} notes, {report['summary']['register-disagreement-review']} register prompts")
    elif args.command == "preview-openutau":
        common = (args.session, args.candidate, args.performance_score,
                  args.score_candidate, args.profile, args.cache_root, args.out_root)
        if args.prepare_only:
            plan, output_dir = prepare_openutau_preview(*common)
            print(f"OK {plan['preview_id']}: plan -> {output_dir}")
        else:
            if not all((args.runtime_root, args.singer_root, args.vocoder_root)):
                parser.error("rendering requires runtime, singer and vocoder roots")
            receipt = render_openutau_preview(*common, args.runtime_root,
                                              args.singer_root, args.vocoder_root)
            print(f"OK {receipt['preview_id']}: {receipt['mix_output']['cache_uri']}")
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
    elif args.command == "export-ustx":
        session, score = read_json(args.session), read_json(args.score)
        validate_performance_score(session, score)
        if args.candidate:
            candidate = read_json(args.candidate)
            score = apply_score_candidate(session, score, candidate,
                                          hashlib.sha256(args.score.read_bytes()).hexdigest())
        export_ustx(session, score, args.out)
        print(f"OK {score['score_id']}: unselected USTX -> {args.out}")
    elif args.command == "register-model":
        bundle = register_model(args.model_root, args.cache_root, model_id=args.model_id,
                                voice_kind=args.voice_kind, component_kind=args.component_kind,
                                source_archive=read_json(args.source_archive),
                                license_ref=args.license_ref, output=args.out)
        print(f"OK {bundle['model_id']}: {len(bundle['files'])} cached files, {bundle['total_bytes']} bytes")
    elif args.command == "render-openutau":
        receipt = render_openutau(args.job, args.singer_bundle, args.vocoder_bundle,
                                  args.runtime_root, args.singer_root, args.vocoder_root,
                                  args.cache_root, args.out_dir)
        print(f"OK {receipt['job_id']}: {receipt['frames']} frames -> {receipt['dry_vocal']['cache_uri']}")
    else:
        bundle = read_json(args.bundle)
        verify_model(bundle, args.model_root, args.cache_root)
        print(f"OK {bundle['model_id']}: {len(bundle['files'])} installed and cached files verified")


if __name__ == "__main__":
    main()
