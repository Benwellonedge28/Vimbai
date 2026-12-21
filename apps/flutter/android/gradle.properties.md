# File companion: gradle.properties

**Exact source:** [apps/flutter/android/gradle.properties](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/gradle.properties)

**Git blob:** `e96108cfe4c4d200adab58b532e95774c88e485b` · 300 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../FLUTTER-DESIGN.md).


## Implementation upgrade

Treat JVM memory values as build configuration, not application data limits or installed-runtime guarantees; retain compatibility toggles across documented Gradle versions.

## Proposed acceptance (NotRun)

Using a properties parser fixture, confirm all JVM flags are retained in the configured text and distinct boolean keys stay distinct. An unknown property cannot silently replace an existing Kotlin or AndroidX setting.
