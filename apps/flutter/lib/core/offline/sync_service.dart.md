# File companion: sync_service.dart

**Exact source:** [apps/flutter/lib/core/offline/sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/offline/sync_service.dart)

**Git blob:** `44c3fe0f8493b59d56af609637a489770355ab27` · 4565 bytes · mode `100644`

**Profile and scope:** Flutter local state. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Fence background work and retain original Book

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `44c3fe0f8493b59d56af609637a489770355ab27`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Outbox dispatcher; server owns posting

**Typed input and preconditions:** Session generation, per-item BookId, operation digest, grant and dependency receipt; legacy timer and connectivity push accounts ahead of journals.

**Required result:** Recheck scoped generation before next dispatch and effect handling; classify unknown at same original ID

**Failure/no-effect boundary:** Timer stop, connectivity and empty queue are not financial confirmation

**Acceptance cases (NotRun):**

- B107-08-A: Timer and reconnect overlap without duplicate protected operation
- B107-08-B: Logout during processing prevents subsequent staged send and late UI updates


## Implementation upgrade

Keep replay order and original Book references: offline accounts are sent before dependent journals and any failed item remains distinct from confirmed application.

## Proposed acceptance (NotRun)

Run synthetic sync with active Book B and local account/journal from Book A. Spy on push order and Book argument; both operations target A and no failure at the fake owner may be turned into a receipt.
