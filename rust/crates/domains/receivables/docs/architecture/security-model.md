# security model

**Proposed / NotRun.** [Named master path, line 3347](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3347); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Verify scope before debtor read or mutation; protect distinct assignments and writeoff approvals.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Statement viewer cannot approve writeoff or read another Book.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/receivables/docs/architecture/security-model.md:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/receivables/docs/architecture/security-model.md#L7).

Observed source: Pinned owner narrative distinguishes scope and debtor review requirements, not authority to settle or collect.

Required boundary: Store opaque source-obligation and review references separately from supplied permission decision metadata; statement visibility cannot create writeoff approval, collection authority or data access. Catalogue reads never issue permission or mutate debtor facts.

**File-specific proposed acceptance (NotRun):** Two toy debtor review descriptors have same statement label but distinct source editions and only earlier edition has supplied review pointer. Reader preserves metadata status separately without exposing actual debtor information or writing off.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns tenant, Book and customer-scoped access.

## Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

## Invariants

Revision 57 source observation at 2187ba166dcc (blob 9cde967a7c612dc223f98b89cd25c01774d9bc39): The design includes a distinct security model.
Proposed qualified behavior: Authorize before lookup, and recheck disclosure at publication; denial reveals neither count nor record existence.

## Integration

```text
authorized document, obligation or external payment evidence
   ↓
tenant, Book and customer-scoped access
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

Proposed acceptance IDs IRX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
