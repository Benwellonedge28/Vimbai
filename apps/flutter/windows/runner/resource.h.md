# File companion: resource.h

**Exact source:** [apps/flutter/windows/runner/resource.h](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/runner/resource.h)

**Git blob:** `66a65d1e4a79f230031ec0e0959a721039e7282f` · 432 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep named resource identifiers consistent with the actual compiled runner resource table; numeric identity is not inferred from icon file names.

## Proposed acceptance (NotRun)

Check the pinned resource script resolves IDI_APP_ICON to the declared numeric ID in an offline resource fixture. A missing or duplicate symbol fails resource mapping without changing source IDs.
