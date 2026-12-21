# File companion: RunnerTests.swift

**Exact source:** [apps/flutter/macos/RunnerTests/RunnerTests.swift](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/macos/RunnerTests/RunnerTests.swift)

**Git blob:** `16006517bf50863b025d217dfccf9053fa8bc4e2` · 294 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep native test target compilation distinct from execution and assertions; retained default test source cannot qualify desktop product workflows.

## Proposed acceptance (NotRun)

Collect test target inventory before running an isolated native fixture; prove the intended test report names the target and run status, or mark NotRun when target execution is not available.
