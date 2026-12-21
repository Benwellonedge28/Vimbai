# Security model

**Contract:** TRUST4-DO-10 · **Owner lane:** Documents · **Status:** Proposed; runtime verification NotRun.

**Source:** [58. Documentation architecture, line 2100](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2100). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Resolve current action-specific authorization at protected metadata/bytes boundary, use qualified provider interfaces and publish only valid revision.

## Authority and compatibility

Documents owns immutable document revisions and rendition/issuance decisions; Security decides protected authorizations, Books owns Book identity and attachment context.

Preserve original bytes, exact labels and qualifier provenance; do not silently upgrade historic claims.

## Failure and recovery contract

DocumentScopeDenied produces uniform refusal for missing or inaccessible protected resources.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-DO-10-A1)

Cross-tenant caller with exact ID receives no metadata, preview or raw bytes.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md:2100](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2100).

Observed source: The owner design explicitly declares a separate protected-document security-model specification. Document view and provider handoff evidence remain distinct from independent authority.

Required boundary: Required owner Book scope, artifact edition and disclosure observation stay separate; unknown or mismatched required evidence must leave disclosure unqualified, with no document metadata, content or provider action.

**File-specific proposed acceptance (NotRun):** Toy document D1 required scope S1 and supplied owner scope S2 mismatch; expected safe nonqualification, no document content/metadata or provider call. No actual document or access action.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns protected document views and provider mediation.

## Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

## Invariants

Revision 64 source observation at 2187ba166dcc (blob 588fa76519be867700d0b197409c1718bc56abda): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Check exact Book/purpose/generation before any metadata/bytes and at release; prevent cross-Book race or fallback provider egress.

## Integration

```text
authorized source, page or recognition evidence
   ↓
protected document views and provider mediation
   ↓
qualified document, review or downstream consumers
```

## Scalability

No semantic limit is imposed on eligible source pages, evidence objects or revisions. Use explicit resource budgets and resumable continuations.

## Determinism

Pin stable identity, authority/version and actual temporal basis.

## Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

## Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

## Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

## Testing

Proposed acceptance IDs DOX03, DOX08, DOX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
