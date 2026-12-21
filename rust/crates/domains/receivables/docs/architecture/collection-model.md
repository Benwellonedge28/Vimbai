# collection model

**Proposed / NotRun.** [Named master path, line 3340](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3340); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Stage proposed contact behind independent purpose/channel/consent authority.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Withdrawn permission stops dispatch but does not change debt history.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns collection tracking and action boundary.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:156` (`pub fn debtor_balance(`): The sales-ledger module exposes a debtor-specific balance independently from other operations.

Revision 57 source observation at 2187ba166dcc (blob e1cae01044d8309d016dd13984acf602e492215d): The design separates collection from receivable ownership.
Proposed qualified behavior: Reminders consume a scoped, fresh, qualified forecast or ageing snapshot; no outreach or money collection merely because of application status.

Reconciliation rule: Administrative collection-queue views retain source obligation identity and observation cut; displayed balance does not qualify external collection or payment.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
collection tracking and action boundary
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

File-specific proposed acceptance (NotRun): List mock debtor obligation R1 with due date and balance but no collection activity evidence; show outstanding observation and no external activity status.

Proposed acceptance IDs IRX10, IRX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]