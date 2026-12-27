# File companion: general_ledger_page.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

"This year" is the financial year of the Book.

| Rule | Where it is tested |
| --- | --- |
| "This year" is the financial year of the Book | `apps/flutter/test/features/accounting/general_ledger_test.dart` |

**Exact source:** [apps/flutter/lib/features/accounting/presentation/general_ledger_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/presentation/general_ledger_page.dart)

**Git blob:** `e27f75cbd5270edbb875f27edfef6224935415eb` · 9784 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Ledger balance label conditional on coverage

### Ownership

This file owns Own the local Flutter ledger balance label conditional on coverage boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The displayed _Report uses report.isBalanced to say window debits equal credits. Numeric equality in a partial or mismatched window must show the exact totals without claiming that the window reconciles.

### Integration

~~~text
Synthetic selected report window and independently scoped coverage
   ↓
Ledger balance label conditional on coverage
   ↓
Flutter general ledger summary
~~~

### Scalability

Bound displayed accounts and show missing pages instead of silently hiding them.

### Determinism

Tie label, data and balance comparison to one window/cut; an older read cannot replace a newer selection.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep exact debit and credit figures and existing window labels; evidence qualification is presentation-only.

### Testing

**Proposed; NotRun.** Render equal debit/credit totals with a last page absent, then the same totals with complete coverage. Only the second qualifies the balanced label.
