# domain boundaries

**Proposed / NotRun.** [Named master path, line 3030](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3030); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Own operational creditor obligations; Procurement owns orders, Inventory receipts, Payments observations and Accounting recognition.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Receipt association neither endorses invoice taxes nor writes stock.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns ownership of liabilities, payment and accounting.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/expenses.rs:124` (`pub fn list_expense_claims(`): Expense claims are exposed by their own module rather than derived from purchase ledger rows.

Revision 57 source observation at 2187ba166dcc (blob da210dfad69c9018ac7cd987e532993183b3e860): Payables domain boundaries have a dedicated design.
Proposed qualified behavior: Payables owns obligations and authorized allocations; no grant, bank transfer, tax rule or posted journal is implied by a bill approval.

Reconciliation rule: Keep expense claim record identity and reviewed evidence independently from purchase invoice obligations, even if values or reference strings happen to match.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
ownership of liabilities, payment and accounting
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

File-specific proposed acceptance (NotRun): Given same synthetic reference label on expense claim E1 and purchase invoice P1, listing retains distinct record types and neither alone supplies evidence of the other.

Proposed acceptance IDs IRX02, IRX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]