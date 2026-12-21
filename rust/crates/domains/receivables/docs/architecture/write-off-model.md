# write off model

**Proposed / NotRun.** [Named master path, line 3342](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3342); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Qualify original obligation, exact amount and approval before recognition request.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

100 less proposed 20 is not posted 80 without qualified owner result.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns approved debt write-off and recovery linkage.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/bad_debts.rs:75` (`pub fn list_bad_debts(`): The bad debt module exposes listing of its own records independent from external owner receipts.

Revision 57 source observation at 2187ba166dcc (blob dc6f890bb5a711761e4e672f0075e73f003998cc): Write-offs have a distinct model.
Proposed qualified behavior: Use independent authority/period and authoritative journal receipt; later recovery applies separately and never reopens original invoice.

Reconciliation rule: Administrative debt classification remains separate from independently observed write-off decision and ledger effect; listing a bad debt is not a posting receipt.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
approved debt write-off and recovery linkage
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

File-specific proposed acceptance (NotRun): Mock a debt record labelled pending and no independent write-off qualification; list record and unresolved write-off and posting states.

Proposed acceptance IDs IRX12, IRX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]