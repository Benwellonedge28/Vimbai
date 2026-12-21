# Maintainable Objects

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3514), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Register physical maintainability profile with separate accounting asset references and protected condition aliases.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Equipment lacking recognized asset remains typed maintainable object where eligible without inferred balance or ownership. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [MAINTENANCE-DESIGN.md](../../MAINTENANCE-DESIGN.md) line 3514. Pinned maintenance master lists docs/equipment/maintainable-objects.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Pin Assets reference and scoped aliases, keep reusable physical IDs across cost schedule revisions, and don't treat salvage floor as not maintainable.

Proposed acceptance (NotRun): Two office copier asset IDs share a description and cost schedule but separate equipment IDs; no merging by display or cost.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns serviceable component identity.

#### Does not own

This file does not own Book permission, journal approval or settlement.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 94b207a3d3425954ae3f0e70e9567dd3bdf7acca): The design names maintainable objects explicitly.

Proposed qualified behavior: Pin Assets reference and scoped aliases, keep reusable physical IDs across cost schedule revisions, and don't treat salvage floor as not maintainable.

Revision 52 source observation at 2187ba166dcc (blob 94b207a3d3425954ae3f0e70e9567dd3bdf7acca): Maintainable objects are distinct from asset accounting.
Proposed readiness behavior: Link asset and equipment identifiers without assuming one-to-one ownership or capitalization.

#### Integration

```text
authorized operational facts and source evidence
   ↓
serviceable component identity
   ↓
qualified operation, costing and accounting owners
```

#### Scalability

No semantic limit is imposed on eligible lots, equipment, jobs or measured outputs. Enforce scoped resource budgets.

#### Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

#### Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

#### Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

#### Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

#### Testing

Proposed acceptance IDs ASR01, ASR10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP07, OP09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
