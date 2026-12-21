# Interoperability

**Contract:** TRUST4-DO-05 · **Owner lane:** Documents · **Status:** Proposed; runtime verification NotRun.

**Source:** [58. Documentation architecture, line 2106](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2106). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Stage known format under exact edition; preserve original digest and mapping of identities, quantities and attachments. Require explicit loss declarations.

## Authority and compatibility

Documents owns immutable document revisions and rendition/issuance decisions; Security decides protected authorizations, Books owns Book identity and attachment context.

Preserve original bytes, exact labels and qualifier provenance; do not silently upgrade historic claims.

## Failure and recovery contract

UnsupportedCriticalField withholds interpreted record.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-DO-05-A1)

Same displayed amount but changed scale metadata fails lossless qualification if scale belongs to source semantics.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns protected format exchange and rerender.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 7b3f82d29de4be3992ad702dc52916560002bc53): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Version format and conversion method; store raw/document identities and check outbound derivatives include only approved layers and metadata.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:260` (`pub fn download_document(`): Document download response contains file name, MIME type, size and encoded content fields.

Reconciliation rule: Export/import compatibility retains original filename and MIME declaration separately from independently observed artifact format; absent declarations remain distinct.

# Integration

```text
authorized source, page or recognition evidence
   ↓
protected format exchange and rerender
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

File-specific proposed acceptance (NotRun): Synthetic object X with missing MIME declaration displays compatibility fallback but preserves missing original metadata when re-imported.

Proposed acceptance IDs DOX07, DOX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
