# Build a two-second scene

Use a synthetic cue so the same scene can be reviewed without any private
recording or footage.

| Step | Output and handoff |
| --- | --- |
| [PROSE](../../projects/prose/) | Draft the spoken line “A light comes on across the harbor.” Record it as an observation and flag that the line cannot identify who turned the light on. Hand that line and the two-second cue to SCENE. |
| [SCENE](../../projects/scene/) | Specify a single wide picture with the distant light visible. Review whether the image supports the observation without implying an actor. Hand the picture intention and cue timing to the assembly review. |
| [SCORE](../../projects/score/) | Mark the cue as explicit silence so no music supplies an unearned implication of danger. Record the silence decision in the score slot. |
| Assembly | Open the authored [graph fixture](fixtures/graph.json) in the [public workbench](https://giodl73-repo.github.io/REEL/). Select node mode and target `episode`, then inspect the closure and download the diagnostic JSON. |

This is a manual design handoff. The graph fixture models the slot decisions
and timing through synthetic asset declarations. The inspection should find
one picture and one narration reference, an explicit silence score slot, and
no selected VFX. The two-second event starts at zero. The graph contains no
media bytes, so this review establishes assembly structure only.
