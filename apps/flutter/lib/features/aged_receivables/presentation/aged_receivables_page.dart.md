# File companion: aged_receivables_page.dart

**Exact source:** [apps/flutter/lib/features/aged_receivables/presentation/aged_receivables_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/aged_receivables/presentation/aged_receivables_page.dart)

**Git blob:** `e53ebd8e74f0c07644bb91bf0ff6f33ce9bfa41e` · 11262 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Receivables ageing preserves date and partial outstanding

### Ownership

This file owns Own the local Flutter receivables ageing preserves date and partial outstanding boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The presenter uses the owner's as-of and aged-from values, notes unreadable dates, and distinguishes partially paid rows. An observed payment does not unconditionally alter the displayed verified outstanding or age band.

### Integration

~~~text
Synthetic owner-provided receivables ageing rows with qualified observed/applied distinctions
   ↓
Receivables ageing preserves date and partial outstanding
   ↓
Local receivables ageing summary
~~~

### Scalability

Show bounded bands and customer pages without silently losing unaged amounts.

### Determinism

Use the supplied aged-from basis and fixed date and keep exact currencies separate.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep existing amounts and date basis unchanged; qualified value uses owner receipt grade independently of visual partially-paid state.

### Testing

**Proposed; NotRun.** Render an invoice of 40 with verified 15 applied and a second 10 observation not applied. Only 25 belongs to outstanding for that invoice; an unreadable due date remains explicitly unaged.
