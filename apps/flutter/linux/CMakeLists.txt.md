# File companion: CMakeLists.txt

**Exact source:** [apps/flutter/linux/CMakeLists.txt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/linux/CMakeLists.txt)

**Git blob:** `125fb3ab80d29437eba84363424c00944fea570c` · 4783 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep the installed bundle layout and relative library location distinct from the generated build tree and third-party toolchain selection.

## Proposed acceptance (NotRun)

Configure an isolated Linux fixture and compare the installed app, lib and data relative paths. Remove a required generated input and mark configure or packaging incomplete rather than claiming an executable bundle.
