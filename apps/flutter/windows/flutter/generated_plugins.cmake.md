# File companion: generated_plugins.cmake

**Exact source:** [apps/flutter/windows/flutter/generated_plugins.cmake](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/flutter/generated_plugins.cmake)

**Git blob:** `428c977f6bbd8abcee8ddc5fd846ee194b21e33d` · 810 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve generated plugin target and bundled-library lists independently and qualify against the same Flutter dependency snapshot.

## Proposed acceptance (NotRun)

Compare generated lists for a fixed snapshot, verify imported targets exist at configuration time and fail explicitly if any declared bundle library is missing.
