# File companion: fixed_assets_service.dart

**Exact source:** [apps/flutter/lib/features/assets/data/fixed_assets_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/assets/data/fixed_assets_service.dart)

**Git blob:** `c68e86530e41e69c801f69f6e47136c86f90e5e3` · 8955 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The history view orders depreciation by recorded period; ordering does not create an owner charge or change asset register state.

## Proposed acceptance (NotRun)

Return out-of-order fake charge rows with different periods and stable IDs; check descending result, original IDs and zero mutation requests.
