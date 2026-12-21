# File companion: RunnerTests.swift

**Exact source:** [apps/flutter/ios/RunnerTests/RunnerTests.swift](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/RunnerTests/RunnerTests.swift)

**Git blob:** `9d4547886d842182ab6a46d1eaf9d88c75d3edab` · 289 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Label test discovery and actual test execution separately; the presence of the default Runner test source is not functionality verification.

## Proposed acceptance (NotRun)

In a configured Xcode fixture, verify RunnerTests target discovers the named test method, then report NotRun if the simulator lane is unavailable. Compile-only discovery cannot count as a passed app behavior test.
