# File companion: account_picker_sheet.dart

**Exact source:** [apps/flutter/lib/features/accounting/presentation/account_picker_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/presentation/account_picker_sheet.dart)

**Git blob:** `37cac90c953dcfb2d9c1c4783ac28a43b1fd728e` · 4017 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Local account lookup keeps identity separate from matching text

### Ownership

This file owns Own the local Flutter local account lookup keeps identity separate from matching text boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The filter trims and lowercases input and matches account number, name or type. Matching two equal labels must keep the two scoped account records distinct; filtering an already incomplete list does not prove no account exists.

### Integration

~~~text
Synthetic account catalogue page and typed search text
   ↓
Local account lookup keeps identity separate from matching text
   ↓
Local account picker results
~~~

### Scalability

Keep the query and filtered page bounded without claiming cross-page completeness.

### Determinism

Continue the existing case-insensitive substring semantics and order equal results by stable source identity when adding qualification.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve number/name/type rendering and actual selected account references; keep did-not-match separate from not-known.

### Testing

**Proposed; NotRun.** Filter two equally named accounts with different numbers, then filter an incomplete page for a missing number; both records remain distinct and no-match is not an authoritative absence.
