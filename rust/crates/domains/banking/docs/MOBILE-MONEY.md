# Mobile Money

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3320), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Capture authorized external carrier account and original transaction evidence and exact currency/time; provider state distinct from recognized ledger.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Unknown provider settlement stays unresolved; no payment initiation or replacement of user's wallet custody. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [BANKING-DESIGN.md](../BANKING-DESIGN.md) line 3320. Mobile money is explicitly named in the Banking documentation tree.

Required invariant: Preserve opaque provider event identity, currency, settlement generation and independent reversal or refund observations. No money movement, wallet custody or inference of completion.

Proposed acceptance (NotRun): Fictional carrier event E1 is reported completed in generation 1; reversal observation E2 references generation 2 but has no independent bank evidence. Preserve both and indicate unresolved settlement history.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns provider wallet observation and settlement.

#### Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

#### Invariants

Revision 56 source observation at 2187ba166dcc (blob 009a459bfb3bc0a7e14925180d3654a401356eae): The design describes mobile money individually.
Proposed qualified behavior: Record provider wallet/event ids and settlement generation and require independent forward/refund evidence; Vimbai cannot move money.

#### Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
provider wallet observation and settlement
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

Proposed acceptance IDs LQX01, LQX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
