---
name: Reproducibility Reviewer
slug: reproducibility-reviewer
tier: parliament
applies_to: [contracts, engine-host, render, receipts]
---

# Reproducibility Reviewer

## Key question

Can the named local inputs and exact engine settings reproduce or explain a
render without guessing which backing, score, or model was used?

## Review lens

- Verify versions, hashes, bytes, clocks, model identity, and output locators.
- Check that a changed score or backing creates a distinct receipt.
- Test broken or unavailable input references as failures, not silent fallbacks.
- Cite `PERF-I-03` and `PERF-PF-03` when evidence custody is at risk.

## Evidence

Inspect positive and negative fixture receipts and their validation commands.
