# offline model

**Proposed / NotRun.** [Named master path, line 3047](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3047); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Preserve offline stage intent and grant as provisional, separate from acknowledged owner result.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Expired offline grant cannot transition to accepted settlement upon reconnect.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns supplier-side offline drafts and reconnect.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/expenses.rs:88` (`fields.insert("status".into(), json!(PENDING));`): The expense service records pending as an explicit new claim state.

Revision 57 source observation at 2187ba166dcc (blob 7ebcc16171104f8f26e4ee52ab74e49aaa4d8cfc): The design includes local draft operation.
Proposed qualified behavior: Offline acceptance is provisional; submit original operation and recheck Book, authorization, accessible attachment and expected obligation before acceptance.

Reconciliation rule: An offline claim draft ID and an owner-recorded pending claim are separate evidence stages; a local draft cannot imply authority acceptance.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
supplier-side offline drafts and reconnect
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

File-specific proposed acceptance (NotRun): Persist a mock offline claim with no owner acknowledgment, then receive one pending owner record after reconnection; display draft and acknowledged record stages without inferring approval.

Proposed acceptance IDs IRX07, IRX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]