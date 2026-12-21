# File companion: CMakeLists.txt

**Exact source:** [apps/flutter/windows/runner/CMakeLists.txt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/runner/CMakeLists.txt)

**Git blob:** `394917c053a04daa76d8b94f0a02db0bd99e1034` · 1796 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Use the parent binary target name and separately supplied Flutter metadata for native compile definitions; host executable linkage does not prove data bundle completeness.

## Proposed acceptance (NotRun)

Inspect generated runner target in Windows fixture and verify target links both expected Flutter targets and uses supplied version fields. A missing wrapper dependency fails the host build.
