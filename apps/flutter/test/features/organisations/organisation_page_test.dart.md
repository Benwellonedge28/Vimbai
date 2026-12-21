# File companion: organisation_page_test.dart

**Exact source:** [apps/flutter/test/features/organisations/organisation_page_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/organisations/organisation_page_test.dart)

**Git blob:** `9dcd2c94df544176404e72b7029a632133e677f9` · 5731 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Extend failure-versus-empty coverage to a refresh after previously successful list with cached selection preserved.

## Proposed acceptance (NotRun)

Initial fake lists Org O and Book A; second list fails. Render failure and retain stale O with no empty-state prompt and no additional move.
