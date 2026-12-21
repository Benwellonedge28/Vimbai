# File companion: api_client_test.dart

**Exact source:** [apps/flutter/test/core/api_client_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/core/api_client_test.dart)

**Git blob:** `108d556f77d88d6d7c5aba91fbf9d73cb0403dfc` · 3428 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Count physical transport attempts inside fake transport fixtures and check safe read behavior independently of a single uncertain write attempt.

## Proposed acceptance (NotRun)

Maintain existing synthetic read retry and no-write-retry assertions; add a same test-time timeout fixture for POST and verify the counter remains one and status remains transport uncertainty.
