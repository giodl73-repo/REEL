// Read-only handoff resolution over the current sanitized observation. No I/O.
import {decodeHandoff} from './folio-review-handoff.mjs';
import {matchReference} from './board-references.mjs';
import capabilities from './reader-capabilities.json' with {type: 'json'};

export function referenceKind(target) {
  if (!Object.hasOwn(target, 'schema')) return 'picture';
  if (target.schema === 'reel.workflow-comparison-reference.v1') return 'comparison';
  if (target.schema === 'reel.workflow-cue-reference.v1') return 'recording';
  throw new Error('This review target schema is not supported by this REEL reader.');
}

export function resolveHandoff(raw, context) {
  const handoff = decodeHandoff(raw);
  if (handoff.reader !== capabilities.reader) throw new Error('This handoff requires a different installed reader.');
  if (!context.data) throw new Error('Open the original pinned board before opening a Folio handoff.');
  const kind = referenceKind(handoff.target);
  if (!capabilities.formats[context.data.format]?.includes(kind)) throw new Error('This board does not support the requested review capability. No substitute was opened.');
  // New cross-application envelopes always carry exact board/unit identities;
  // the manual reference reader alone retains its older unique-match support.
  const required = ['project', 'work_id', 'source_commit', 'board_pin', ...(kind === 'recording' ? [] : ['unit_id'])];
  if (!required.every(key => typeof handoff.target[key] === 'string' && handoff.target[key].length)) throw new Error('The handoff is missing an exact board or item identity.');
  const selection = matchReference(JSON.stringify(handoff.target), context);
  return {handoff, selection};
}

export function resolveReviewInput(raw, context) {
  if (typeof raw !== 'string' || raw.length > 65536) throw new Error('Review input is too large. Paste a bounded review reference or Folio handoff.');
  let value;
  try { value = JSON.parse(raw); } catch { return {selection: matchReference(raw, context), handoff: null}; }
  if (typeof value?.schema === 'string' && value.schema.startsWith('folio.review-handoff.')) return resolveHandoff(raw, context);
  return {selection: matchReference(raw, context), handoff: null};
}

export function handoffFromFragment(fragment) {
  if (fragment.length > 90000) throw new Error('The Folio handoff link is too large.');
  const params = new URLSearchParams(fragment.replace(/^#/, ''));
  if (!params.has('folio-handoff')) return null;
  const values = params.getAll('folio-handoff'), code = values[0];
  if (values.length !== 1 || code.length > 87384 || !/^[A-Za-z0-9_-]+(?![\s\S])/.test(code)) throw new Error('The Folio handoff link is damaged or too large. Paste its original handoff data.');
  const bytes = Uint8Array.from(atob(code.replaceAll('-', '+').replaceAll('_', '/')), c => c.charCodeAt(0));
  decodeHandoff(bytes);
  return new TextDecoder('utf-8', {fatal: true, ignoreBOM: true}).decode(bytes);
}
