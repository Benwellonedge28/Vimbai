# allocation model

**Proposed / NotRun.** [Named master path, line 3038](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3038); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Propose splits to exact scoped obligations retaining unapplied residual.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Allocate 40 and 30 from 100, retain 30; exceeding 100 refuses whole group.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns supplier payment allocation cap.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:107` (`pub fn purchases_control_summary(`): The control summary function provides aggregate observation separate from specific creditor account records.

Revision 57 source observation at 2187ba166dcc (blob 4cab72aebf8666ae5292c9546246b314e35af947): Allocation and settlement are documented separately.
Proposed qualified behavior: Validate both eligible external evidence and available open-item remainder; one application per stable ID and exact currency, no auto-offset.

Reconciliation rule: Allocation read metadata must link observed application to original obligation identity and distinguish unallocated observation from qualified application.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
supplier payment allocation cap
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

File-specific proposed acceptance (NotRun): Given mock observation value 20 and two equal obligations but no allocation link, return unapplied observation and both obligation identities without selecting one.

Proposed acceptance IDs IRX02, IRX03, IRX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]