# open item model

**Proposed / NotRun.** [Named master path, line 3333](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3333); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Track admitted residual and pending credits/allocations separately by cut.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

20 with confirmed 5 and pending 3 gives 15 acknowledged, 3 pending.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns customer amount due projection.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:156` (`pub fn debtor_balance(`): The ledger has a debtor-specific balance entry point, a value independent of individual item identities.

Revision 57 source observation at 2187ba166dcc (blob ed1049f900a8d759f91f3e3485b3723ea9e9650c): The design distinguishes open-item from debtor and settlement models.
Proposed qualified behavior: Project face value minus eligible applied amounts at one cut; zero requires full evidence, and an unallocated receipt leaves amount due unchanged.

Reconciliation rule: Keep residual item amount and source item identifier alongside any calculated debtor balance; equal totals cannot replace item-level evidence.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
customer amount due projection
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

File-specific proposed acceptance (NotRun): Two synthetic open items have the same amounts but different item IDs; an unresolved identity on one prevents complete item classification while aggregate remains separately visible.

Proposed acceptance IDs IRX02, IRX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]