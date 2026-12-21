# File companion: group_savings_page.dart

**Exact source:** [apps/flutter/lib/features/group_savings/presentation/group_savings_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/group_savings/presentation/group_savings_page.dart)

**Git blob:** `3317880cae757db014e35a3099ecd22a696b9112` · 18857 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

A group detail reload reads group, members, contributions and payouts separately; each requires a shared active group/cycle generation or explicit unavailable status. Cycle advance captures the authorized previous cycle and is not proof a payout was made.

## Proposed acceptance (NotRun)

Confirm G cycle 2→3 and return a matching transition receipt with payouts unavailable. Show cycle 3 with payout status unknown and keep existing payout history scoped. A delayed group read from cycle 2 cannot overwrite current generation or report the advance as failed.
