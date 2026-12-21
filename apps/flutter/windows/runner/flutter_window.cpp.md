# File companion: flutter_window.cpp

**Exact source:** [apps/flutter/windows/runner/flutter_window.cpp](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/runner/flutter_window.cpp)

**Git blob:** `955ee3038f988929fac2dedb6a307ebd45dfcfd7` · 2122 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Register plugins and embed native view only after an engine and view are available, keeping first-frame dispatch separate from construction.

## Proposed acceptance (NotRun)

Exercise a test controller with engine/view and observe one native child and registration; a missing view must fail creation before registration and must not report a ready frame.
