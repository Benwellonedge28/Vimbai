# File companion: book_sync_service.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`createBook` sends the currency the person chose. The engine keeps dollars when none is sent. The choice is tested in `test/features/books/create_book_money_test.dart`; the engine's side in `rust/apps/api-server/tests/money_of_the_book_http.rs`.

**Exact source:** [apps/flutter/lib/features/books/data/book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart)

**Git blob:** `25d35342706788fcac4373d5fdd6a00115204150` · 41521 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Uses a shared client for typed unreachable-engine failures and treats generic delivery separately from offline journal confirmation.

**Per-file requirement:** Preserve already-enrolled local pending operations and recheck current Book membership and enrollment before reconnect dispatch; retain original operation ID and never clear a financial draft using generic sync counters.

**Acceptance (NotRun):** With enrolled Book B1, cold restart keeps the same operation ID; if current membership is revoked, keep recoverable data under applicable policy with zero new dispatches.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Distinguish accepted membership from device readiness

### Ownership

This file owns the client acceptance request and its local readiness record for one Book.

### Does not own

This file does not own server membership decisions, notification delivery or automatic readiness confirmation.

### Invariants

The current owner outcome may be active while the current device cannot load the Book. Preserve both facts independently.

### Integration

~~~text
user-approved invitation acceptance
   ↓
BookSyncService reconciliation
   ↓
local registry and Book page
~~~

### Scalability

Reconcile one scoped operation per call without materializing all invitation history.

### Determinism

Same owner outcome, operation identity and local readiness evidence yield the same qualified record on replay.

### Resource safety

If response or local persistence is interrupted, resolve the original acceptance before issuing another command; do not expose unready content.

### Errors

Distinguish rejection, unknown outcome and accepted-but-unavailable on this device.

### Serialization

Keep legacy registry status readable. Store owner outcome reference and local readiness separately without private device material in diagnostics.

### Testing

Proposed; NotRun. Mock accepted owner outcome with no local readiness evidence. Show accepted-but-unavailable; a second tap does not issue a second acceptance.

Provenance: pinned owner source, line 745; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#IN75-01`.

---

## Reconciled contract: Client outbox confirmation and durable pull cursor

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Client outbox confirmation and durable pull cursor

### 14.1 Document identity

**Work package** Client outbox confirmation and durable pull cursor · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `apps/flutter/lib/features/books/data/book_sync_service.dart` · **Design path** `apps/flutter/lib/features/books/data/book_sync_service.dart.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `3e5e3141bb331c49ee7dfcd30de25f6b547b718e` · **Review** Registry, per-Book schema, crypto envelope, device enrollment, enqueue, push, pull and local-read flows reviewed. Remaining administration/key functions are inventory only.

**Authority and responsible component** Flutter Books data layer. Engine owns sync receipts and sequences, and local SQLite controls durable application.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Preserve every queued encrypted operation and import paged server results exactly once. Synchronize local recovery status with actual committed receipts and the locally applied feed.

### 14.3 Existing implementation

Registry stores role/status, device ID, Book key and local_seq. Per-Book database stores entries with pending and seq. syncBook retries recursively after registration, acknowledges all selected rows with the same returned high-water value and advances local_seq to book_seq after one pull page. The high-water may be beyond the last row actually applied. enqueueEntry encodes unencrypted JSON when book_key is empty. The per-Book and registry databases are distinct.

### 14.4 Architectural design

Use a per-Book sync state machine with queued, submitted with stable batch identity, confirmed, conflict, and paused outcomes. Derive UI status from durable state. Store authoritative applied cursor in the same per-Book transaction as validated incoming rows. Keep server high-water and local commit cursor separate.

### 14.5 Directory and file structure

Keep client authority in book_sync_service.dart and dependent Book store contracts. Engine source is offline-sync/src/sync.rs. Existing offline tests use a mock transport and per-device SQLite fixtures. Crypto envelope and key state remain with the configured key authority.

### 14.6 File-level specifications

Propose enqueueValidated(BookScope, Payload) -> EntryId, pushPending(BookScope, Budget) -> PushOutcome and applyPage(BookScope, AuthorizedPage) -> AppliedCursor. Persist operation ID, scoped key, digest and receipt binding separately. Inject transport and store through existing service boundaries and keep compatible public result shape until negotiated API changes.

### 14.7 Behavioural contracts

Verify membership capability and valid Book key before shared queueing. Do not send a queued entry lacking authenticated encryption where the shared profile requires it. Serialize attempts per Book, perform at most one device registration attempt per sync cycle and persist stable operation identity before network send. On push success validate exact receipt for selected IDs/digests and store per-entry sequence; repeated receipts do not create new effects. On pull validate ordered contiguous entries up to the snapshot high-water. Same ID/digest is replay; divergent digest or inconsistent sequence causes a protected conflict. In one local transaction apply page entries and cursor of the highest durably applied contiguous sequence. Continue across pages within budget.

### 14.8 Data contracts

Keep wire sequence in exact integer representation. Store Book identity, authorized snapshot generation and applied watermark in the per-Book database. Retain legacy registry cursor only for migration and display provenance. Distinguish local display time, server sequence and application cursor. Define authenticated v2 envelope field binding with the server contract before activation.

### 14.9 Financial invariants

No sync cursor may advance past unapplied financial effects. A confirmed encrypted transport receipt is distinct from authorized ledger application. Preserve corrections, exact amounts and chain-relevant bytes during decode and recovery.

### 14.10 Error handling

Classify paused/offline, missing device, missing key, invalid envelope, old membership, divergent replay, commit unresolved and local I/O separately. Preserve pending rows on any failure. Resolve remote receipt status before retry after ambiguous success. Remove response-body details from user-visible errors.

### 14.11 Integration

Use actual Flutter ApiClient with version negotiation and authorized Book selector matching path. Engine supplies validated receipt and stable snapshot fields. Different deployment/device profiles cannot share cursor or keys implicitly.

### 14.12 Migration

Migrate data transactionally. Check imported local rows and resolve a verified last contiguous sequence using a compatible server snapshot before replacing old local_seq. Requeue only entries with proven missing receipts. Preserve legacy key envelope bytes and restrict new shared writes to supported authenticated formats.

### 14.13 Security and privacy

Review use of local key material and protected storage under the offline security contract. Missing keys refuse protected shared enqueue. Bind device and operation to the signed envelope, reject cross-Book replay, and keep tokens and entry content out of diagnostic logs. Do not silently regenerate missing keys.

### 14.14 Resource management

Use bounded push/pull page budgets, local DB handle lifecycle and backoff with cancellation. Resume next cycle from durable state. Gate catch-up by per-Book resources so one large Book cannot monopolize the device.

### 14.15 Implementation sequence

Pin sync receipt and envelope schemas → implement local journal state and atomic cursor → migrate queue replay and key checks → integrate UI and exercise multi-page interruption/recovery.

### 14.16 Verification

Plan one_push_receipt_maps_each_entry_to_its_own_sequence, interrupted_local_apply_keeps_old_cursor, server_high_water_never_skips_unapplied_page, missing_device_does_not_recurse and shared_enqueue_without_key_fails. Drive both mock and real-engine parity cases.

### 14.17 Acceptance criteria

D4 requires exact protocol and storage schema, key/adoption matrix, complete remaining source review and approved old cursor reconciliation. Implementation requires no skipped, repeated or unverifiable effects under real-device restart.

### 14.18 Outstanding decisions

Complete key/identity profile, legacy cursor migration, and server receipt changes before activation. No tests or freeze.
