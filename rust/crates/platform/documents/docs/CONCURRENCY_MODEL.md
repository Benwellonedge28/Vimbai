# CONCURRENCY MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Require expected document revision and authority generation at a publishing owner. Same scoped operation ID and digest resolves one disposition; changed digest conflicts. Recheck live output rights after pinning.

## Acceptance and refusal

Only one edit/issue wins from a shared stale base. Revoked permission stops later output; prior exact receipt needs separately authorized lookup.


# Ownership

This file owns document mutation ordering and cleanup.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 9ae307d76d09e71718254929bafb1d86e2fe49e6): The pinned Documents design places this topic in its own owner document.

Proposed qualified behavior: Use Safe Rust and durable expected revision under protected authority; slow decoder/provider calls remain outside mutation locks.

Revision 43 source observation at 2187ba166dcc (blob 9ae307d76d09e71718254929bafb1d86e2fe49e6): Document concurrency has an explicit architecture design.
Proposed protected behavior: Compare expected edition/authority epochs at commit; allow concurrent scoped reads, serialize conflicting finalization and discard no committed evidence.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:250` (`pub fn document_held(`): Document read retrieves metadata from existing records by document identifier.

Reconciliation rule: A read-side document view remains tied to its selected revision independent of a newer revision; consumers cannot silently conflate them.

# Integration

```text
authorized source evidence and policy cut
   ↓
document mutation ordering and cleanup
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

File-specific proposed acceptance (NotRun): Synthetic document D revision 1 is read, then revision 2 appears; historical view returns revision 1 metadata and a new view identifies revision 2.

Proposed acceptance IDs DOX09, DOX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX03, DX06, DX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
