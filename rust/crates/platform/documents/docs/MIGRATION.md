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
