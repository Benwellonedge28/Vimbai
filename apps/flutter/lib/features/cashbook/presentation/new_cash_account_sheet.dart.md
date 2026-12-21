# File companion: new_cash_account_sheet.dart

**Exact source:** [apps/flutter/lib/features/cashbook/presentation/new_cash_account_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/cashbook/presentation/new_cash_account_sheet.dart)

**Git blob:** `7b839b8295ab33391737bdfd8e638d1db4b8019c` · 5273 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Cashbook opening-amount form validation

### Ownership

This file owns Preserve exact typed opening amounts and distinct malformed and zero form states.

### Does not own

This file does not own Do not create a live account, send a request, change credentials or post an opening balance.

### Invariants

The existing form trims opening text and calls ExactAmount.tryParse. The validation boundary should reject empty or invalid text independently of numerical zero; a parsed value only makes a local draft eligible, never establishes an opening posting.

### Integration

~~~text
Local form text and fixture-selected currency label
   ↓
Cashbook opening-amount form validation
   ↓
Cash account draft validation and inline field hints
~~~

### Scalability

Parse length-bound input without silently truncating digits; report when configured validation budget is exceeded.

### Determinism

The same normalized text and declared numeric policy produce the same exact parsed value.

### Resource safety

Stub submission; use no API, session details, receipt generation or side effects in form tests.

### Errors

Keep empty, malformed and valid zero distinct and retain correction text on refusal.

### Serialization

Preserve exact input and normalized amount separately; an unsubmitted draft has no receipt schema.

### Testing

**Proposed; NotRun.** Enter whitespace, malformed decimal and explicit zero; only zero qualifies as exact value. Compare a long fractional value without binary float conversion or account creation.
