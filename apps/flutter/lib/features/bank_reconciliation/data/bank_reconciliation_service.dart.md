# File companion: bank_reconciliation_service.dart

**Exact source:** [apps/flutter/lib/features/bank_reconciliation/data/bank_reconciliation_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/bank_reconciliation/data/bank_reconciliation_service.dart)

**Git blob:** `8e5f086304c42edb1452a8c7f7bd681ad358dc05` · 7792 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The match endpoint returns matches, statement-only and books-only collections plus aggregate differences; the parsed agrees flag does not certify statement coverage or a persisted reconciliation. Qualify only a complete account/date/currency-bound match with traceable row identities across the partitions.

## Proposed acceptance (NotRun)

Pass statement amount USD100 and a matching owner accounting total USD100 while one statement item is missing from all returned partitions. Expect amount equality but incomplete matching with no posted adjustment; provide complete exactly-once row attribution and require a qualified read-only result.
