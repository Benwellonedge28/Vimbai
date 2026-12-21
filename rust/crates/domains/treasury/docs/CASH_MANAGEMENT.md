# Cash Management

**Batch 070 implementation handoff reconciliation.** Native nominal balance units must stay separate across currencies; own-account transfer is a scoped classification, not automatic activity or settlement. See [operation contracts](../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1224), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Administer Book-local cash account facts and approve exact internal reclassification under evidence of scope, minimum and compatible currency.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Admitted local reclassification has independently verified all-or-none state; no external transfer, and insufficient balance leaves previous effects untouched. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns qualified movement recording.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 01127baab07d195c1fc647363ff09389007de335): The design defines cash management independently of funding.
Proposed qualified behavior: Keep internal transfers and observed external settlements distinct; never send money or infer completion from balanced internal records.

Observed pinned source `rust/crates/domains/treasury/src/cash_management.rs:67` (`pub fn list_accounts(`): Cash management exposes account records in a separate list operation.

Reconciliation rule: Account list entries preserve original account identity and recorded currency separately; display name cannot determine identity or actual available cash.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
qualified movement recording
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

File-specific proposed acceptance (NotRun): Synthetic cash accounts A and B have equal names but different IDs; list retains both without producing a combined actual balance.

Proposed acceptance IDs LQX03, LQX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
