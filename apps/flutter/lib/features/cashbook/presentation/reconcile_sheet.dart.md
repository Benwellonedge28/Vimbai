# File companion: reconcile_sheet.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A bank check with a figure that could not be read says "not compared", never "agreed" or ahead. Since 2026-12-27 | `apps/flutter/test/features/cashbook/reconcile_test.dart` |
| A cash box is compared with the notes and coins counted in it, and the words say cash and not bank | `apps/flutter/test/features/cashbook/reconcile_test.dart` |

**Exact source:** [apps/flutter/lib/features/cashbook/presentation/reconcile_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/cashbook/presentation/reconcile_sheet.dart)

**Git blob:** `b01dc880899f46035bc7f29daf681aa294b173a8` · 6578 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Distinguish invalid or blank statement amount from a valid explicit zero and keep local input apart from confirmed owner reconciliation.

## Proposed acceptance (NotRun)

Enter invalid text and verify zero reconcile calls, then submit explicit zero and inspect the exact amount argument to fake owner; a failed call does not return a completed reconciliation.
