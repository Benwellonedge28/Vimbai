# concurrency model

**Proposed / NotRun.** [Named master path, line 3348](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3348); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Apply exact residual checks and expected revision in one atomic decision.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

At most one full allocation wins when both exceed combined available remainder.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns native allocation writer discipline.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:156` (`pub fn debtor_balance(`): The debtor balance projection is a separate read operation for identified debtor records.

Revision 57 source observation at 2187ba166dcc (blob 30fd348d22e5917ecb544d97a154dbb859f8b6d3): Receivables has a concurrency design.
Proposed qualified behavior: Use Safe Rust and fenced compare-and-swap in persistent storage; lock receipt and item keys in canonical order and keep unknown/late receipts resumable.

Reconciliation rule: Retain the exact observation cut of an outstanding-item view under concurrent record updates; do not compute a report from mixed revisions without qualification.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
native allocation writer discipline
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

File-specific proposed acceptance (NotRun): Mock snapshot C1 with balance 40 and update to C2 balance 42 while rendering; return consistent C1 or explicit refresh, not C1 identity with C2 amount.

Proposed acceptance IDs IRX03, IRX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]