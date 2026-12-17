# File companion: amount.dart

**Exact source:** [apps/flutter/lib/core/api/amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart)

**Git blob:** `a923b849dc3a0eda132b72eaf01c600593eecaf8` · 12507 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Uses a typed representation with six decimal places and an explicitly floating conversion boundary.

**Per-file requirement:** Do not route authoritative money through a display float; qualify exact admitted native values and reject precision outside the selected compatible profile rather than implying arbitrary scale here.

**Acceptance (NotRun):** An admissible decimal string beyond reliable float precision survives local draft round-trip exactly; missing or invalid value never becomes a confirmed zero journal.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).
