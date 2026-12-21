# invoice intake model

**Proposed / NotRun.** [Named master path, line 3035](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3035); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Validate exact edition, publisher, digest, unique booking scope and typed line amounts before staging.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Same identity, changed digest goes to conflict review, not duplicate recognition.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns immutable supplier invoice intake.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:67` (`pub fn record_transaction(`): The purchases ledger has a record transaction function under its operational owner boundary.

Revision 57 source observation at 2187ba166dcc (blob f68e9d51e8e96162a65422c00a3ca96d17d2d659): Supplier invoice intake is distinct from matching.
Proposed qualified behavior: Stage source document digest, issuer identity, original invoice ID, currency and accepted evidence; conflicting reimport quarantines without overwriting.

Reconciliation rule: A purchase invoice intake preserves supplier-document identity and edition independently from operational obligation reference; duplicate display numbers are not proof of duplication.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
immutable supplier invoice intake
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

File-specific proposed acceptance (NotRun): Given synthetic supplier invoices D1 and D2 with same displayed number and different supplier references, retain both intake identities and no implied obligation until supporting evidence exists.

Proposed acceptance IDs IRX05, IRX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]