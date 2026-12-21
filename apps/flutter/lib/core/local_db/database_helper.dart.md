# File companion: database_helper.dart

**Exact source:** [apps/flutter/lib/core/local_db/database_helper.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/local_db/database_helper.dart)

**Git blob:** `0d2f8e5db6df3946df08719a03c4ddc4d4d062ac` · 25096 bytes · mode `100644`

**Profile and scope:** Flutter local state. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Fresh installs and upgrades run different schema paths; generic offline cache and journal rows share a local store.

**Per-file requirement:** Qualify supported fresh and upgrade routes separately, asserting schema/index and data parity with exact scope. Preserve legacy view behavior, but no unscoped legacy row satisfies protected draft read.

**Acceptance (NotRun):** An upgraded device and a fresh install both read a valid typed B1 row; opening B2 does not reveal it even if synthetic entries use the same local display identifier.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve each pending journal's original Book reference and local pending flag separately from remote owner evidence. Missing legacy scope is not a neighboring Book's identity.

## Proposed acceptance (NotRun)

Persist two synthetic pending journals attached to different Books, switch active Book, and read both unsynced references with their original attached Book IDs. A missing legacy ID remains null instead of being rewritten.
