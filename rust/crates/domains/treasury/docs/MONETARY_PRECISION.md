# Monetary Precision

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1223), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Use Common's exact Money/currency semantics and declared method edition. Preserve original and converted values and qualify named quantization only at boundaries.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Compare smallest representable nonzero, large exact, mixed currency and unknown values. Fail incompatible dimension, never approximate to pass. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns exact treasury amount and rates.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/treasury/src/cash_management.rs:172` (`pub fn calculate_liquidity(`): The liquidity calculation uses shared Money values for amount aggregation and formats the calculated ratio as a plain figure.

Revision 56 source observation at 2187ba166dcc (blob 2e9fb7172d035cc20f897792f00d1597b1eb98ff): The design separates monetary precision from source ingestion.
Proposed qualified behavior: Retain exact native amount and rate precision, record rounding policy and residual, and reject unsupported rates rather than infer parity.

Reconciliation rule: Administrative calculated position records preserve original exact input amounts and classify dimensionless ratios separately from money and observed cash evidence.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
exact treasury amount and rates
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

File-specific proposed acceptance (NotRun): Synthetic position P carries ratio 2 and amount 2; preserve their different units, input provenance and absence of actual settlement evidence.

Proposed acceptance IDs LQX05, LQX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]