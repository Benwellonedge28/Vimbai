# File companion: organisation_models.dart

**Exact source:** [apps/flutter/lib/features/organisations/models/organisation_models.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/organisations/models/organisation_models.dart)

**Git blob:** `5c9a7890ed755957c2f0be42899ce84b8565bcfa` · 1641 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep organization’s stable ID independent of presentation name and membership label so duplicate display names never collapse selection rows.

## Proposed acceptance (NotRun)

Decode two organizations both named Market with distinct IDs. Rename one to Market East and verify original selected ID and sibling unchanged.
