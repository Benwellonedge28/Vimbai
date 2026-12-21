# domain boundaries

**Proposed / NotRun.** [Named master path, line 3329](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3329); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Own operational AR; Sales and Invoicing own origin, Payments observes, Accounting/Ledger recognize.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

AR reconciliation cannot post a receipt or initiate transfer.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns Receivables ownership limits.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/bad_debts.rs:75` (`pub fn list_bad_debts(`): The bad-debt module lists its own registered debt records separately from sales ledger.

Revision 57 source observation at 2187ba166dcc (blob 6c04e994944e712718047fdeed99d0271aa600c1): The design defines domain boundaries separately.
Proposed qualified behavior: Receivables controls open items and allocation; Invoicing controls issued documents; Payments observes external evidence; Accounting and Ledger retain financial effects.

Reconciliation rule: Keep the registered bad-debt record type and identity distinct from receivable item and provision estimate; linkage requires explicit source references.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
Receivables ownership limits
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

File-specific proposed acceptance (NotRun): List mock debt D and provision P carrying equal amounts but without source linkage; return separate record kinds, relationship unresolved.

Proposed acceptance IDs IRX01, IRX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]