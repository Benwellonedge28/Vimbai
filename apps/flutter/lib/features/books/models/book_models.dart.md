# File companion: book_models.dart

**Exact source:** [apps/flutter/lib/features/books/models/book_models.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/models/book_models.dart)

**Git blob:** `3ea923452ca9ab2f87a0966995ae2e3503e70758` · 4024 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Preserve invitation aliases without active access

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3ea923452ca9ab2f87a0966995ae2e3503e70758`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Books model and authority

**Typed input and preconditions:** Versioned MembershipState and original token; pinned recognizes pending and invited.

**Required result:** Normalize both aliases to invitation view with no active access

**Failure/no-effect boundary:** Unknown/revoked status remains distinct and cannot be upgraded from cached alias

**Acceptance cases (NotRun):**

- B107-18-A: Both pending tokens display invitation
- B107-18-B: Unknown status cannot become active
