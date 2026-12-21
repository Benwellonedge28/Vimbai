# File companion: npo_page.dart

**Exact source:** [apps/flutter/lib/features/npo/presentation/npo_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/npo/presentation/npo_page.dart)

**Git blob:** `5715379209ab2391850426e65610fe8cc8fab502` · 23578 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

User-supplied annual revenue selects size band; an omitted estimate differs from explicit zero. The pinned create form rejects invalid nonblank text but supplies zero when omitted. Keep that fallback only as unqualified compatibility; no tier decision is derived from missing revenue.

## Proposed acceptance (NotRun)

Submit organization A with blank annual estimate, then organization B with explicitly entered 0. A remains revenue unqualified and must not display a verified revenue-based size decision; B retains supplied exact zero. Submit invalid text and assert no create request.
