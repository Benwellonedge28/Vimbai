# MIGRATION

**Proposed / NotRun.** [Named master path, line 366](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L366); pinned Git blob 07871b171a670c7d22d0ba754c5c417470094f92. [Reconciled owner design](AUTOMATION-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Inventory definitions, triggers, occurrence identities, claims, checkpoints and owner outcomes at scoped MigrationCut; prove one-to-one mapping plus original outcome resolution; fence old workers and publish only an approved complete mapping. Park ambiguous attempts under original ID; source remains retained and no workflow replays on translation failure.

## Ownership and preservation

Automation sequences work, Runtime owns admission/leases, and effect owners testify to accepted outcomes. Historical queued/completed display cannot replace owning receipt. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Compare mapped recurring occurrence, unresolved effect and legacy claim while switching generation; exactly one matching occurrence resumes, unresolved attempt is parked, stale claim cannot publish and retained source remains readable

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
