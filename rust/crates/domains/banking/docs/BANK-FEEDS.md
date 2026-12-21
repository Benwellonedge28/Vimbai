# Bank Feeds

**Batch 072 implementation handoff reconciliation.** Separate scoped feed observations, posted bank status and qualified statement coverage; missing data is not zero activity. See [operation contracts](../../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3309), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Verify consent, exact account/provider scope, admitted cursor, ordered occurrence identities and independent source cut.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Later item never seals an earlier gap; provider unavailable yields partial/unknown, not complete empty. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns provider stream evidence.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 552274f5ff114a22a0ed83c420fbf21613a9ffd5): The design separates Bank Feeds and Bank Statements.
Proposed qualified behavior: Checkpoint authorized feed and raw bytes; locked missing pagination cannot masquerade as no new items or proof of settlement.

Observed pinned source `rust/crates/domains/banking/src/bank_feed.rs:445` (`pub fn list_feed_transactions(`): Feed list filters connection, status and date before applying a page limit.

Reconciliation rule: Preserve original filter scope and snapshot identity on continued feed pages so a partial response is not a complete historical feed.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
provider stream evidence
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

File-specific proposed acceptance (NotRun): Synthetic feed has 102 records and page budget 100; first page carries continuation and never claims complete coverage.

Proposed acceptance IDs LQX03, LQX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
