# File companion: book_context.dart

**Exact source:** [apps/flutter/lib/features/books/data/book_context.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_context.dart)

**Git blob:** `78d98a45eb99e642f1e76c7ccc8d74f06e94ce9e` · 1845 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Treat selected Book header as context not authority

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `78d98a45eb99e642f1e76c7ccc8d74f06e94ce9e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Client scope; server authorizes

**Typed input and preconditions:** Nullable BookId, selection generation, legacy fallback role/tier; existing header only X-Book-ID.

**Required result:** Selected B1 request continues to emit compatible header, clearing removes and fences view

**Failure/no-effect boundary:** Fallback viewer/personal does not authorize entitlement or data

**Acceptance cases (NotRun):**

- B107-17-A: Selecting/clearing B1 emits/removes header and invalidates callback
- B107-17-B: Unknown role fallback cannot pass a protected grant query


## Implementation upgrade

Snapshot the selected Book at request start, carry that identity through consumer completion, and do not let a stale completion redefine the currently displayed Book context. Keep the selected header as routing context only.

## Proposed acceptance (NotRun)

Queue an ordinary B1 list read, select B2 with the same display name and then complete B1. Verify the B1 request retained the B1 identifier and consumer rejects its old-generation result; a fresh B2 read updates the view.
