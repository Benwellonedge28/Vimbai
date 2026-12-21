# Freeze Criteria

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3343), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Pin release manifest, interface contracts and scope-specific evidence; owner and independent reviewer verify all required gates prior to freeze.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. An unresolved requirement, missing required provider, or NotRun check blocks readiness; a verified document is not runtime qualification. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns verification required before cutover.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/banking/src/reconciliation.rs:516` (`pub fn list_reconciliations(`): Current reconciliation query returns the latest twenty records after applying its recorded filters.

Revision 56 source observation at 2187ba166dcc (blob 471c3f1d865804d78f85146ea41efab60487638a): The design defines freeze gates separately from testing.
Proposed qualified behavior: Require exact backend/build and trace proof for dedupe, cross-currency refusal, amended statements and resumability; fixture designs are not executed proof.

Reconciliation rule: Design freeze evidence must distinguish compatibility scope, planned coverage fixtures and actually run tests; a limited read cannot prove complete reconciliation history.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
verification required before cutover
   ↓
qualified reconciliation and treasury consumers
```

# Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Synthetic fixture declares 21 reconciliation IDs and expected two-page coverage; status stays NotRun until execution verifies all identities.

Proposed acceptance IDs LQX01, LQX11, LQX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]