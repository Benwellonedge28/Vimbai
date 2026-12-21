# File companion: AppFrameworkInfo.plist

**Exact source:** [apps/flutter/ios/Flutter/AppFrameworkInfo.plist](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/Flutter/AppFrameworkInfo.plist)

**Git blob:** `391a902b2bebe1a3df1b090312fd85029dd99308` · 720 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve typed framework bundle metadata and the declared minimum OS independently of deployment targets controlled by the project.

## Proposed acceptance (NotRun)

Parse the plist and compare its bundle fields and minimum OS to the expected framework input. Do not infer app-level runtime compatibility from a successful plist decode.
