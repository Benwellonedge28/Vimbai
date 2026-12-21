# Hedging

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1236), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Bind risk exposure, instrument definition and dated scenario assumptions; reference qualified market evidence and expose uncovered residual.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Model recommendations never execute an order. Missing forward quote remains not observed, not certified equivalent to spot. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns advisory hedge state and evidence.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/treasury/src/foreign_exchange.rs:120` (`text if text.is_empty() => spot_rate.clone(),`): The legacy exposure output substitutes spot for an absent forward input and formats a numeric forward rate, obscuring whether that input was supplied.

Revision 56 source observation at 2187ba166dcc (blob c03cad2b3e8a4868754df12501412309bf8150d4): The design separates hedging from FX valuation.
Proposed qualified behavior: Model recommendation with exposure revisions and bounded maturity; external confirmation and Accounting policy are separate from optimization output.

Reconciliation rule: Retain the compatibility estimate separately from evidence-qualified scenario metadata. Preserve whether the forward input was absent or explicitly supplied even when both yield the same displayed figure; no output is an executed or approved transaction.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
advisory hedge state and evidence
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

File-specific proposed acceptance (NotRun): Synthetic scenario A omits a forward value and B supplies the same displayed value explicitly. A remains defaulted, B caller-supplied; neither yields a confirmed external record.

Proposed acceptance IDs LQX10, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]