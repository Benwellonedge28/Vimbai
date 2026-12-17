# SECURITY

**Proposed / NotRun.** [Named master path, line 365](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L365); pinned Git blob 07871b171a670c7d22d0ba754c5c417470094f92. [Reconciled owner design](AUTOMATION-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Require immutable PlanRevision, exact operation digest, current caller/delegation proof, scoped authority revision and runtime fence before each protected dispatch; Security decides protection, Runtime owns claim and receiving domain owns effect. Deny on any missing binding, retaining only approved diagnostics; an accepted action cannot be undone by subsequent disclosure refusal.

## Ownership and preservation

Automation sequences work, Runtime owns admission/leases, and effect owners testify to accepted outcomes. Historical queued/completed display cannot replace owning receipt. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Schedule two steps under approved delegation, independently revoke before second acceptance and verify only first owner receipt persists with no second dispatch; restrict subsequent read of first receipt without changing outcome

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
