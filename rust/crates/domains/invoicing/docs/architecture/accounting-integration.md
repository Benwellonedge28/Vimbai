# accounting integration

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 65. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L2330) · Git blob f516a1245f93995b30033d692ac985a61e496133. [Reconciled master](../../INVOICING-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Pass immutable issued/correction evidence as scoped Accounting intent with exact economic event; receive and independently verify Ledger owner receipt.

## Existing behavior and boundary

Pinned create checks an existing scoped customer and duplicate invoice number. The legacy update route changes provided fields. Keep that supported surface during migration to an immutable issued revision and separately posted recognition; do not equate issuance and financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs#L232).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Equal amount in another Book cannot justify posting; issued invoice remains visible without recognition label until owner proof.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns Accounting handoff from issued documents.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/invoicing/src/invoices.rs:348` (`pub fn invoice(`): The invoice owner exposes individual invoice records separately from accounting operations.

Revision 57 source observation at 2187ba166dcc (blob b0c79f2ccf4410475756b9605263c00f89ab17d2): Invoicing design documents Accounting integration explicitly.
Proposed qualified behavior: Pass immutable invoice version and decision reference; validate tax/period basis through named owners and never treat issued document as posting itself.

Reconciliation rule: Preserve invoice edition and independently observed accounting record reference in the integration read model; issuing invoice alone cannot establish financial posting.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
Accounting handoff from issued documents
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

File-specific proposed acceptance (NotRun): A mock invoice I edition one includes no accounting receipt, while I edition two has independent receipt; report distinct evidence states without silently attaching edition two receipt to edition one.

Proposed acceptance IDs IRX01, IRX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]