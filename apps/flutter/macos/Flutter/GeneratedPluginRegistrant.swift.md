# File companion: GeneratedPluginRegistrant.swift

**Exact source:** [apps/flutter/macos/Flutter/GeneratedPluginRegistrant.swift](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/macos/Flutter/GeneratedPluginRegistrant.swift)

**Git blob:** `8cb17cd1fa03590d29518da53732cf0658092c89` · 729 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep plugin bindings generator-owned and bind them once to the registry provided by the native window.

## Proposed acceptance (NotRun)

Regenerate bindings for locked dependencies in disposable fixture and compare type names and count. Check runtime registry use only on available macOS host; source enumeration does not qualify it.
