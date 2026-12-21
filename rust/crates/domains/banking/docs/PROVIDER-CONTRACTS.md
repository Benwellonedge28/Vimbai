# Provider Contracts

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3310), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Require capability advertisement backed by consent, supported provider edition, designated parser and safe egress/runtime adapter.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Unsupported required profile refuses before network work. Unknown provider facts aren't synthesized from example data. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns provider read authority and receipt shape.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/banking/src/integration.rs:98` (`pub fn list_connections(`): Current integration module exposes local connection catalog records without requiring live provider observations.

Revision 56 source observation at 2187ba166dcc (blob b0942aed5d67a6b7744319b400c2326c9e37a19a): The design defines provider contracts for Banking.
Proposed qualified behavior: Require issuer credential identity, account namespace, pagination/continuity attestation and immutable source content digest from read provider.

Reconciliation rule: Provider connection metadata is not proof of provider readiness or availability; retain separately supplied provider outcome if present.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
provider read authority and receipt shape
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

File-specific proposed acceptance (NotRun): Synthetic connection C exists and no provider readiness evidence is supplied; record C and status unavailable, without external access.

Proposed acceptance IDs LQX01, LQX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]