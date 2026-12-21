# Banking Adjustments

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3318), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Record linked correction intent with exact old/new evidence and authorized period; Accounting/Ledger decide effect independently.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Retain original statement bytes and shared reconciliation history; candidate has no durable effect until owner receipt. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns authorized reconciliation proposals.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/banking/src/reconciliation.rs:445` (`pub fn adjustment_journal<G: Graph + ?Sized>(`): A dedicated adjustment journal entrypoint exists separately from reconciliation record reads.

Revision 56 source observation at 2187ba166dcc (blob 0d2a6870569490b9f009b7fc2d9f2e86d57c3e3d): The design defines bank adjustments as a separate topic.
Proposed qualified behavior: Leave verified bank values immutable; create tagged explanation/proposal and require new Accounting decision and independently durable receipt to recognize correction.

Reconciliation rule: Administrative adjustment candidate provenance is distinct from original observed statement lines and externally verified journal evidence; an adjustment label does not certify completion.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
authorized reconciliation proposals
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

File-specific proposed acceptance (NotRun): Synthetic adjustment A references line L and no independent ledger receipt; preserve A and L without asserting journal posting.

Proposed acceptance IDs LQX03, LQX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]