# RETENTION MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Version scoped policy and separate archiving, logical detachment and physical purge. Check effective hold, replicas and dependencies before each irreversible step. Do not specify an invented default retention duration.

## Acceptance and refusal

Hold arriving after candidate selection blocks purge. Missing proof or failed dependent disposal leaves result incomplete.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns purpose-bound retention and deletion closure.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/platform/documents/src/documents.rs:250` (`pub fn document_held(`): The Documents service exposes individual held records separately from display operations.

Revision 64 source observation at 2187ba166dcc (blob 02a475cd3cad8c077952dd8c9084468727d1be5d): The pinned Documents design places this topic in its own owner document.

Proposed qualified behavior: Revalidate retention versus active hold, preserve approved-scope minimal evidence and verify actual deletion separately from queued request.

Revision 43 source observation at 2187ba166dcc (blob 02a475cd3cad8c077952dd8c9084468727d1be5d): Repository carries retention rules separately from record deletion implementation.
Proposed protected behavior: Readiness requires per-replica, index, preview and derivative coverage or documented hold; preserve restricted minimal evidence, not full removed contents.

Reconciliation rule: Retention review metadata records specific document identity and edition plus observed availability; absent read result does not prove permanent removal or completed disposition.

# Integration

```text
authorized source evidence and policy cut
   ↓
purpose-bound retention and deletion closure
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

File-specific proposed acceptance (NotRun): Given mock document D1 previously observed and currently unavailable during retention review, preserve prior identity and mark present availability unknown, not verified deleted.

Proposed acceptance IDs DOX14, DOX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX05, DX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]