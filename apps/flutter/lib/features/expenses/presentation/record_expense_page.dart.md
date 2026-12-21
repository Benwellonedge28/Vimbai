# File companion: record_expense_page.dart

**Exact source:** [apps/flutter/lib/features/expenses/presentation/record_expense_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/expenses/presentation/record_expense_page.dart)

**Git blob:** `f1f24875de7122b958458e8e6e8ede211603ec4b` · 19125 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

An explicit nonzero tax requires exact tax account before posting, while blank and invalid amount input cannot silently create a qualified effect.

## Proposed acceptance (NotRun)

Enter a nonzero six-place tax with no tax account and check no owner call. Add matching account and inspect exact amount and caller-selected account once using fake posting.
