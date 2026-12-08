# Evidence-bound singer-role defaults

`perform suggest-roles SESSION SCORE EVIDENCE DECISION CACHE CANDIDATE REPORT`
creates a separate `perform.performance-score-candidate.v1` file. It checks
that the selected original recording is present by exact cache hash, the
session and score match cached bytes, and the evidence names their exact
digests. It checks an exact excerpt and hash from the owner decision before
assigning a candidate lane to otherwise `unknown`, source-linked notes.
Existing non-unknown lanes are held. The command refuses to overwrite outputs.

The V1 evidence contract supports only a whole-song role described by an
owner decision. This fits Guajiro's selected anonymous older male Golden as a
**starting candidate**. It does not prove each phrase has one role, identify a
real singer, choose an engine voice, or grant use rights. The producer must
listen and change exceptions in the performance-score candidate. Future V2
rules need per-occurrence overrides and overlapping-role evidence for Pregón
and duet/chorus songs; they should retain all conflicting evidence.

The [evidence schema](../schemas/role-default-evidence-v1.schema.json) and
[report schema](../schemas/role-default-report-v1.schema.json) define the
portable files. Project-owned song bytes and decisions stay outside PERFORM.
