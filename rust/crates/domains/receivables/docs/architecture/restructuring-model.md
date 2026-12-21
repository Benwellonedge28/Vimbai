# restructuring model

**Proposed / NotRun.** [Named master path, line 3341](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3341); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Retain original obligation and approved successor terms connected to exact agreement and effective cut.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Unapproved due date change cannot replace schedule or erase past overdue evidence.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns terms successors for open items.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:156` (`pub fn debtor_balance(`): The sales ledger provides a named debtor balance observation separately from agreement evidence.

Revision 57 source observation at 2187ba166dcc (blob 4241cfaf033cc3e1458c1281f30b22ee6e282873): A separate model covers restructuring.
Proposed qualified behavior: Reconcile original scheduled amounts to separate successor intent with authorised revision and effective date; no retirement or cash confirmation by new due date.

Reconciliation rule: Retain predecessor obligation identity and proposed successor reference separately in restructuring review metadata; equal balances do not prove that new terms take effect.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
terms successors for open items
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

File-specific proposed acceptance (NotRun): Mock original obligation O1 and proposal O2 with the same amount and no accepted successor evidence; keep both references and original observation unchanged.

Proposed acceptance IDs IRX12, IRX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]