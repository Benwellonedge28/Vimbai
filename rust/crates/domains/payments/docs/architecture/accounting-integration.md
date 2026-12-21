# accounting integration

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 88. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L2714) · Git blob 712d565882a241b062a3b357d54350560270e8d7. [Reconciled master](../../PAYMENTS-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Provide original payment observation and owner-qualified decisions as versioned inputs to Accounting; preserve Ledger receipt as separate proof.

## Existing behavior and boundary

The pinned POS ingest endpoint stores payment method/details in an observed transaction. Distinguish POS evidence and reporting from external settlement, Accounting or Ledger outcomes. Target designs remain non-custodial and never authorize sending funds. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs#L224).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Gateway ACK after submitting accounting intent leaves posting unknown until authentic same-scope readback.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns non-custodial settlement evidence to Accounting.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payments/src/pos.rs:353` (`pub fn pos_mark_synced(`): POS synchronization explicitly returns a negative journal-posted claim and records no journal reference.

Revision 57 source observation at 2187ba166dcc (blob d614e00193d81fe93f803854f724802d3d74ca1d): The design contains a Payments/Accounting seam.
Proposed qualified behavior: Transmit observation ID, exact amount/currency scope and settlement status to Accounting without creating policy or journal authority.

Reconciliation rule: Preserve a synchronized taking record and verified ledger reference independently; synchronization cannot be promoted into a journal posting receipt.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
non-custodial settlement evidence to Accounting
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

File-specific proposed acceptance (NotRun): Synthetic taking P records synced label and no ledger receipt; accounting view retains P as observation and posting unresolved.

Proposed acceptance IDs IRX02, IRX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]