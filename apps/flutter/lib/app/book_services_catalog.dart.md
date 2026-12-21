# File companion: book_services_catalog.dart

**Exact source:** [apps/flutter/lib/app/book_services_catalog.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/app/book_services_catalog.dart)

**Git blob:** `a31ee65396ae76670a1671de031dd6ad790d274b` · 22665 bytes · mode `100644`

**Profile and scope:** Mobile entry/config. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep known legacy tier display mappings separate from the list of navigable service rows and from actual entitlement. Rendering a catalog entry does not call its owner or authorize access.

## Proposed acceptance (NotRun)

For the existing Household tier, compare displayed label and service titles against the pinned list; render the catalogue with a fake owner and assert no owner call until a supported explicit navigation.
