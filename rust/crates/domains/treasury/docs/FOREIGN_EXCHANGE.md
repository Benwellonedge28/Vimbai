# Foreign Exchange

**Batch 070 implementation handoff reconciliation.** Separate estimate, actual paired exchange and authorized functional valuation; pin quote direction, effective cut and source evidence. See [operation contracts](../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1235), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Read dated Market Data quote direction, version and authorized valuation parameters; distinct from pinned compatibility estimates.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Verify inverse/cross under approved policy and exact rounding. Missing stale quote blocks claim, no funds exchanged. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns quoted rate provenance and observations.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob c62b8748405db4f0f4bb96b01fcd1cfb11da1bc1): The design separates FX from cash and exposures.
Proposed qualified behavior: Validate approved market source, base/quote direction, effective date and rounding; keep independent observations for conversion legs and fee.

Observed pinned source `rust/crates/domains/treasury/src/foreign_exchange.rs:59` (`pub fn rates() -> Value {`): Foreign exchange exposes a standalone rate listing interface rather than a ledger receipt operation.

Reconciliation rule: A recorded FX reference keeps its input edition and evidence class; a rate listing is not proof of a realized currency exchange.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
quoted rate provenance and observations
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

File-specific proposed acceptance (NotRun): Synthetic rate record R has no exchange observation; report R as reference data and leave actual exchange unresolved.

Proposed acceptance IDs LQX05, LQX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
