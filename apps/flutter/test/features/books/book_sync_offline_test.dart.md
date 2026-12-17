# File companion: book_sync_offline_test.dart

**Exact source:** [apps/flutter/test/features/books/book_sync_offline_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart)

**Git blob:** `de3078b80f244742506f79722141207205ebb860` · 3405 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Expects initial Book creation without an engine to fail with typed offline failure and checks online server answer.

**Per-file requirement:** Preserve that existing difference between fresh enrollment and already-enrolled offline use; do not invent a server Book ID, key or registration.

**Acceptance (NotRun):** Engine unreachable without prior enrollment fails without creating locally authoritative Book; independently enrolled B1 can reopen eligible cached read state.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).
