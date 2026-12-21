# allocation model

**Proposed / NotRun.** [Named master path, line 3336](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3336); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Propose exact allocations against selected eligible items, retaining unapplied residual.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Allocate 7+2 from 10; residue 1; unknown FX prevents cross-currency application.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns capacity-fenced receivable allocation.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:197` (`pub fn reconcile(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {`): The existing ledger reconcile function compares aggregate sales-ledger and control-account observations.

Revision 57 source observation at 2187ba166dcc (blob ce8ff7c988ce587bc3fbd01a3125c5e8bddb21a0): Allocation is separate from settlement in the design.
Proposed qualified behavior: Consume both remaining receipt and invoice due atomically; no application beyond either bound without a separately classified unapplied credit.

Reconciliation rule: An allocation read view records independent application identity attributed to its exact item; aggregate reconciliation cannot establish a particular application match.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
capacity-fenced receivable allocation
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

File-specific proposed acceptance (NotRun): Mock two receivables R1 and R2 equal amounts with one observation lacking item reference; preserve ambiguous application instead of choosing R1 or R2.

Proposed acceptance IDs IRX02, IRX03, IRX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]