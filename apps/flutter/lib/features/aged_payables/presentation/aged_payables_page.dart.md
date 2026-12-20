# File companion: aged_payables_page.dart

**Exact source:** [apps/flutter/lib/features/aged_payables/presentation/aged_payables_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/aged_payables/presentation/aged_payables_page.dart)

**Git blob:** `94d1d464118c2226411ae9cf73bcc275df104699` · 11096 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Supplier ageing retains undated and unaged bills

### Ownership

This file owns Own the local Flutter supplier ageing retains undated and unaged bills boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The screen shows measured-to date and aged-from basis, warns when bills have no readable date, and renders exact outstanding rather than nominal total. A qualified ageing result keeps undated balances in total but excludes them from dated bands without implying they are current.

### Integration

~~~text
Synthetic supplier ageing snapshot with as-of cut and unreadable due-date fixture
   ↓
Supplier ageing retains undated and unaged bills
   ↓
Local payables ageing display
~~~

### Scalability

Bound visible supplier accounts and preserve reported excluded-date count.

### Determinism

Pin stated as-of cut and aged-from basis; exact outstanding is not recomputed from format strings.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve existing display fields and exact balances; date quality and page coverage remain distinct.

### Testing

**Proposed; NotRun.** At fixed cut render an undated outstanding 12 and a dated late 8; total is 20, dated band is 8, and undated amount never becomes current/settled.
