# VALUATION

**Batch 089 implementation handoff reconciliation.** Use pinned exact FIFO allocation and distinguish legacy floating-point calculation from authoritative cost. See [operation contracts](../../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3809) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Distinguish owner-approved valuation method from mechanics, stale inputs and recognized amounts.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Same 2 units at distinct cut costs produce distinct results; no new amount overwrites historical view.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../INVENTORY-DESIGN.md) line 3809. Pinned inventory master lists docs/VALUATION.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Give approved cost layers and measurement basis with exact cut, cap eligible reversal at allowed value and don't create posting.

Proposed acceptance (NotRun): Two stock layers have distinct policy revisions and equal USD value; qualify each under its own basis, never imply posted amount.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns stock valuation and reversal evidence.

#### Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change custody, settle funds or post a journal.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 71fe47f5be23490e0dcb7e22eaa5a86a9c4b44cf): A dedicated Inventory Valuation design is present.
Proposed qualified behavior: Give approved cost layers and measurement basis with exact cut, cap eligible reversal at allowed value and don't create posting.

#### Integration

```text
authorized component, measurement or custody evidence
   ↓
stock valuation and reversal evidence
   ↓
qualified asset, inventory or accounting consumers
```

#### Scalability

No semantic limit is imposed on qualified components or history. Use explicit budgets, continuation and no silent truncation.

#### Determinism

Pin version, unit, policy, effective dates and stable ordering.

#### Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

#### Errors

Distinguish incomplete, unknown, refused and stale authority.

#### Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

#### Testing

Proposed acceptance IDs ASR05, ASR16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
