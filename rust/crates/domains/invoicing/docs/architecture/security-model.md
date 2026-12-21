# security model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 65. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L2331) · Git blob f516a1245f93995b30033d692ac985a61e496133. [Reconciled master](../../INVOICING-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Gate read, edit, issue and adjustment as separate operations under verified Book/tenant scope and current policy revision.

## Existing behavior and boundary

Pinned create checks an existing scoped customer and duplicate invoice number. The legacy update route changes provided fields. Keep that supported surface during migration to an immutable issued revision and separately posted recognition; do not equate issuance and financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs#L232).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

A role allowed to preview sees a preview only and cannot allocate a number or issue.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/invoicing/src/invoices.rs:232](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/invoicing/src/invoices.rs#L232).

Observed source: The pinned create function and separate update function are distinct entry points; the source does not establish an already-issued record as a newly approved issue or an owner effect.

Required boundary: Model preview, proposed issue and historical issued revision as separate records under the exact original Book/tenant scope and independently supplied review evidence. Missing or stale review remains unqualified and cannot become an issued revision or financial result.

**File-specific proposed acceptance (NotRun):** Inert invoice I1 revision A historical issued observation and revision B draft preview metadata have separate identities and review references. Requested preview B with no current review must stay preview; original A unchanged and no invoice number allocation, posting or financial effect. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns authority to read, issue and disclose invoices.

## Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

## Invariants

Revision 57 source observation at 2187ba166dcc (blob 0090003906962b0f11c72642a79987e74e5fb66f): The design identifies Invoicing security separately.
Proposed qualified behavior: Check document access before reading and revalidate grant/period at issue or export; unauthorized response cannot reveal invoice sequence details.

## Integration

```text
authorized document, obligation or external payment evidence
   ↓
authority to read, issue and disclose invoices
   ↓
qualified issuing, application and reporting consumers
```

## Scalability

No semantic limit is imposed on qualified documents, evidence items or historical revisions. Apply explicit budgets and never silently truncate.

## Determinism

Pin approved revisions, units, method and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

## Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

## Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

## Testing

Proposed acceptance IDs IRX11, IRX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
