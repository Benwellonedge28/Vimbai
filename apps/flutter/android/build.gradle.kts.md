# File companion: build.gradle.kts

**Exact source:** [apps/flutter/android/build.gradle.kts](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/build.gradle.kts)

**Git blob:** `dbee657bb5b9158516486b3a1b47ef8b6fc72a2a` · 537 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep root and per-project build outputs scoped to their configured paths, and keep cleanup target resolution separate from source directories.

## Proposed acceptance (NotRun)

Resolve two synthetic subprojects with distinct project names under the configured common build parent. Verify their directories do not alias, and inspect the clean task's resolved target without executing deletion on a real workspace.
