# File companion: SceneDelegate.swift

**Exact source:** [apps/flutter/ios/Runner/SceneDelegate.swift](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/Runner/SceneDelegate.swift)

**Git blob:** `b9ce8ea2b2adb8d8061af09c75d2480999773ac3` · 76 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Retain the scene delegate's Flutter-provided behavior rather than assuming this empty subclass owns navigation or persistence.

## Proposed acceptance (NotRun)

Use an iOS scene fixture to confirm selecting this delegate follows superclass lifecycle and yields one initial scene. An unavailable simulator never counts as successful lifecycle behavior.
