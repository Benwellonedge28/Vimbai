# Access control integration

**Contract:** TRUST4-OS-68 · **Owner lane:** Offline Sync · **Status:** Proposed; runtime verification NotRun.

**Source:** [75. Complete documentation architecture, line 2809](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2809). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Resolve exact resource, verb, tenant, Book and device grant at settlement. A qualified offline profile covers local provisional capture only.

## Authority and compatibility

Sync owns staged coordination, replica and transport progress; the original owner decides final domain effects. Security and authoritative identity/tenancy providers retain their respective roles. Pinned legacy behavior and current support must be mapped before rollout.

Preserve original scope, intent, digest, revision and recorded stage. Treat old ambiguous receipts as unqualified, not Applied. Never assume an outcome or silently widen a scope.

## Failure and recovery contract

CurrentGrantUnavailable blocks protected effect or disclosure.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-OS-68-A1)

Revoke write during disconnect; reconnect never commits.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
