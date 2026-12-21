# DOCUMENT MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Separate scoped durable ID, immutable revision ID, content digest, schema edition and provenance. New corrections link predecessor. Ingest into bounded staging and publish only an authorized qualified content reference.

## Acceptance and refusal

Identical bytes in two Books grant no shared authority. Missing blob stays unavailable, not empty content; correction preserves old issued bytes.


# Ownership

This file owns immutable document content and edition types.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 7a9f68f05cf7b334224f1cac110364b93062b62f): The pinned Documents design places this topic in its own owner document.

Proposed qualified behavior: Bind Book, issuer, digest, revision, transform lineage and independent sharing status; originals are never edited in place.

Revision 43 source observation at 2187ba166dcc (blob 7a9f68f05cf7b334224f1cac110364b93062b62f): Repository separates document model from service implementation.
Proposed protected behavior: Version originals, redactions and OCR artifacts as distinct immutable objects with parent digest and explicit representation audience.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:250` (`pub fn document_held(`): Single document lookup reads the persisted record and returns its presentation shape.

Reconciliation rule: Record metadata and underlying artifact bytes maintain separate identity evidence; editing a title must not imply a new artifact revision.

# Integration

```text
authorized source evidence and policy cut
   ↓
immutable document content and edition types
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible documents, frames or scoped records. Apply explicit decoded-byte, processing and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Synthetic document D has title revision 2 but the same artifact digest as revision 1; preserve both metadata editions and one artifact identity.

Proposed acceptance IDs DOX06, DOX07, DOX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX01, DX04, DX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
