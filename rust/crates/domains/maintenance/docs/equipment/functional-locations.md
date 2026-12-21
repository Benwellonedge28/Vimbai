# Functional Locations

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3517), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Reference location owner and effective operational role, independent of accounting cost centers or legal ownership.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Move logged in operations does not copy financial asset ownership or duplicate work assignments. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [MAINTENANCE-DESIGN.md](../../MAINTENANCE-DESIGN.md) line 3517. Pinned maintenance master lists docs/equipment/functional-locations.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Location changes require actual custody receipt; site role persists across component replacement and must not imply a legal title move.

Proposed acceptance (NotRun): Office copier moves from location A to B according to observation, with no independent custody receipt; maintain unresolved transfer.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns maintenance location assignments.

#### Does not own

This file does not own Book permission, journal approval or settlement.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 0a14e2ac8912dbbf13c5a9cb8c9ccaf3d549559e): The design defines locations separately from maintainable objects.

Proposed qualified behavior: Location changes require actual custody receipt; site role persists across component replacement and must not imply a legal title move.

Revision 52 source observation at 2187ba166dcc (blob 0a14e2ac8912dbbf13c5a9cb8c9ccaf3d549559e): Functional-location design sits within maintenance equipment docs.
Proposed readiness behavior: Track scoped effective custody/location, not title, and do not rewrite historical work on relocations.

#### Integration

```text
authorized operational facts and source evidence
   ↓
maintenance location assignments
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

Proposed acceptance IDs ASR03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP05, OP08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
