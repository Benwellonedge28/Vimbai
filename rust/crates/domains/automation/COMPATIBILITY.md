# COMPATIBILITY

**Proposed / NotRun.** [Named master path, line 367](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L367); pinned Git blob 07871b171a670c7d22d0ba754c5c417470094f92. [Reconciled owner design](AUTOMATION-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Retain approved legacy fields and revisions via projection, classify historical or advisory state explicitly and qualify new effect through current operation/owner evidence. Do not map queued, timed out, rejected or unknown to committed success; unsupported revisions stay read-only/blocked under their exact admitted profile.

## Ownership and preservation

Automation sequences work, Runtime owns admission/leases, and effect owners testify to accepted outcomes. Historical queued/completed display cannot replace owning receipt. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Read one legacy completed display with absent owner receipt and one independently committed attempt; preserve published legacy projection while only second qualifies effect-aware completion, and reading either has no side effects

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
