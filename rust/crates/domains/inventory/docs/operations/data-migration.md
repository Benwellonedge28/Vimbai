# data migration

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 109\. Operations and verification documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L4113) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Freeze source cut, map historic exact units/custody and verify consumer continuity with rollback gate.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Missing historical units leaves source sole authority; target is still staged.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md) line 4113. Pinned inventory master lists docs/operations/data-migration.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Validate original time, receipt, scope, tags, source and ledger ranges; block switch if asset links don't resolve, even if financial totals agree.

Proposed acceptance (NotRun): A retired printer's legacy asset link is missing after import, despite matching cost totals; block successor readiness.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns operational reconciliation before cutover.

#### Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change custody, settle funds or post a journal.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 4e54ef94fcaefa7e6b5b1540cca47b00f054ef90): The design specifies migration operations separately.
Proposed qualified behavior: Validate original time, receipt, scope, tags, source and ledger ranges; block switch if asset links don't resolve, even if financial totals agree.

#### Integration

```text
authorized component, measurement or custody evidence
   ↓
operational reconciliation before cutover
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

Proposed acceptance IDs ASR10, ASR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
