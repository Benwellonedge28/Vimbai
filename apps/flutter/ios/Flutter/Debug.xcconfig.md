# File companion: Debug.xcconfig

**Exact source:** [apps/flutter/ios/Flutter/Debug.xcconfig](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/Flutter/Debug.xcconfig)

**Git blob:** `592ceee85b89bd111b779db6116b130509ab6d4b` · 30 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve the generated settings include for Debug and separate generated artifacts from the tracked wrapper configuration.

## Proposed acceptance (NotRun)

On a macOS SDK fixture, compare Debug inherited generated inputs and retain Debug identity. Missing Generated.xcconfig must make resolution incomplete, not interpreted as a self-contained debug build.
