# File companion: AndroidManifest.xml

**Exact source:** [apps/flutter/android/app/src/profile/AndroidManifest.xml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/app/src/profile/AndroidManifest.xml)

**Git blob:** `399f6981d5d35475eb18e6068ae67cdd7c731978` · 378 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Verify the profile overlay is referenced only by the profile variant and that profile output is not inferred from an identical-looking debug overlay.

## Proposed acceptance (NotRun)

Resolve the profile variant and inspect manifest merge provenance for the tracked profile XML. Merging debug while labelling output profile fails evidence even if overlay contents match.
