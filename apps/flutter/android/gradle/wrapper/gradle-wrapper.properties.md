# File companion: gradle-wrapper.properties

**Exact source:** [apps/flutter/android/gradle/wrapper/gradle-wrapper.properties](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/gradle/wrapper/gradle-wrapper.properties)

**Git blob:** `76d4386de74b096e1a86b9d0090b0f8c118f0e49` · 202 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Pin the wrapper's declared distribution reference independently of application version and preserve its offline cache base/path association.

## Proposed acceptance (NotRun)

Parse the tracked properties and verify escaped URL syntax resolves to the declared distribution plus matching configured cache paths. A missing cache is unavailable for this offline check, not grounds for selecting another distribution.
