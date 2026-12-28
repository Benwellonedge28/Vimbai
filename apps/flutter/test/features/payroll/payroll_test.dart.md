# File companion: payroll_test.dart

## As built, 2026-12-26

Fourteen tests against a stand-in engine that keeps runs, checks revisions and can refuse or lose an answer. The rules they hold are listed in
[payroll_page.dart.md](../../../lib/features/payroll/presentation/payroll_page.dart.md). The earlier tests held the calculator's rates and went with it.

**Exact source:** [apps/flutter/test/features/payroll/payroll_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/payroll/payroll_test.dart)

**Git blob:** `63ae5d303958b6bddd1ab0acedb5263ecf35c71e` · 15532 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Separate whole-run aggregate and individually qualified payslip coverage; partial per-person fetch cannot silently produce a complete payroll result.

## Proposed acceptance (NotRun)

Use source two-person run with net 9550.00; return Tendai 6200.00 and a controlled missing Rudo detail. Preserve run net and people count but disclose incomplete payslips and no payment/settlement assertion.
