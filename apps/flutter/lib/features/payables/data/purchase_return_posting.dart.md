# File companion: purchase_return_posting.dart

**Exact source:** [apps/flutter/lib/features/payables/data/purchase_return_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/purchase_return_posting.dart)

**Git blob:** `e777b9300e81f03b805ee15c6f960d50429cd318` · 4996 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Send exact return number, vendor and original order with validated return value/tax. Treat a journal receipt as the financial vendor credit only; do not infer stock handover or cash receipt from it.

## Proposed acceptance (NotRun)

Submit R9 against order O6 for exact USD15.000001. A matching journal receipt marks credit booked; absence of stock handover receipt leaves custody unknown. An equal response for another order must not be accepted under R9.
