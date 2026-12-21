# monetary invariants

**Proposed / NotRun.** [Named master path, line 3346](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3346); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Conserve exact principal, adjustments and allocations with explicit denomination/rounding.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Same numeral in USD and ZWG does not establish equal value.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns exact open-item arithmetic.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob 6764801538aa4c1c9d71589bf8369d1a746f4d44): The design defines monetary invariants.
Proposed qualified behavior: Independent per-currency conservation from face, credit, applications, write-offs, and reversals; mixed currency requires approved conversion and residue.

Observed pinned source `rust/crates/domains/receivables/src/bad_debts.rs:55` (`fields.insert("recovered_amount".into(), wire(&Money::zero()));`): The bad-debt registration initializes recovered amount using exact Money zero.

Reconciliation rule: Keep an explicitly initialized zero distinct from unknown coverage or a missing historical recovery value.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
exact open-item arithmetic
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

File-specific proposed acceptance (NotRun): Read two historic debt records, one explicitly zero recovery and one missing recovery value; only first reports known zero, second remains unknown.

Proposed acceptance IDs IRX03, IRX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
