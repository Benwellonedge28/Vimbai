# sales ledger model

**Proposed / NotRun.** [Named master path, line 3334](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3334); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Read operational chronology from exact origin and owner-result references preserving order and scope.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Missing posting proof creates coverage gap, never zero sales assumption.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns customer subledger projection.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob 7682e94e0d3ec2c958adca7850a8d5bfa9acb9b4): The design specifies sales ledger separately from Ledger Core.
Proposed qualified behavior: Preserve movement histories with posted and source IDs; as-of reads don't create accounting effects or rewrite issued documents.

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:88` (`fields.insert("balance".into(), wire(&after));`): A transaction record includes a derived balance serialized using the wire helper.

Reconciliation rule: Preserve source transaction identity and exact chronology alongside balance; replay must not replace one transaction with another solely because balances agree.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
customer subledger projection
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

File-specific proposed acceptance (NotRun): Give two candidate sequences with equal closing value but different transaction IDs; projection returns distinct histories, with incomplete qualification if a source is missing.

Proposed acceptance IDs IRX01, IRX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
