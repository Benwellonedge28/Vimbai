# expected credit loss

**Proposed / NotRun.** [Named master path, line 3339](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3339); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Use exact exposure, probability, severity and scenario weights under qualified method.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

1000×0.1×0.4 yields candidate 40; probability above 1 refuses.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns expected collectability analysis.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/doubtful.rs:255` (`pub fn list_provisions(`): The doubtful-debtor owner exposes a list of provision records separately from calculation and debtor records.

Revision 57 source observation at 2187ba166dcc (blob db7493d370df83b20b3f597621ccb5dc25e936ca): The design specifies Expected Credit Loss separately from settlement.
Proposed qualified behavior: Freeze source edition, cohort, allowance policy and loss assumptions; quantitative estimate never marks debt paid or legally reduced.

Reconciliation rule: Retain provision record identity and stated input assessment edition as observed metadata, independently from any approved financial interpretation or posting receipt.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
expected collectability analysis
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

File-specific proposed acceptance (NotRun): Mock provisions P1 and P2 with same amount and different assessment edition; list both references without treating either as approved accounting effect.

Proposed acceptance IDs IRX10, IRX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]