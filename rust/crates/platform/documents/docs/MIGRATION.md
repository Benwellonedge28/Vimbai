# Migration

**Contract:** TRUST4-DO-07 · **Owner lane:** Documents · **Status:** Proposed; runtime verification NotRun.

**Source:** [58. Documentation architecture, line 2108](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2108). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Fence source revision cut and target schema. Verify staged mappings, attachment completeness and round trip before one authorized cutover.

## Authority and compatibility

Documents owns immutable document revisions and rendition/issuance decisions; Security decides protected authorizations, Books owns Book identity and attachment context.

Preserve original bytes, exact labels and qualifier provenance; do not silently upgrade historic claims.

## Failure and recovery contract

MigrationEvidenceIncomplete leaves source active.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-DO-07-A1)

Crash after shadow verification but before cutover leaves no target writer and resumes at verified checkpoint.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns document migration and baseline data retention.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 7e5f3db378f108f712c42a84e06e9709423670c2): The pinned Documents design places this topic in its own owner document.

Proposed qualified behavior: Require original/derived digests plus link mappings, plan old writer hold on mismatches; same totals or file count insufficient.

Revision 43 source observation at 2187ba166dcc (blob 7e5f3db378f108f712c42a84e06e9709423670c2): Legacy documents include stored bytes, extension-derived type and OCR placeholders.
Proposed protected behavior: Retain original representation and hash; reclassify qualified status only after content readback, new mapping and authorization; no promotion from text availability.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:250` (`pub fn document_held(`): Document metadata lookup represents existing record identity separately from returned content.

Reconciliation rule: Migration retains original stable document ID and metadata history independently of display title; identical names are never enough to merge documents.

# Integration

```text
authorized source evidence and policy cut
   ↓
document migration and baseline data retention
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

File-specific proposed acceptance (NotRun): Two synthetic docs with same title and distinct IDs remain two records after migration with separate source references.

Proposed acceptance IDs DOX11, DOX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX01, DX04, DX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
