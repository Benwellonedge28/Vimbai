# File companion: win32_window.h

**Exact source:** [apps/flutter/windows/runner/win32_window.h](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/runner/win32_window.h)

**Git blob:** `e901dde684ea8ba25c50ea5dc7d5900da31a30d4` · 3522 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve the window base interface and value types used by the Flutter-host subclass; a declaration does not perform OS work.

## Proposed acceptance (NotRun)

Typecheck a small subclass fixture that consumes declared position, size and lifecycle hooks. An overridden method with mismatched signature must fail the compile check.
