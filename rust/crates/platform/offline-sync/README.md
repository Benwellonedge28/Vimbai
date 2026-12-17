# README

**Contract:** TRUST5-112 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 375](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L375).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Route protocol, checkpoints, ownership migration and restore; distinguish staged, received and owner-applied.

## Boundary

Offline Sync owns staging and progress; domain owners confirm protected or financial effects.

## Failure

SyncIndexAuthorityConflict on second authoritative Book registry.

## Acceptance fixture TRUST5-112-A1

Recovery author reaches checkpoint and receipt rules before attempting switch.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.

## Navigation

- [Canonical pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)
- [OFFLINE-SYNC-CONTRACT.md](OFFLINE-SYNC-CONTRACT.md)
- [docs/CHECKPOINTS.md](docs/CHECKPOINTS.md)
- [docs/BOOK_OWNERSHIP_MIGRATION.md](docs/BOOK_OWNERSHIP_MIGRATION.md)
- [docs/RECOVERY.md](docs/RECOVERY.md)
