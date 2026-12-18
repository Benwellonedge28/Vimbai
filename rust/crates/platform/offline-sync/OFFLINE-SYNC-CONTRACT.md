# OFFLINE SYNC CONTRACT

**Contract:** TRUST5-111 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 377](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L377).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Establish scoped protocol admission, immutable custody, verified per-stage progress and original-identity recovery. Domain owners decide effects; current revocation gates continuation. Historical receipt is not Applied.

## Boundary

Offline Sync owns staging and progress; domain owners confirm protected or financial effects.

## Failure

SyncAuthorityUnqualified blocks effect and uncertain results use original attempt resolution.

## Acceptance fixture TRUST5-111-A1

Interrupt before stage, after receipt and after effect; verify zero, pending and one confirmed effect cases independently.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
