# payment planning model

**Proposed / NotRun.** [Named master path, line 3040](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3040); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Compute candidate schedule using exact obligations, due cuts and explicit affordability assumptions.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Plan remains advisory; no movement of money or settled status.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns supplier due and cash plan advice.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob 323510d01731806a650061afc3a4bdbe47235bfe): The design distinguishes payment planning.
Proposed qualified behavior: State projected dates, priority and assumptions; plan preparation and approval never initiates payment or lowers amount owed.

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:754` (`pub fn due_plan(rows: &[Value], today: &str) -> Value {`): The due plan is computed from supplied rows and a date argument.

Reconciliation rule: Report due plan as a candidate schedule with exact input cut, source reference and computation date, not as settlement status.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
supplier due and cash plan advice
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

File-specific proposed acceptance (NotRun): Calculate a due list from synthetic rows as of June one and June two; both carry distinct calculation dates and neither implies actual settlement.

Proposed acceptance IDs IRX02, IRX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
