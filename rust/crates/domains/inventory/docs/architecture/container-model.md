# container model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 106\. Architecture documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3904) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Scope container identity and nested membership independently of stock identity.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Repacking changes links not aggregate stock; nested containment cycle refuses.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md) line 3904. Pinned inventory master lists docs/architecture/container-model.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Keep manifest completeness, seal status and qualified contents separately, deny closure or clean acceptance if incomplete. Check version/seal and complete contents; absent evidence stays incomplete, never inferred missing units as zero.

Proposed acceptance (NotRun): A sealed notebook container lists five packs but independent manifest evidence is incomplete; do not qualify closure from seal alone.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns manifest observation and custody.

#### Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

#### Invariants

Revision 63 source observation at 2187ba166dcc (blob 9a40cc463b85f85bbb8000f5bbf1c9ea25807e84): Container has its own Inventory architecture model.

Proposed qualified behavior: Keep manifest completeness, seal status and qualified contents separately, deny closure or clean acceptance if incomplete.

Revision 61 source observation at 2187ba166dcc (blob 9a40cc463b85f85bbb8000f5bbf1c9ea25807e84): The pinned Inventory architecture names container-model separately.
Proposed qualified behavior: Check version/seal and complete contents; absent evidence stays incomplete, never inferred missing units as zero.

#### Integration

```text
authorized scoped stock and receipt evidence
   ↓
manifest observation and custody
   ↓
qualified movement, custody or reporting consumers
```

#### Scalability

No semantic limit is imposed on qualified stock positions or history. Apply explicit budgets and never silently truncate.

#### Determinism

Pin stable identity, version, eligibility, units and ordering.

#### Resource safety

Use Safe Rust, exact checked quantities, bounded reads and scoped cancellation.

#### Errors

Distinguish invalid, incomplete, unauthorized, conflict and unknown outcome.

#### Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

#### Testing

Proposed acceptance IDs DLX06, DLX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs STX03, STX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
