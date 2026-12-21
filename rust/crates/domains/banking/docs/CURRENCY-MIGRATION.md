# Currency Migration

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3324), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Preserve historical original/functional currencies, regime and cut, exact conversion rules and source/exception provenance.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Unknown conversion doesn't change stored history or coerce old balances to current unit; qualified migration requires independent parity. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns currency mapping without historical rewrite.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 4a221b22cc4d1f9ce8a186bf8a75011c28fdc6fb): The design covers changes to account currency separately.
Proposed qualified behavior: Execute mapping under versioned effective rule, preserve native historical amount and legacy IDs, and reject rates without authority.

Observed pinned source `rust/crates/domains/banking/src/currency.rs:514` (`pub fn historical_rates(`): Currency module provides a distinct historical rate query boundary.

Reconciliation rule: A migrated observation retains its original currency code, historical record reference and source edition, without substitution by a current lookup.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
currency mapping without historical rewrite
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

File-specific proposed acceptance (NotRun): Synthetic historic observation references rate snapshot S1 and later S2 exists; reading the migrated record retains S1 and its original currency label.

Proposed acceptance IDs LQX10, LQX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
