# File companion: AppDelegate.swift

**Exact source:** [apps/flutter/macos/Runner/AppDelegate.swift](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/macos/Runner/AppDelegate.swift)

**Git blob:** `b3c176141221dbe2b40d3e36942b15068ba48677` · 311 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve native app lifecycle choices as separate observations from Flutter content and user data correctness.

## Proposed acceptance (NotRun)

Drive isolated desktop host lifecycle assertions for the methods actually implemented by the delegate and compare the observed return values to the pinned source. An unavailable windowing run remains unverified.
