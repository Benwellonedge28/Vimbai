# File companion: win32_window.cpp

**Exact source:** [apps/flutter/windows/runner/win32_window.cpp](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/runner/win32_window.cpp)

**Git blob:** `60608d0fe5bff3a7a7e05d5a232944a1a8effe5f` · 8534 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep creation, resize and destruction behavior observable independently of Flutter app content.

## Proposed acceptance (NotRun)

Use a disposable native Windows fixture to create, resize, then close one window and capture geometry and destruction event. If there is no GUI runtime, mark behavior NotRun even when compilation succeeds.
