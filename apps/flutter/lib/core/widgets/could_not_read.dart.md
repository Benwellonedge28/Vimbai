# File companion: could_not_read.dart

**Exact source:** [apps/flutter/lib/core/widgets/could_not_read.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/widgets/could_not_read.dart)

**Git blob:** `07c978afb549cdce600c6f9f5dd1829ceed67cc6` · 1929 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Keep failure separate from empty results

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `07c978afb549cdce600c6f9f5dd1829ceed67cc6`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Presentation

**Typed input and preconditions:** ScopedFailure, safe message and optional read retry; pinned reason removes exception prefix.

**Required result:** Render sanitized failure and approved retry distinctly from confirmed empty or stale view

**Failure/no-effect boundary:** Do not display raw protected diagnostics or retry a mutation through a read widget

**Acceptance cases (NotRun):**

- B107-10-A: Confirmed empty is not CouldNotRead
- B107-10-B: Offline failure shows helpful retry without measured zero
