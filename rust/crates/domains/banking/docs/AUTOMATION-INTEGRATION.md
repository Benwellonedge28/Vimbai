# Automation Integration

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3328), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Expose explicit outcome and stable intent for permitted ingestion/matching orchestration; no automation authority to override scope or funds policy.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Fixture retries preserve source and do not re-import or mark settlement; stalled run stays pending owner status. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [BANKING-DESIGN.md](../BANKING-DESIGN.md) line 3328. Banking automation integration is an independently named documentation boundary.

Required invariant: Keep scheduler outcome separate from ingestion/matching evidence and actual owner effects. Preserve original scoped record ID; a completed job never promotes a recommendation to an accepted financial fact.

Proposed acceptance (NotRun): Two synthetic job receipts share one observation reference; the later one reports completed scheduling but no independent reconciliation acceptance. Show original pending match without duplicating ingestion.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns banking automation boundaries.

#### Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

#### Invariants

Revision 56 source observation at 2187ba166dcc (blob d04d961dc60d01b3f2fa2a59a36d08be5211d5f5): The design names an automation integration lane.
Proposed qualified behavior: Allow eligible sync/suggestion generation under typed scopes; never promote a candidate or publish scoped data on scheduler success alone.

#### Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
banking automation boundaries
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

Proposed acceptance IDs LQX03, LQX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
