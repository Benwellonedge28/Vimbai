# ageing model

**Proposed / NotRun.** [Named master path, line 3337](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3337); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Apply named due-date and bucket boundary rules, preserving absent/contested terms.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

First overdue day follows pinned interval; unknown due date not silently current.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns customer debt as-of ageing.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:98` (`pub fn control_summary(`): The control-summary read operation accepts query criteria and produces a scoped aggregate.

Revision 57 source observation at 2187ba166dcc (blob c2002b66045e2fc263423cd5d1223725274ddd4f): The design documents the Ageing model independently.
Proposed qualified behavior: Pin local business date, due-date calendar version and posted/application cut; retain disputed, credit and unallocated amounts separately.

Reconciliation rule: A ledger ageing view must retain explicit as-of date and per-item due reference, and mark absent due data unclassified independently from aggregate totals.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
customer debt as-of ageing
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

File-specific proposed acceptance (NotRun): For mock receivables R1 dated and R2 without due value, show dated R1 and unknown age R2 separately with chosen report date.

Proposed acceptance IDs IRX10, IRX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]