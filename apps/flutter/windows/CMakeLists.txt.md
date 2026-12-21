# File companion: CMakeLists.txt

**Exact source:** [apps/flutter/windows/CMakeLists.txt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/CMakeLists.txt)

**Git blob:** `0ce29f75cbeddbe2bd7166f6409f5bba0341cb31` · 4179 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep multi-config profile selection, output layout and bundled data explicit and do not treat generated build output as installed artifact.

## Proposed acceptance (NotRun)

Configure an isolated Windows SDK fixture and capture Debug/Profile/Release output choices for the supported generator. Omit required Flutter generated data and report incomplete packaging instead of passing build readiness.
