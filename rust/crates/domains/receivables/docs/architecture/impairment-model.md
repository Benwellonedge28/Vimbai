# impairment model

**Proposed / NotRun.** [Named master path, line 3338](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3338); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Compose advisory estimates from qualified risk assumptions; Accounting owns recognition.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Estimate without owner receipt does not become posted allowance.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns impairment and allowance state.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/provision.rs:111` (`pub fn list_provision_policies(`): The provision module lists policy record metadata separately from debtor assessments and provision calculations.

Revision 57 source observation at 2187ba166dcc (blob 71103415d6b5af3dc3d62089568f9752a710cac3): The design distinguishes impairment modeling.
Proposed qualified behavior: Attach policy and qualitative evidence per as-of scope, and keep original due separate from allowance until separately authorized write-off.

Reconciliation rule: Keep policy edition reference and independently observed assessment record separate in the review model; policy existence cannot establish qualification of impairment decision.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
impairment and allowance state
   ↓
qualified issuing, application and reporting consumers
```

# Scalability

No semantic limit is imposed on qualified documents, evidence items or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Mock policy P revision one present, assessment record unavailable; present policy metadata and incomplete assessment without asserting a financial treatment.

Proposed acceptance IDs IRX12, IRX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]