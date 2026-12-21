# overview

**Proposed / NotRun.** [Named master path, line 3328](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3328); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Trace sale/invoice evidence to scoped obligation and qualified settlement reconciliation with distinct owners.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A viewed invoice alone does not imply customer paid or Ledger posted.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns receivable architecture and lifecycle.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:98` (`pub fn control_summary(`): The sales ledger provides a control summary distinct from individual debtor balance operations.

Revision 57 source observation at 2187ba166dcc (blob 1dcc76528cdc2510bda98b1e40bc8b4be9f4f68a): Receivables overview coexists with detailed modality contracts.
Proposed qualified behavior: Use distinct typed observation, approval, posting and closure states with receipts; display only the dimension evidenced.

Reconciliation rule: Separate aggregate displayed control values from independently qualified debtor item coverage and source identities.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
receivable architecture and lifecycle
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

File-specific proposed acceptance (NotRun): Given synthetic aggregate of 50 and two item candidates totalling 50 with one source reference missing, preserve aggregate but report incomplete item evidence.

Proposed acceptance IDs IRX02, IRX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]