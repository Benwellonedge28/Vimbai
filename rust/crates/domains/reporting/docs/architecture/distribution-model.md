# distribution model

**Proposed / NotRun.** [Named master path, line 3310](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3310); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Distribution uses current recipient permission and exact artifact version distinct from report generation permission

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

After user access revocation, generated artifact stays stored but cannot be sent.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns recipient authorization and delivery state.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 0b4fdc33272e8ab8a9782309eca1f65a8f3e6fb2): Distribution permission is separate from generation.
Proposed protected behavior: Store destination-scoped acceptance and delivery evidence under edition digest; late revocation blocks undispatched targets.

Observed pinned source `rust/crates/domains/reporting/src/distribution.rs:281` (`pub fn list_logs(`): Distribution owner exposes a separate log query.

Reconciliation rule: Keep distribution attempt identity distinct from accepted delivery reference and report edition; list presence is not receipt proof.

# Integration

```text
authorized scoped source evidence
   ↓
recipient authorization and delivery state
   ↓
qualified assurance and reporting consumers
```

# Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Read a mock distribution log with attempted status and absent acceptance receipt; present attempted only, no verified delivery.

Proposed acceptance IDs ASX08, ASX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
