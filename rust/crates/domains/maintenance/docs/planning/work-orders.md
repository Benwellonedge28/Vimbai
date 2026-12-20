# Work Orders

**Batch 083 implementation handoff reconciliation.** Enforce work-order authorization and one candidate per cycle with durable replay. See [operation contracts](../../../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3528), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Scope planned activities plus before/after evidence, handler assignment, parts refs and expected workflow revision.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Closing requires independent test/custody evidence in synthetic fixture; stale/ambiguous record retains unresolved status, not ready. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Technical closure separated from current release decision

### Ownership

This file owns work closure evidence and release prerequisite view.

### Does not own

This file does not own equipment commands, inspection judgment, authority issuance or posting.

### Invariants

Track work complete, inspection, exact configuration and current applicable release separately. Administrative closure does not imply equipment is usable. Revoked or superseded release never becomes active because inspection passes.

### Integration

~~~text
Work observations and independent decision references
   ↓
Technical closure separated from current release decision
   ↓
Availability and asset owner
~~~

### Scalability

Track completeness by evidence class and cut.

### Determinism

Pin work, inspection, configuration and decision editions.

### Resource safety

No automatic restriction removal or physical action.

### Errors

InspectionUnresolved, ReleaseAuthorityRevoked, ConfigurationMismatch.

### Serialization

Work/configuration and inspection IDs plus release disposition.

### Testing

**Proposed; NotRun.** Completed order and passing inspection with revoked release leaves unavailable; no posting.
