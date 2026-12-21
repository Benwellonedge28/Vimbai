# Accessibility

**Contract:** TRUST4-DO-01 · **Owner lane:** Documents · **Status:** Proposed; runtime verification NotRun.

**Source:** [58. Documentation architecture, line 2107](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2107). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Preserve structural roles, language, reading order and alternative-text provenance in revisioned renditions; actual accessibility proof belongs to rendering and UI owners.

## Authority and compatibility

Documents owns immutable document revisions and rendition/issuance decisions; Security decides protected authorizations, Books owns Book identity and attachment context.

Preserve original bytes, exact labels and qualifier provenance; do not silently upgrade historic claims.

## Failure and recovery contract

AccessibilityEvidenceIncomplete prevents accessible-output claim, preserving original.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-DO-01-A1)

Table rendition without header association fails qualification even when OCR works.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns accessible purpose-bound document presentation.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 32b50ad21e0d766558d7775a9c4fd9fd84cbf870): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Semantic text can reveal metadata/hidden content despite a visual mask; accessible exports must reflect authorized redacted derivative only.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:279` (`pub fn preview_document(`): Existing preview boundary returns image files and rejects previews for other MIME types.

Reconciliation rule: Accessibility metadata distinguishes preview unavailable from content absent, preserving original document identity and representation status for readers.

# Integration

```text
authorized source, page or recognition evidence
   ↓
accessible purpose-bound document presentation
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

File-specific proposed acceptance (NotRun): Synthetic text document D has no supported preview; reader displays unavailable preview distinct from no stored document and retains D metadata.

Proposed acceptance IDs DOX07, DOX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
