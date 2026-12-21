# settlement model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 65. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L2329) · Git blob f516a1245f93995b30033d692ac985a61e496133. [Reconciled master](../../INVOICING-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Bind proposed allocations to qualified payment observation, invoice revision and outstanding cut; record observation, commercial application and recognition separately.

## Existing behavior and boundary

Pinned create checks an existing scoped customer and duplicate invoice number. The legacy update route changes provided fields. Keep that supported surface during migration to an immutable issued revision and separately posted recognition; do not equate issuance and financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs#L232).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Apply 4 against 10 yields 6 outstanding under exact accepted owner proof; duplicate proof does not reduce outstanding again.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns invoice settlement projection.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/invoicing/src/invoices.rs:478` (`pub fn invoice_payments(`): The invoice module exposes separate payment-related record listing independent of invoice lookup.

Revision 57 source observation at 2187ba166dcc (blob 1122d0906016293a23a38f03cdae4fc592e068ee): Settlement is separate from invoice lifecycle.
Proposed qualified behavior: Only read qualified application and residual from owner; never update issued bytes or treat gateway/transport response as payment confirmation.

Reconciliation rule: A listing of payment observations retains their original identities and invoice reference separately from applied amount or settlement qualification.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
invoice settlement projection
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

File-specific proposed acceptance (NotRun): Given synthetic observation P1 returned by listing and lacking application receipt, show observation with unknown application status and retain invoice's independently recorded outstanding amount.

Proposed acceptance IDs IRX02, IRX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]