# DOCUMENT CATALOG

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Use stable type and definition edition; bind schema, qualified lifecycle, renderer/verifier and owner dependencies. Registration does not enable missing capabilities.

## Acceptance and refusal

Unqualified type stays restricted/opaque only where permitted; missing authority blocks activation. A second consumer uses the same catalog.


# Ownership

This file owns typed documents and authorized tags.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob a6c5b178d9d7daab97820374037179c95276beb0): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Classify catalog with scoped identity and approved schema, inferred OCR category remains a candidate not an authority grant.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:367` (`pub fn list_documents(`): Document listing distinguishes count held from count matched after type and tag filters.

Reconciliation rule: Catalog response retains separate total held, filtered count and actual page count; a filtered empty page must not imply no documents exist.

# Integration

```text
authorized source, page or recognition evidence
   ↓
typed documents and authorized tags
   ↓
qualified document, review or downstream consumers
```

# Scalability

No semantic limit is imposed on eligible source pages, evidence objects or revisions. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Synthetic catalog holds three docs and requested tag selects none; show held 3, filtered 0, page 0 with no false empty-catalog assertion.

Proposed acceptance IDs DOX03, DOX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
