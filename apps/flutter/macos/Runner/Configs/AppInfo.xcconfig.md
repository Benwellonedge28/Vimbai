# File companion: AppInfo.xcconfig

**Exact source:** [apps/flutter/macos/Runner/Configs/AppInfo.xcconfig](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/macos/Runner/Configs/AppInfo.xcconfig)

**Git blob:** `96c12dfad26726d51b4a3c710f16a272aa727747` · 623 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep product name, bundle identifier and display copyright as separate metadata fields; changing a label must not silently rename an application identifier.

## Proposed acceptance (NotRun)

Parse the tracked configuration into three exact independent values. Edit only product name in a disposable fixture and verify the identifier remains unchanged.
