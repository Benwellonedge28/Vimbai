# File companion: payables_service.dart

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Suppliers, what is owed to them, and recording a movement.

| Rule | Where it is tested |
| --- | --- |
| A payment or debit note above what is owed is refused before it is sent | `a payment bigger than what is owed is refused before it is sent` |
| Money a supplier pays back raises what is owed. It may be recorded when they were paid too much, and carries no day to pay | `money a supplier pays back can be recorded when they were paid too much` |

**Exact source:** [apps/flutter/lib/features/payables/data/payables_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/payables_service.dart)

**Git blob:** `ccfbdd7cac0bfea5cd2340fd8801833538fa9b90` · 9049 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The local reducing-movement check accepts outstandingBefore null and only checks an available snapshot. No missing snapshot can authorize a reduction; a qualified move must obtain owner authority for exact remaining balance, and reducing requests must omit due_date.

## Proposed acceptance (NotRun)

For an apparent balance USD40, send a USD30 reduction and have owner respond with current balance USD20 and refusal; the prior balance remains read-only and there is no paid or credited confirmation. An attempted reduction including a due date serializes no due_date and cannot bypass owner verification.
