# recovery model

**Proposed / NotRun.** [Named master path, line 3343](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3343); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Match subsequent collection to exact written-off obligation and independent evidence.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Same debtor, date and amount do not establish legal recovery.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns recoveries and uncertain outcome repair.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob a839a5a6126f04993579b0b274e51e331975b145): The design places recovery into its own lane.
Proposed qualified behavior: Reference original scoped write-off when applying later recovered cash and resolve uncertain effect by original operation rather than rebooking.

Observed pinned source `rust/crates/domains/receivables/src/bad_debts.rs:84` (`pub fn record_recovery(`): The bad-debt module has a separate recovery record operation.

Reconciliation rule: Distinguish operational recovery record identity from an independently confirmed external observation; no recovery proof inferred from an updated status.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
recoveries and uncertain outcome repair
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

File-specific proposed acceptance (NotRun): Attach a synthetic recovery entry lacking observation receipt; retain entry as recorded with external recovery unverified, and preserve prior residual.

Proposed acceptance IDs IRX07, IRX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
