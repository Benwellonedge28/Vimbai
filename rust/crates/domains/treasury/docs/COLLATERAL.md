# Collateral

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1240), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Link canonical asset/obligation, exact valuation cut and permitted encumbrance evidence from owners.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Missing custody or valuation cannot claim eligible collateral, and report does not create pledge or post journal. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [TREASURY-DESIGN.md](../TREASURY-DESIGN.md) line 1240. Collateral is separately identified in the Treasury documentation tree.

Required invariant: Preserve opaque owner asset and encumbrance references, valuation cutoff and effective interval; pledged value is not unencumbered available cash.

Proposed acceptance (NotRun): Synthetic asset A has valuation USD 100 at cutoff T and independently documented encumbrance USD 60. Retain both source records and do not present USD 100 as unrestricted liquidity.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns encumbrances and restrictions.

#### Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

#### Invariants

Revision 56 source observation at 2187ba166dcc (blob 12b5afa8313a8ab54304ca6acf9a7651df6a901c): The design documents collateral independently.
Proposed qualified behavior: Bind collateral scope, enforceable terms revision and effective interval; do not count pledged assets as unencumbered availability.

#### Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
encumbrances and restrictions
   ↓
qualified reconciliation and treasury consumers
```

#### Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

#### Determinism

Pin approved revisions, units, method and stable ordering.

#### Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

#### Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

#### Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

#### Testing

Proposed acceptance IDs LQX06, LQX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
