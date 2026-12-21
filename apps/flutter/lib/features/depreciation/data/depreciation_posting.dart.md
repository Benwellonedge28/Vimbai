# File companion: depreciation_posting.dart

**Exact source:** [apps/flutter/lib/features/depreciation/data/depreciation_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/depreciation/data/depreciation_posting.dart)

**Git blob:** `2a53710a9c973ac0369bd86dfcd6b66dc25f6468` · 7471 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

A staged depreciation charge without a journal reference is not posted; asset name fallback is merely display.

## Proposed acceptance (NotRun)

Decode identical exact amounts for two different charges with and without journal reference; show state difference and retained original IDs, never infer posting from amount or display name.
