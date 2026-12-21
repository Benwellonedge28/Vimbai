# File companion: contents.xcworkspacedata

**Exact source:** [apps/flutter/ios/Runner.xcodeproj/project.xcworkspace/contents.xcworkspacedata](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/Runner.xcodeproj/project.xcworkspace/contents.xcworkspacedata)

**Git blob:** `919434a6254f0e9651f402737811be6634a03e9c` · 135 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve self-reference scope for the project-local workspace separately from the app's top-level workspace.

## Proposed acceptance (NotRun)

Parse the project-local XML and assert its self reference resolves against the parent project. Resolve it against app workspace instead and flag scope mismatch.
