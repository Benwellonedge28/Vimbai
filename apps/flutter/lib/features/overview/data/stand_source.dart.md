# File companion: stand_source.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Profit is counted from the first day of the financial year, which the engine tells.

| Rule | Where it is tested |
| --- | --- |
| Profit is counted from the first day of the financial year, which the engine tells | `apps/flutter/test/features/overview/where_you_stand_test.dart` |

**Exact source:** [apps/flutter/lib/features/overview/data/stand_source.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/overview/data/stand_source.dart)

**Git blob:** `07e9445e7f9ed24f04f8a179b3ccb1d5450f7f79` · 3132 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

BookStandSource delegates cash to CashBook, owed to Invoicing/Payables and profit to Accounting for a dated interval. Keep their authority, coverage and valuation basis distinct; one source's successful zero does not substitute for another's unavailable result or establish combined complete position.

## Proposed acceptance (NotRun)

Provide verified cash USD0, qualified payable USD20, unavailable invoice coverage and delayed dated income statement. Show or return only independently qualified fields, keep receivable coverage unavailable, and assert none uses the cash zero or forces a full net total.
