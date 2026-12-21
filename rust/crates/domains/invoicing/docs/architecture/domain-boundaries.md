# domain boundaries

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 65. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L2323) · Git blob f516a1245f93995b30033d692ac985a61e496133. [Reconciled master](../../INVOICING-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Consume Catalogue offers and Accounting/Taxation decisions by their exact revisions; Invoicing owns the commercial document, not stock, tax policy or settlement.

## Existing behavior and boundary

Pinned create checks an existing scoped customer and duplicate invoice number. The legacy update route changes provided fields. Keep that supported surface during migration to an immutable issued revision and separately posted recognition; do not equate issuance and financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs#L232).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Price adoption changes the draft only; no stock issue, tax registration or ledger commitment is implied.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns issuing versus posting and receivable control.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/invoicing/src/billing.rs:136` (`pub fn list_plans(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {`): Plan lookup belongs to the billing module and provides a separate operation from invoice documents.

Revision 57 source observation at 2187ba166dcc (blob 8779422c9aadfc4eaed3fd04441f4e25e5c17aed): The design separates Invoicing ownership.
Proposed qualified behavior: Invoicing owns commercial documents; balancing, open items, settlement, posting and reporting must keep their own decisions and projections.

Reconciliation rule: Keep billing plan metadata and invoice edition records separate and do not allow a list of plans to confer issuance authority.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
issuing versus posting and receivable control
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

File-specific proposed acceptance (NotRun): Read a plan edition with one priced item but no issued invoice reference; return plan metadata without creating or qualifying any invoice.

Proposed acceptance IDs IRX01, IRX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]