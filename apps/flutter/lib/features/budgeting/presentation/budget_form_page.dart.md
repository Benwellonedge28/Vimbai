# File companion: budget_form_page.dart

**Exact source:** [apps/flutter/lib/features/budgeting/presentation/budget_form_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/budgeting/presentation/budget_form_page.dart)

**Git blob:** `0038ad44ff1e7795954889ccd482d8e6afabe6be` · 12459 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Budget form row amount validity and edit retention

### Ownership

This file owns Show exact parse and row-level input errors without silently substituting a previous value.

### Does not own

This file does not own Do not create budgets, post amounts, change API calls or mutate owner data during fixture tests.

### Invariants

The existing onChanged updates the line amount only on successful ExactAmount parsing; validator rejects invalid and negative input while BudgetItemFormData initializes to ExactAmount.zero. Track invalid visible draft text independently from the last valid amount so stale zero cannot be presented as accepted after invalid edit.

### Integration

~~~text
Local amount text, stable form row identity and fixture currency
   ↓
Budget form row amount validity and edit retention
   ↓
Budget draft field validation and unchanged row preview
~~~

### Scalability

Bound retained input and number of locally rendered form rows without hiding errors.

### Determinism

Pin row identity and last validated amount; a row reorder cannot reassign validity to another row.

### Resource safety

Use bounded local fixtures with submission stubs and no network or writes.

### Errors

Separate missing text, invalid syntax, explicit zero and disallowed negative; retain local correction text.

### Serialization

Keep parsed ExactAmount plus raw draft and validation state separate; unsubmitted data is not authoritative.

### Testing

**Proposed; NotRun.** Enter exact 12.50, replace it with bad text, then enter zero; the bad edit must not present 12.50 or zero as accepted, and no budget is created.
