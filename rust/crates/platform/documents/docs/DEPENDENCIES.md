# Dependencies

**Contract:** TRUST4-DO-03 · **Owner lane:** Documents · **Status:** Proposed; runtime verification NotRun.

**Source:** [58. Documentation architecture, line 2094](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2094). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Pin owner contract editions for identity, storage, authorization, rendering and signing. Qualify each independently and do not infer mandatory capability from unrelated success.

## Authority and compatibility

Documents owns immutable document revisions and rendition/issuance decisions; Security decides protected authorizations, Books owns Book identity and attachment context.

Preserve original bytes, exact labels and qualifier provenance; do not silently upgrade historic claims.

## Failure and recovery contract

RequiredDependencyUnqualified blocks affected work only.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-DO-03-A1)

Unavailable signer blocks signing without blocking independently authorized reads.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns document dependency direction.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Observed pinned source `rust/crates/platform/documents/Cargo.toml:11` (`vimbai_store = { path = "../../adapters/database" }`): The Documents manifest declares a shared store adapter alongside Common for document record persistence.

Revision 64 source observation at 2187ba166dcc (blob 74a5d3ab09a8fcf1ceb49af87535aa59ff674122): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Use approved storage, access and media provider ports; a Document view does not derive authority from a recognition result.

Reconciliation rule: Maintain document record semantics in the documents owner and treat storage dependency status separately from observed document artifact and rendering evidence.

# Integration

```text
authorized source, page or recognition evidence
   ↓
document dependency direction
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

File-specific proposed acceptance (NotRun): Mock package graph includes store and a metadata read response with no artifact bytes; report declared edge and metadata result without qualifying file contents.

Proposed acceptance IDs DOX03, DOX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]