# File companion: settings.gradle.kts

**Exact source:** [apps/flutter/android/settings.gradle.kts](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/settings.gradle.kts)

**Git blob:** `989ac5e463b472d59780570a3616e969e3a728f0` · 771 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep Flutter toolchain inclusion and root plugin declarations explicit and ensure missing local SDK metadata has a resolvable configuration error, not a guessed install path.

## Proposed acceptance (NotRun)

With disposable local properties and a mocked SDK layout, identify the included Flutter Gradle build and app project once. Remove the local SDK property and require configuration failure before any indexing assumes a usable app.
