# credit management

**Proposed / NotRun.** [Named master path, line 3332](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3332); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Evaluate approved policy against exact exposure and coverage; record scoped decision proof.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Limit 100 and proposed 101 exceeds; missing exposure is not zero.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns customer credit limits and reviews.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/doubtful.rs:264` (`pub fn list_debtors(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {`): The doubtful-debtor module provides a distinct debtor record listing independent from its assessment operations.

Revision 57 source observation at 2187ba166dcc (blob a5bc79dd8ccb3667da93141456ff73328e3b3de1): The design includes Credit Management.
Proposed qualified behavior: Use specific exposure cut including approved obligations and pending classification, and never grant payment rights from credit limit approval.

Reconciliation rule: Credit-review metadata retains original debtor record reference and explicitly observed review edition; a listed debtor status does not infer a lending or external action decision.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
customer credit limits and reviews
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

File-specific proposed acceptance (NotRun): List mocked debtor D with two historical review records one unobserved and one complete; preserve separate review evidence without making a credit decision.

Proposed acceptance IDs IRX03, IRX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]