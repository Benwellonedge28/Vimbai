# Deferred

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3524), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Capture reason, approving authority, deferral interval and risk conditions with exact original work scope.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Expired deferral leaves review due and not automatically completed; historical scope and reviewer remain verifiable. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Deferral expiry preserves review obligation

### Ownership

This file owns scoped approval and next review disposition.

### Does not own

This file does not own physical repair methods, extending authorization or declaring safety.

### Invariants

Freeze original deferred work scope, approval and expiry. Temporary work stays a historical observation; expiry triggers review, not release or automatic renewal. Preserve restrictions until a competent current decision changes them.

### Integration

~~~text
Deferral and observed work evidence
   ↓
Deferral expiry preserves review obligation
   ↓
Review queue and availability view
~~~

### Scalability

Page due reviews at a fixed cut without deleting restrictions.

### Determinism

Use original scope, interval and policy revision.

### Resource safety

No automatic dispatch or physical operating advice.

### Errors

DeferralExpired, ReviewUnavailable, ScopeMismatch.

### Serialization

Deferral/ work IDs, interval and review state.

### Testing

**Proposed; NotRun.** Temporary work logged, deferral expired, no qualified decision: retain history, review due and no release.
