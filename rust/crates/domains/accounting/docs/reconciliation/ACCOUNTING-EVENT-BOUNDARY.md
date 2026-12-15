# Accounting economic-event boundary

Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: opening 3,000 characters of each named design, not complete review. No upstream Rust files read. Proposed contracts are not verified APIs.

Supersedes any earlier proposal for a second universal event schema. Common Economic Events owns the generic event representation. Accounting accepts an authoritative event reference or canonical value with version and provenance, plus accounting context, policy version and evidence references. It returns an accounting decision, explanation and optional posting intention, not a replacement economic event. Domain facts remain authoritative at origin. Ledger services commit authorised intentions. No concrete Rust symbol names are asserted.

Migration: preserve spent/received compatibility through translation into canonical events once the upstream contract is available; do not invent a permanent substitute. Test equivalent events from different consumers, ambiguous recognition, unknown event versions, replay, and duplicate submission. Missing canonical contract is a dependency gap.
