

# Flutter offline and restart verification

## 14.1 Document identity

**Work package** Flutter offline and restart verification · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `apps/flutter/test/features/books/book_sync_offline_test.dart` · **Design path** `docs/design/components/apps/flutter/test/features/books/book_sync_offline_test.dart.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `de3078b80f244742506f79722141207205ebb860` · **Review** Complete test file reviewed and mapped to queue/client source.

**Authority and responsible component** Flutter Books feature owns local client verification. Engine integration is covered separately.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Verify offline behavior, exact acknowledgements and local restart using the real client service and ephemeral per-device SQLite.

## 14.3 Existing implementation

The suite currently proves shared ApiClient maps socket failure to OfflineException when creating a Book and that creation registers a device on the expected route. It uses sqflite FFI and a mock transport. There is no coverage here for paginated pull or interrupted cursor commits.

## 14.4 Architectural design

Add a deterministic two-device harness using independent SQLite locations and a programmable request/response script. Capture protected transport shape without preserving credentials. Local storage assertions inspect applied and pending state after close/reopen.

## 14.5 Directory and file structure

Keep focused widget-free service tests in this file. Stable wire fixtures follow the engine contract and real process parity is a separate suite. Reuse the existing client transport injection and temporary directory support.

## 14.6 File-level specifications

Provide fixture factory for seeded registry, independent device identity and synthetic storage. Add a failpoint-enabled local DB transaction adapter once supported. Assertions compare per-entry persisted identity, sequence, status and digest, not only response totals.

## 14.7 Behavioural contracts

Run all success and failure scenarios with fixed operations, two pages and explicit cursor. Simulate missing key, transport disconnect before returned receipt, lost acknowledgement and interruption before local commit. Tear down local DBs before deleting fixture directories.

## 14.8 Data contracts

Fixture rows use distinct IDs and exact sequence representations. Validate no noncontiguous page can advance watermark and no same ID with changed digest can replace durable data.

## 14.9 Financial invariants

A persisted pending queue and local cursor do not confer posting readiness. Test preservation of exact payload bytes from local protected queue to remote receipt verification.

## 14.10 Error handling

Assert typed exception and unchanged local state for malformed responses. Plain socket errors remain mapped to application offline profile. Explicitly distinguish wire parsing, protected-key and storage failures.

## 14.11 Integration

Match current ApiClient and local DB class. Run contract vectors against engine when actual supported Rust/Flutter tooling is available. No proof beyond exercised boundaries.

## 14.12 Migration

Retain existing opening/connectivity tests. Add migration fixtures for legacy registry cursor and encrypted entries without corrupting originals.

## 14.13 Security and privacy

Use generated fake credentials and no production Book data, never assert full token in a log. Verify missing protection refuses shared queueing.

## 14.14 Resource management

Keep fixture count and test operation deadlines deterministic with synthetic scheduler. No wall-clock timing criterion for concurrency.

## 14.15 Implementation sequence

Finalize wire → add helper/setup and paging fixtures → add interruption recovery fixtures → exercise existing compatibility cases and real-service parity.

## 14.16 Verification

Plan page_cursor_follows_last_committed_entry, interrupted_apply_keeps_prior_cursor, identical_receipt_is_idempotent, changed_receipt_does_not_acknowledge_pending, and missing_key_does_not_send_shared_ciphertext.

## 14.17 Acceptance criteria

D4 depends on final testable SQLite failpoint, wire envelope, synthetic key provider and migration interface. Acceptance requires verifying local SQLite state after process-equivalent reopen.

## 14.18 Outstanding decisions

Existing file was reviewed but tests were not executed. No freeze.
