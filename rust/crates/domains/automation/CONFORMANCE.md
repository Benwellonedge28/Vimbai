# CONFORMANCE

**Proposed / NotRun.** [Named master path, line 368](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L368); pinned Git blob 07871b171a670c7d22d0ba754c5c417470094f92. [Reconciled owner design](AUTOMATION-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Require exact CandidateDigest, ProfileId, WorkflowRevision and independent observations from Runtime, Security and receiving effect owner; separate deterministic model fixtures from real provider evidence. Missing mandatory evidence, refusal parity, recovery, or cancellation qualification blocks that profile.

## Ownership and preservation

Automation sequences work, Runtime owns admission/leases, and effect owners testify to accepted outcomes. Historical queued/completed display cannot replace owning receipt. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Run scenario design with scheduler acceptance, pre-effect refusal and separately interrupted confirmation; record one effect through the original owner, zero effects in refusal and Not Run for a skipped real-provider fixture; stub results cannot qualify provider

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
