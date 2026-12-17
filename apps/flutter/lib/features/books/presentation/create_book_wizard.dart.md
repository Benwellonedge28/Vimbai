# File companion: create_book_wizard.dart

**Exact source:** [apps/flutter/lib/features/books/presentation/create_book_wizard.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/presentation/create_book_wizard.dart)

**Git blob:** `25310f81e0819f389feaaed76a16219bd2020465` · 12057 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Separate Book creation from placement

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `25310f81e0819f389feaaed76a16219bd2020465`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Books and Tenancy own separate results

**Typed input and preconditions:** CreateOpId, BookProfile and optional folder/org placement; wizard invokes createBook before separate placement.

**Required result:** Render creation only from receipt and optional placement as independent operation

**Failure/no-effect boundary:** Offline fresh create does not invent authoritative Book, key or selection

**Acceptance cases (NotRun):**

- B107-12-A: Created Book remains valid after declining organization placement
- B107-12-B: Unreachable engine before creation shows typed offline failure without local server Book
