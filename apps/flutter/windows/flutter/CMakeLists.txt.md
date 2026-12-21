# File companion: CMakeLists.txt

**Exact source:** [apps/flutter/windows/flutter/CMakeLists.txt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/flutter/CMakeLists.txt)

**Git blob:** `903f4899d6fced0eb941e159f7322b21b320c40c` · 3742 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep generated DLL/wrapper inputs and ICU data distinct and report unavailable ephemeral outputs rather than substituting different target artifacts.

## Proposed acceptance (NotRun)

Configure from matched generated metadata and inspect configured targets for DLL and data. Remove the DLL fixture while preserving data and confirm configuration/build cannot claim a usable Flutter runner.
