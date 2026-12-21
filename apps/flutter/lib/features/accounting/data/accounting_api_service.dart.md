# File companion: accounting_api_service.dart

**Exact source:** [apps/flutter/lib/features/accounting/data/accounting_api_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/accounting_api_service.dart)

**Git blob:** `9ffe9b57247ae97bf12525dbf0b8edd459864cc2` · 21589 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The pinned getJournalEntries refresh deletes cached journal-entry rows and then deletes all journal lines before reinserting the server response. The upgraded contract must commit an exact-Book replacement of synced records and their lines atomically, preserve unsynced draft lines, and reject late or partial reads without emptying other Book data. The offline fallback must read the same requested Book, not the current screen selection.

## Proposed acceptance (NotRun)

Seed local storage with one synced A entry, one unsynced A draft with two lines, and one synced B entry. Return a complete A response replacing the first entry and assert the A draft's two lines and B's entry/lines survive unchanged. Then interrupt replacement after its first DB operation and assert the entire pre-refresh set, including both line collections, remains visible.
