# Treasury Analytics

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1244), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Compose read-only metrics under explicit cash/risk/market source cut and profile coverage with approved presentation rules.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Equal totals don't prove complete history; incorrect coverage cannot qualify report/governance decision. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns scoped metrics and derived views.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 0b7bdf8e83604ad7e6905cf721002d76877e66ca): The design separates analytics from accounting and release authority.
Proposed qualified behavior: Return exact cut/freshness and methodology, distinguish assumed inflows and unknown restrictions, and never advance booked or paid status.

Observed pinned source `rust/crates/domains/treasury/src/treasury_analytics.rs:131` (`pub fn kpi<G: Graph + ?Sized>(`): Analytics source defines a KPI function separately from its analyze function.

Reconciliation rule: A calculated KPI artifact retains its source snapshot edition and observation coverage; identical numbers from changed snapshots are distinct results.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
scoped metrics and derived views
   ↓
qualified reconciliation and treasury consumers
```

# Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic KPI reports show value 10 from snapshot A and snapshot B; each retains its own input reference and neither proves coverage complete.

Proposed acceptance IDs LQX03, LQX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
