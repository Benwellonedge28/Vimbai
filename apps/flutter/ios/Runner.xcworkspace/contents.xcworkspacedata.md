# File companion: contents.xcworkspacedata

**Exact source:** [apps/flutter/ios/Runner.xcworkspace/contents.xcworkspacedata](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/Runner.xcworkspace/contents.xcworkspacedata)

**Git blob:** `1d526a16ed0f1cd0c2409d848bf489b93fefa3b2` · 152 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep the top-level workspace referencing the correct sibling Runner project; workspace inventory must not be confused with a generated build output.

## Proposed acceptance (NotRun)

Parse XML and resolve the Runner.xcodeproj reference relative to the workspace location. A moved fixture project leaves a missing project reference rather than selecting a similarly named workspace.
