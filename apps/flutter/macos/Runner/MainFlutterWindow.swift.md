# File companion: MainFlutterWindow.swift

**Exact source:** [apps/flutter/macos/Runner/MainFlutterWindow.swift](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/macos/Runner/MainFlutterWindow.swift)

**Git blob:** `3cc05eb23491684aae1c51ce94668a142bad5125` · 388 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve the original frame while replacing the host content with Flutter and registering generated plugin bindings on that controller.

## Proposed acceptance (NotRun)

Provide a synthetic initial frame, call the native awakening fixture, and assert the same frame after embedding the controller plus one registration. Host build alone does not prove either result.
