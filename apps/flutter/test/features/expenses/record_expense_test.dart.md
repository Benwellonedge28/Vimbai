# File companion: record_expense_test.dart

**Exact source:** [apps/flutter/test/features/expenses/record_expense_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/expenses/record_expense_test.dart)

**Git blob:** `6022cff0f939fb5ef438d77cd2eb868a2ea622f2` · 11395 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep unpaid versus paid source evidence explicit; a selected account is not sufficient to display settlement when response is pending.

## Proposed acceptance (NotRun)

Preserve existing unpaid payload with blank paid_from and money_account. In separate paid-path fixture use BANK-1 but return draft accepted only, then assert no paid label or final ledger receipt.
