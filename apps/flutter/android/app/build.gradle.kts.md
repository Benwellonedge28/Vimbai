# File companion: build.gradle.kts

**Exact source:** [apps/flutter/android/app/build.gradle.kts](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/app/build.gradle.kts)

**Git blob:** `c9e8662fbbc748f93845b2634844308184ef7801` · 1788 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep the application module's Flutter-supplied SDK configuration distinct from the root and wrapper Gradle versions; changed input authority must be deliberately versioned.

## Proposed acceptance (NotRun)

In an offline configuration fixture, capture app module resolved compile SDK and NDK values from supplied Flutter metadata. Assert an unavailable metadata input is reported without substituting the wrapper version or emitting an installable success claim.
