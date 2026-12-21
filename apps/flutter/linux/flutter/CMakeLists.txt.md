# File companion: CMakeLists.txt

**Exact source:** [apps/flutter/linux/flutter/CMakeLists.txt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/linux/flutter/CMakeLists.txt)

**Git blob:** `d5bd01648a96d50136b2a97c8bb9aa5b711f6c39` · 2815 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep Flutter's ephemeral generated configuration and supplied GTK/GLib/GIO dependencies explicit; do not turn missing host libraries into a successful bundle claim.

## Proposed acceptance (NotRun)

Resolve generated config and imported package target availability in a disposable Linux fixture. With one target absent, fail configuration for that target and do not substitute an unrelated library.
