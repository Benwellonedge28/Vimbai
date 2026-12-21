# File companion: tax_table_test.dart

**Exact source:** [apps/flutter/test/features/tax/tax_table_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/tax/tax_table_test.dart)

**Git blob:** `4df560dc5bd854f40ec2dfe79b92b8fb30acd19f` · 8574 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Display enabled fictional rate records using supplied effective cut, separating future and absent editions rather than applying a default as current.

## Proposed acceptance (NotRun)

Use synthetic cut D1 with a future nonzero entry and current exact zero. Current displays zero, future displays not in force, and deleting current yields unavailable rather than zero or future.
