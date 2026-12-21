# File companion: AppDelegate.swift

**Exact source:** [apps/flutter/ios/Runner/AppDelegate.swift](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/Runner/AppDelegate.swift)

**Git blob:** `c30b367ec0a99a3f38e09477c49ba6b5adeb352d` · 539 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep Flutter app-boot delegation and plugin registration tied to the declared lifecycle entry point; source presence alone cannot demonstrate a running iOS shell.

## Proposed acceptance (NotRun)

Use a simulator fixture or instrumented delegate to record one registration at the supported entry point and delegation to superclass. A compile-only check does not satisfy the runtime assertion.
