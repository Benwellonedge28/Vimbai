# File companion: npo_scale_service.dart

**Exact source:** [apps/flutter/lib/features/npo/data/npo_scale_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/npo/data/npo_scale_service.dart)

**Git blob:** `b161f4fc50861a265e3ca17a6840bd2d5cebd944` · 8097 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Revenue and donation operations, their receipt data and receipt verification are distinct from reports. A nonempty returned receipt number cannot by itself authorize a receipt claim for another organization, and a verification reply must bind to the intended receipt identity.

## Proposed acceptance (NotRun)

With a fake service, send authorized donation USD9.000001 for organization A and return a receipt number scoped to B; require unresolved receipt for A while preserving exact sent amount. Deliver independently verified A evidence and permit an A receipt display without asserting external settlement.
