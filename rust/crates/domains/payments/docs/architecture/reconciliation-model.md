# reconciliation model

**Batch 070 implementation handoff reconciliation.** Noncustodial pairing only: provider estimate, independent debit and credit, itemized fee and correction each carry their own evidence. See [operation contracts](../../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 88. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L2713) · Git blob 712d565882a241b062a3b357d54350560270e8d7. [Reconciled master](../../PAYMENTS-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Match observed facts to normalized references, exact amount and independently comparable cuts; preserve competing matches as unresolved.

## Existing behavior and boundary

The pinned POS ingest endpoint stores payment method/details in an observed transaction. Distinguish POS evidence and reporting from external settlement, Accounting or Ledger outcomes. Target designs remain non-custodial and never authorize sending funds. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs#L224).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Two candidate invoices for the same exact amount and currency are ambiguous and no auto-application occurs.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns provider remittance and bank reconciliation.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payments/src/pos.rs:387` (`pub fn pos_inventory_sync(payload: &Value) -> Result<Value, StoreError> {`): Legacy POS inventory synchronization reports a count without writing stock ledger movements.

Revision 57 source observation at 2187ba166dcc (blob 546555e46bd2e2e0f1aec86a8cab780dad4c1e83): Payments explicitly models reconciliation.
Proposed qualified behavior: Join bank statement proof by identity, currency, timing and exact source details; a balance independently matching expected net does not imply complete items.

Reconciliation rule: Reconciliation view retains taking and stock observation metadata separately from independently supplied stock and journal receipts; a count is not confirmation of inventory movement.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
provider remittance and bank reconciliation
   ↓
qualified issuing, application and reporting consumers
```

# Scalability

No semantic limit is imposed on qualified documents, evidence items or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Synthetic POS report says two items but no Inventory receipt; view shows reported count two and stock movement unresolved.

Proposed acceptance IDs IRX10, IRX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]