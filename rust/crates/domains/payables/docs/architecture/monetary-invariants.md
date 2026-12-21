# monetary invariants

**Proposed / NotRun.** [Named master path, line 3044](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3044); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Preserve exact Money/currency and approved rounding or FX witness across line and total roles.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Mixed denominations without qualified rate refuse aggregation and never assume parity.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns supplier amount conservation.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:99` (`fields.insert("balance".into(), wire(&after));`): The transaction record includes a derived amount encoded using the Common exact wire helper.

Revision 57 source observation at 2187ba166dcc (blob 479ccad886f40500dba5487d012823e54803176d): The design records a monetary invariant lane.
Proposed qualified behavior: Track exact face, credits, applications and residual by original currency; reject negative remaining unless typed credit, and never mix without approved rates.

Reconciliation rule: Keep exact amount and currency as distinct typed fields in payable record diagnostics, never combining totals from incomparable currency basis.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
supplier amount conservation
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

File-specific proposed acceptance (NotRun): Provide two synthetic creditor records with equal nominal values but distinct currencies; readback retains exact amounts and separate totals, combined value unavailable.

Proposed acceptance IDs IRX03, IRX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]