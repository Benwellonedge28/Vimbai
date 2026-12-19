# Recovery

**Contract:** TRUST4-OS-43 · **Owner lane:** Offline Sync · **Status:** Proposed; runtime verification NotRun.

**Source:** [75. Complete documentation architecture, line 2831](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2831). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Rebuild durable scoped state at verified frontier and resolve uncertain intents by original identity before enabling new protected effects.

## Authority and compatibility

Sync owns staged coordination, replica and transport progress; the original owner decides final domain effects. Security and authoritative identity/tenancy providers retain their respective roles. Pinned legacy behavior and current support must be mapped before rollout.

Preserve original scope, intent, digest, revision and recorded stage. Treat old ambiguous receipts as unqualified, not Applied. Never assume an outcome or silently widen a scope.

## Failure and recovery contract

RecoveryFrontierUnqualified means affected scope stays pending or unavailable.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-OS-43-A1)

Crash after possible apply before reply; recovery checks only original operation and leaves others isolated.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.

## Replacement-device reconciliation

### Ownership

Offline Sync preserves the scoped queue, known frontier, transfer progress, and recovery of unresolved intent. It connects [Books recovery](../../books/docs/RECOVERY.md#replacement-device-recovery-and-book-identity) to [current Tenancy admission](../../tenancy/docs/RECOVERY.md#replacement-device-authority) and independent operation-owner evidence.

### Does not own

Offline Sync does not issue writer grants, change an effect's economic meaning, perform Ledger Core posting, or certify Ledger Services commitment. The pinned [sync implementation](../src/sync.rs) stores opaque entries and handles repeat entry IDs; that compatibility acknowledgement remains a sync-layer fact.

### Invariants

- Keep offline work with its original Book scope, operation ID, immutable intent reference and evidence. A transfer to a replacement device or device ID change must not assign the old operation a new financial identity. Copies are provisional until distinguished from already applied, refused, conflicted or unresolved work.
- Keep the status ladder explicit: **LocalDraft → SyncStored → OwnerApplied**, with **LedgerPosted** only for separately verified Ledger Services evidence. `SyncStored` may be returned again for a duplicate transfer without implying the operation was applied. `OutcomeUnknown` sits outside the success ladder.
- On reconnect or restart, check current authority and owner outcome before any applicable retry. An exact repeat with an owner receipt returns the original status; a changed intent under the same scoped operation ID is a conflict. A timeout or missing reply cannot establish non-application; keep it pending until the owner supplies a conclusive result. Allow retry only under the original identity when the owner proves no effect and current authority permits retry.
- A restored device record does not activate the device. Preserve the inactive behavior of the [store device restore transition](../../../adapters/database/src/sync_device.rs) rather than deriving writer status from the archive or sync checkpoint.

### Integration

~~~text
Verified restored frontier + pending intents + current scope
   ↓
Offline Sync original-operation reconciliation
   ↓
Scoped queue disposition and independently qualified owner receipts
~~~

### Scalability

No semantic limit is imposed on legitimate history or queued operations. Resume bounded batches from a durable per-scope checkpoint; expose backlog, unknown and conflicts rather than silently dropping them. Do not advance a frontier past unverified required gaps.

### Determinism

Pin frontier/cut, original identities, intent references and evidence kind. An exact retransmission has a stable outcome under the same evidence; later authoritative evidence may refine an unknown disposition without rewriting prior history.

### Resource safety

Use safe Rust, scoped streaming and controlled staging retention. Protect contents and visible metadata under current access policy. Recover from power loss without erasing pending work, applying duplicates, or exposing an old writer's contents to an unauthorised recipient.

### Errors

`RecoveryFrontierUnqualified` blocks active replay. `IntentConflict` preserves both conflicting references for authorised review without dispatch. `AuthorityRevoked` stops protected operations. `OutcomeUnknown` requires owner resolution, not guessed rollback or success.

### Serialization

Persist Book scope, frontier edition, original operation ID, immutable intent reference, pending stage and separately typed sync/owner/ledger receipt references. Keep legacy response shape; introduce any qualified wire state explicitly/versionedly. Never map a legacy transport success, unknown value, or missing receipt to posted.

### Testing

**Proposed; NotRun.** Use a synthetic Book and two local device identities. Save one unsynced entry, revoke the original device, then restore to the replacement device. Verify no writer activation from restore, no loss of the draft, and no new protected operation from the revoked device. After separately approved activation, stage the exact original operation. Simulate a lost response after owner commit and verify a single Ledger Services receipt; a sync-only receipt must not show the draft as posted.
