# File companion: local_database.dart

**Exact source:** [apps/flutter/lib/core/local_db/local_database.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/local_db/local_database.dart)

**Git blob:** `5489f4c0d0bb5b1fe2b292ae8e42e33626467605` · 5622 bytes · mode `100644`

**Profile and scope:** Flutter local state. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Do not certify ephemeral implementations as durable

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `5489f4c0d0bb5b1fe2b292ae8e42e33626467605`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Mobile persistence

**Typed input and preconditions:** BackendCapability, Book/Device/Draft IDs and revision; pinned LocalDatabaseImpl uses maps.

**Required result:** Only admitted persistent backend emits LocalCustodyReceipt verified after exact scoped readback

**Failure/no-effect boundary:** Protected save to ephemeral backend is UnsupportedDurability, not Saved

**Acceptance cases (NotRun):**

- B107-06-A: In-memory draft lacks restart guarantee
- B107-06-B: Persistent readback after real cold restart keeps draft ID, scope and amount


## Implementation upgrade

The map-backed implementation is an in-memory local adapter. Marking a journal synced changes local state only and cannot certify durable remote application or persistence across process restart.

## Proposed acceptance (NotRun)

Save a synthetic journal, assert it appears in getUnsyncedJournalEntries, mark it synced and verify local pending removal. A fresh instance does not claim to restore it or generate an owner receipt.
