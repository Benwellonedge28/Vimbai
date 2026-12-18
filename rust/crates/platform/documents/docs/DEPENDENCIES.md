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
