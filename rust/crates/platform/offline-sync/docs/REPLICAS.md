# Replicas

**Contract:** TRUST4-OS-02 · **Owner lane:** Offline Sync · **Status:** Proposed; runtime verification NotRun.

**Source:** [75. Complete documentation architecture, line 2762](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2762). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Register stable scoped replica identity, generation and lifecycle. Replacement requires separate enrollment and cannot inherit progress silently.

## Authority and compatibility

Sync owns staged coordination, replica and transport progress; the original owner decides final domain effects. Security and authoritative identity/tenancy providers retain their respective roles. Pinned legacy behavior and current support must be mapped before rollout.

Preserve original scope, intent, digest, revision and recorded stage. Treat old ambiguous receipts as unqualified, not Applied. Never assume an outcome or silently widen a scope.

## Failure and recovery contract

GenerationMismatch leaves registry and existing watermark unchanged.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-OS-02-A1)

Replace generation 3 with 4; each continuation is bound to its original generation.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
