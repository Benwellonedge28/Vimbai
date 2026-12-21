# OFFLINE MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Offline edits carry scoped device, operation ID, base revision and policy evidence. Provisional is not issued or approved. Reconnect revalidates current authority and original outcome before writes.

## Acceptance and refusal

A draft against a newer superseded base conflicts without last-write-wins. Already accepted exact retry resolves its existing receipt.


# Ownership

This file owns local capture and document synchronization.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob fe03e0e0cdc5c093dec06fba82f2022727252e67): The pinned Documents design places this topic in its own owner document.

Proposed qualified behavior: Capture remains provisional and versioned on device, do not offer provisional read to others; re-check Book and provider limits before sync.

Revision 43 source observation at 2187ba166dcc (blob fe03e0e0cdc5c093dec06fba82f2022727252e67): Offline design exists alongside Book-scoped document routes.
Proposed protected behavior: Queue local draft and original IDs independently of upload/readback, enforce current authority on reconnection and keep uncertain transfer resumable.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:250` (`pub fn document_held(`): Current held document retrieval is a stored document metadata lookup by stable ID.

Reconciliation rule: A local metadata snapshot must be labeled as locally observed with its edition; it cannot prove a remote acknowledgement or current revision.

# Integration

```text
authorized source evidence and policy cut
   ↓
local capture and document synchronization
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

File-specific proposed acceptance (NotRun): Synthetic offline snapshot D1 exists while remote evidence is absent; show locally observed D1, remote revision unavailable.

Proposed acceptance IDs DOX03, DOX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX03, DX05, DX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
