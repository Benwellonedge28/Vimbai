# File companion: generated_plugins.cmake

**Exact source:** [apps/flutter/linux/flutter/generated_plugins.cmake](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/linux/flutter/generated_plugins.cmake)

**Git blob:** `b299d356eb8feada37f1985807f6999a43477e0a` · 782 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Treat generated target and bundled-library lists as distinct outputs under one declared dependency lock state.

## Proposed acceptance (NotRun)

Regenerate with fixed dependencies into disposable fixture and compare declared targets/libraries. A missing target or expected bundled library must fail configuration consistency.
