# File companion: MainActivity.kt

**Exact source:** [apps/flutter/android/app/src/main/kotlin/com/vimbai/vimbai_mobile_client/MainActivity.kt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/app/src/main/kotlin/com/vimbai/vimbai_mobile_client/MainActivity.kt)

**Git blob:** `bf5591600c002ae52804ffc43cbc119b3a67416a` · 133 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep the host activity a FlutterActivity subclass with its declared package identity; this native shell does not implement a business operation.

## Proposed acceptance (NotRun)

Compile the tracked activity against its declared Flutter embedding and resolve its name from the merged manifest. A qualified launch on a configured emulator is separate from compilation.
