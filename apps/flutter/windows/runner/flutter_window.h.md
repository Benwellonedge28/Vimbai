# File companion: flutter_window.h

**Exact source:** [apps/flutter/windows/runner/flutter_window.h](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/runner/flutter_window.h)

**Git blob:** `6da0652f05f28fc6950cec20ebdfbae89b665479` · 928 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep the native Flutter window interface and lifecycle hooks aligned with the corresponding implementation without owning plugin initialization in the declaration.

## Proposed acceptance (NotRun)

Compile a minimal fixture against the pinned header and matching types and verify declared lifecycle hooks resolve in the compiled translation unit. This does not prove window behavior.
