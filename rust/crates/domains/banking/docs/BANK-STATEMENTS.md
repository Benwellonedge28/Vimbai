# Bank Statements

**Batch 072 implementation handoff reconciliation.** Deduplicate repeated native rows across overlapping artifacts without assuming identical amounts represent the same economic event. See [operation contracts](../../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3308), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Store original digest, file/type edition, account scope and explicit statement interval/coverage; parse to linked facts, not financial truth.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Independently reconcile sample item count and immutable provenance with original before enabling certified imports. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns statement editions and source metadata.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 01ac81b43e2b3fde7a72d2a62beed1eacfe24401): The design covers bank statements independently of feeds.
Proposed qualified behavior: Bind issuer statement ID, version, coverage and authorized bytes; changed amount under same ID creates staged revision, never mutation of original.

Observed pinned source `rust/crates/domains/banking/src/reconciliation.rs:168` (`pub fn list_statements(`): Statement list selects records by the optional bank account identifier.

Reconciliation rule: Keep imported statement edition and account identity separately from the display name; list records cannot qualify document completeness.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
statement editions and source metadata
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

File-specific proposed acceptance (NotRun): Two synthetic statements for the same account display name but different stable IDs remain separate, and incomplete statement remains incomplete.

Proposed acceptance IDs LQX01, LQX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
