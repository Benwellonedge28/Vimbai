# Invariants

**Contract:** TRUST4-DO-06 · **Owner lane:** Documents · **Status:** Proposed; runtime verification NotRun.

**Source:** [58. Documentation architecture, line 2093](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2093). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Before publication validate stable ID, tenant/Book scope, digest, lineage and referenced immutable revisions. Corrections create successors.

## Authority and compatibility

Documents owns immutable document revisions and rendition/issuance decisions; Security decides protected authorizations, Books owns Book identity and attachment context.

Preserve original bytes, exact labels and qualifier provenance; do not silently upgrade historic claims.

## Failure and recovery contract

ImmutableRevisionConflict prohibits in-place overwrite.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-DO-06-A1)

Corrected scan adds a revision while old snapshot returns original bytes and original digest.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns integrity, confidentiality and release invariants.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 87144ee76d73586bc5e63e9158253c5b49750c0c): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Content digest receipt metadata, byte scope, transformation and acceptance remain independent. A stale decision can't release bytes.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:529` (`pub fn documents_held_counted(`): Current counting traverses live document records and groups by stored type and status.

Reconciliation rule: An aggregate count does not certify individual source artifacts; preserve record identities and completeness evidence independently.

# Integration

```text
authorized source, page or recognition evidence
   ↓
integrity, confidentiality and release invariants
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

File-specific proposed acceptance (NotRun): Synthetic catalog returns held count 2 but one artifact has no verified byte reference; return count 2 with one unresolved artifact evidence item.

Proposed acceptance IDs DOX06, DOX09, DOX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
