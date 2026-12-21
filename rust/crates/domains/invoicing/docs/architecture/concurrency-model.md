# concurrency model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 65. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L2332) · Git blob f516a1245f93995b30033d692ac985a61e496133. [Reconciled master](../../INVOICING-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Pin draft expected revision, number allocation and immutable issue publication within the qualified owner boundary; handle canceled attempts without total-loss state.

## Existing behavior and boundary

Pinned create checks an existing scoped customer and duplicate invoice number. The legacy update route changes provided fields. Keep that supported surface during migration to an immutable issued revision and separately posted recognition; do not equate issuance and financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs#L232).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Two concurrent edits from revision 7 yield at most one revision 8; a failed issue must not show a partial invoice revision or number binding.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns concurrent invoice number and outcome fences.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/invoicing/src/invoices.rs:359` (`pub fn update_invoice(`): The existing invoice update entry point can amend supplied invoice fields against a named record.

Revision 57 source observation at 2187ba166dcc (blob bb24ed67c5646be508b083d532f24dc2f96de084): The design includes a concurrency model.
Proposed qualified behavior: Use Safe Rust and unique scoped issuance identity at durable fence; concurrent identical issue must return same receipt without another number.

Reconciliation rule: Specify expected predecessor edition for a proposed concurrent document change and preserve the original draft until a successor is acknowledged.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
concurrent invoice number and outcome fences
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

File-specific proposed acceptance (NotRun): Simulate two edits to the same fictional draft edition, one accepted first and the other referencing stale predecessor; expect only one successor and second explicitly unresolved or rejected.

Proposed acceptance IDs IRX01, IRX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]