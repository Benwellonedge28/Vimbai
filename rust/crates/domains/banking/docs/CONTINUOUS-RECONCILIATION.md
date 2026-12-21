# Continuous Reconciliation

**Batch 072 implementation handoff reconciliation.** Report incomplete date ranges, stale coverage and successor revisions separately; one import cannot rewrite issued checkpoints. See [operation contracts](../../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3317), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Advance only contiguous qualified prefix, track late items, read cut, unacknowledged matching and reconciliation owner state.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Interrupted reconciliation retains previous established completion; no automatic close or combined ledger mutation. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns incremental reconciliation.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 91d42cdf774d46ebf70279043518ed3bf4a3ed5b): The design treats continuous processing separately.
Proposed qualified behavior: Freeze previous verified cut; advance by issuer continuity, and retain candidates in pending if missing pages or revised statement ID are unresolved.

Observed pinned source `rust/crates/domains/banking/src/reconciliation.rs:338` (`pub fn auto_match(`): Current auto-match routine saves updated statement lines and cashbook entry links separately.

Reconciliation rule: A read-side reconciliation overview must distinguish stored line links from complete reconciliation evidence even when all visible lines appear matched.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
incremental reconciliation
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

File-specific proposed acceptance (NotRun): Synthetic statement contains two linked lines but reconciliation completion evidence is missing; overview shows matches and unresolved completion.

Proposed acceptance IDs LQX11, LQX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
