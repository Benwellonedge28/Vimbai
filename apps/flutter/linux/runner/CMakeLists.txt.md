# File companion: CMakeLists.txt

**Exact source:** [apps/flutter/linux/runner/CMakeLists.txt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/linux/runner/CMakeLists.txt)

**Git blob:** `e97dabc7028e16c6d9ec74f1e2fb677a93ba81b5` · 974 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Use the top-level binary name and declared application ID, and preserve runner linkage to Flutter and GTK.

## Proposed acceptance (NotRun)

Generate target metadata for a configured Linux fixture and compare executable name/provided application ID to the declared parent. A missing Flutter target prevents building the runner rather than being marked linked.
