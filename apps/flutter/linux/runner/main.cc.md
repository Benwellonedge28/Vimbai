# File companion: main.cc

**Exact source:** [apps/flutter/linux/runner/main.cc](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/linux/runner/main.cc)

**Git blob:** `e7c5c54370372a4cdde7288a32733998d87bd767` · 180 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep main as the native entry point delegating invocation to the GTK application; application exit status is not a business health signal.

## Proposed acceptance (NotRun)

Inject a runner fixture that observes startup arguments and deterministic exit result. Verify main passes arguments through and returns that status; inability to launch native host is NotRun.
