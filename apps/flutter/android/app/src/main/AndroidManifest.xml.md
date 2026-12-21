# File companion: AndroidManifest.xml

**Exact source:** [apps/flutter/android/app/src/main/AndroidManifest.xml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/app/src/main/AndroidManifest.xml)

**Git blob:** `ece7fea3088ea9859adde690c09615c87c74a09e` · 2208 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep launcher activity, launch and normal theme references, and embedding metadata in the main host contract without claiming native render success from XML.

## Proposed acceptance (NotRun)

Inspect the merged app manifest and verify declared MainActivity and two theme references resolve. If a referenced theme is unavailable, treat it as a resource issue; XML parsing alone is not a render test.
