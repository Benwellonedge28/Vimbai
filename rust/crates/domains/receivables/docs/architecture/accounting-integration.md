# accounting integration

**Proposed / NotRun.** [Named master path, line 3344](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3344); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Send exact authorized evidence with original key and retain ownership boundaries.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Lost response resolves original Ledger result rather than posting again.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns receivable-to-Accounting evidence handoff.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:98` (`pub fn control_summary(`): The receivable control-summary operation computes an owner-held aggregate separate from other accounting owners.

Revision 57 source observation at 2187ba166dcc (blob ff4fdbcb44254d49857ac3c729f694d843b8cdff): The design names Accounting integration separately.
Proposed qualified behavior: Supply immutable issued invoice, accepted application receipts and explicit differences; obtain authoritative adjustment/posting readback instead of inferring it.

Reconciliation rule: Retain operational summary cut and independent accounting observation identity; same balance or display timestamp cannot establish correspondence.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
receivable-to-Accounting evidence handoff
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

File-specific proposed acceptance (NotRun): Return a mocked AR summary 75 and an accounting summary 75 but with different source cuts; report amount match and comparison incomplete.

Proposed acceptance IDs IRX02, IRX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]