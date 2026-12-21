# File companion: book_inbox_page.dart

**Exact source:** [apps/flutter/lib/features/books/presentation/book_inbox_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/presentation/book_inbox_page.dart)

**Git blob:** `bf22417e1672086258320c696d9a0821f188f20b` · 23552 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Separate receipt intake from posting

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `bf22417e1672086258320c696d9a0821f188f20b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Inbox UI and Documents intake

**Typed input and preconditions:** Scoped capture request, stage receipt, route generation and optional pending count; pinned loads counts and inbox separately.

**Required result:** Show intake stage only and recheck scope before display; post separately on independent evidence

**Failure/no-effect boundary:** Unknown count not zero; prior Book responses do not overwrite current rows

**Acceptance cases (NotRun):**

- B107-16-A: Receipt capture shows staged/inbox without posting
- B107-16-B: Late B1 refresh cannot replace B2


## Implementation upgrade

Keep captured and reviewed rows distinct from independently confirmed posting; the refresh status of pending offline counts is separate from the inbox read and cannot label unavailable counts zero.

## Proposed acceptance (NotRun)

A successful B1 inbox response returns three staged rows while pending-count lookup fails. Show those rows as staged with pending counts unavailable, not zero. A later count result of zero may be labelled zero only for the still-current Book and refresh generation.
