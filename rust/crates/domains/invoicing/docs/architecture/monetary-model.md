# monetary model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 65. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L2325) · Git blob f516a1245f93995b30033d692ac985a61e496133. [Reconciled master](../../INVOICING-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Encode exact Money, currency, rounding context and line/total roles using Common; bind sourced rates to basis and time.

## Existing behavior and boundary

Pinned create checks an existing scoped customer and duplicate invoice number. The legacy update route changes provided fields. Keep that supported surface during migration to an immutable issued revision and separately posted recognition; do not equate issuance and financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs#L232).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Qualified USD amounts 0.10 and 0.20 give 0.30; mixed currency without approved quote refuses and cannot be substituted as equal.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns exact line, invoice, credit and rendering values.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob 4299f9642785bfe24025f58561d526341a39c692): The design defines a dedicated monetary model.
Proposed qualified behavior: Persist Money scale and rounding context, validate component sum, and never turn another currency or credit into paid via display rounding.

Observed pinned source `rust/crates/domains/invoicing/src/invoices.rs:264` (`let raised_in = vimbai_common::document_money::named_currency(payload.get("currency"));`): The invoice module delegates named currency selection to Common.

Reconciliation rule: Record currency and exact amount basis together for the invoice edition, preserving unresolved conversion evidence without replacing it with a numeric default.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
exact line, invoice, credit and rendering values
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

File-specific proposed acceptance (NotRun): Given two invoice drafts with equal amounts but different currencies and no conversion evidence, return separate totals and unavailable combined total.

Proposed acceptance IDs IRX06, IRX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
