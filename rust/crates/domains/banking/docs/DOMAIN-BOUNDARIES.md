# Domain Boundaries

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3297), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Map exact owned resources, delegated facts and consumers to versioned qualified interfaces; a read dependency does not transfer write authority.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Use a synthetic call to each boundary and independently inspect adjacent stores; owner-ineligible changes must leave both original evidence and state intact. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns banking evidence versus payments and ledger.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/banking/src/integration.rs:213` (`pub fn balance_of(`): Integration balance endpoint returns connection metadata explicitly labeled placeholder.

Revision 56 source observation at 2187ba166dcc (blob 1ce6a508fa80de01a275ce1daa33b957acb4d9f7): Banking documents its domain boundaries.
Proposed qualified behavior: Ingest and reconciliation can attest matches and evidence, not hold funds, initiate transfer or confirm posting owned elsewhere.

Reconciliation rule: Banking distinguishes connection catalog descriptors, actual provider observation and ledger-owned accounting evidence; placeholder metadata is not spendable balance evidence.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
banking evidence versus payments and ledger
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

File-specific proposed acceptance (NotRun): Synthetic connection C has placeholder balance response P and no independent provider observation; view marks observed balance unknown.

Proposed acceptance IDs LQX03, LQX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]