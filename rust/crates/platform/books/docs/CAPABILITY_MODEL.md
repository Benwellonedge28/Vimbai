# CAPABILITY MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Resolve a scoped action against pinned definition/configuration, deployed provider, resources, current permission and entitlement. Declaration is discoverability, not grant. Keep Books, Monetization and Security authorities separate.

## Acceptance and stop condition

A profile setting cannot grant paid budgeting; an entitlement cannot override denial. Reject unsupported activation without disabling unrelated admitted features.


## Profile capability results are not authorization

### Ownership

This file owns Books-side capability projection and evidence requirements.

### Does not own

This file does not own provider health authority, entitlement grants or Access Control decision issuance.

### Invariants

Separate declared descriptor, provider readiness, monetization entitlement, human approval and current access grant. Unknown readiness is not available; a paid profile cannot override denied or revoked access. A pending approval never becomes execution permission. Keep unaffected admitted features available when one dependency is blocked.

### Integration

~~~text
Profile descriptor and separately scoped provider and access facts
   ↓
Profile capability results are not authorization
   ↓
Books chooser and action intake
~~~

### Scalability

Cache bounded projections per Book/profile edition with explicit staleness, not global entitlement lists.

### Determinism

Pin catalogue, entitlement, Book and permission revisions in the display result; current action gate verifies fresh evidence.

### Resource safety

Omit protected capability detail for unauthorized scopes and never dispatch from display results alone.

### Errors

UnavailableProvider, RequiresApproval, ScopeDenied.

### Serialization

Capability and Book scope, provider status category, grant/entitlement decisions and snapshot revision.

### Testing

**Proposed; NotRun.** Premium active with healthy provider and revoked Book role: show no protected action availability and dispatch nothing. Unrelated permitted local feature remains available.
